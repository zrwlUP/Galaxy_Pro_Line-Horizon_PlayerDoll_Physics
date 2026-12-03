//! 移植自 Java `ContactBehaviourTest`：摩擦耗散、高速撞击、偏心翻滚、出支撑面翻落。

mod common;

use common::{cube, DT};
use galaxy_ragdoll::physics::collision::{BoxShape, StaticWorld};
use galaxy_ragdoll::physics::core::{PhysicsWorld, RigidBody};
use galaxy_ragdoll::physics::math::{Quat, Vec3};

fn world(geometry: StaticWorld) -> PhysicsWorld {
    PhysicsWorld::new(
        Vec3::new(0.0, -9.81, 0.0),
        Box::new(geometry),
        galaxy_ragdoll::physics::solver::SolverConfig::defaults(),
    )
}

#[test]
fn friction_dissipates_sliding_without_exploding_position() {
    let mut world = world(StaticWorld::new().with_floor(0.0));
    let mut slider = cube("slider", 1.0, Vec3::new(0.0, 0.5, 0.0), 0.9);
    slider.set_linear_velocity(Vec3::new(4.0, 0.0, 0.0));
    let index = world.add_body(slider);

    for _ in 0..60 {
        world.step(DT).expect("步进成功");
    }
    let slider = world.body(index).expect("刚体仍在世界里");
    assert!(
        slider.linear_velocity().x.abs() < 0.5,
        "摩擦必须耗散水平速度，实际 = {}",
        slider.linear_velocity().x
    );
    assert!(
        slider.position().x.abs() < 6.0,
        "摩擦不得注入失控位移，实际 x = {}",
        slider.position().x
    );
}

#[test]
fn high_speed_impact_does_not_explode() {
    let mut world = world(StaticWorld::new().with_floor(0.0));
    let mut impact = cube("impact", 1.0, Vec3::new(0.0, 0.5, 0.0), 0.6);
    impact.set_linear_velocity(Vec3::new(0.0, -40.0, 0.0));
    let index = world.add_body(impact);

    let mut fastest = 0.0f64;
    for _ in 0..60 {
        world.step(DT).expect("步进成功");
        let impact = world.body(index).expect("刚体仍在世界里");
        fastest = fastest.max(impact.linear_velocity().length());
    }
    assert!(fastest < 60.0, "撞击后速度不得放大，实际峰值 = {fastest}");
    let impact = world.body(index).expect("刚体仍在世界里");
    assert!(impact.position().is_finite(), "位置不得出现 NaN/Inf");
    assert!(
        impact.position().y > -2.0,
        "不得穿地飞走，实际 y = {}",
        impact.position().y
    );
}

#[test]
fn off_center_contact_creates_rolling() {
    let mut world = world(StaticWorld::new().with_floor(0.0));
    let shape = BoxShape::try_new(Vec3::new(0.5, 0.5, 0.5)).expect("方块尺寸合法");
    let inertia = shape.inertia_diagonal(1.0);
    // 倾斜投放：只有一个角先着地，接触点不在质心正下方 ⇒ 必须产生角速度
    let mut roller: RigidBody = RigidBody::try_new(
        "roller",
        1.0,
        inertia,
        0.8,
        0.0,
        Vec3::new(0.0, 0.7, 0.0),
        Quat::from_axis_angle(Vec3::UNIT_Z, 0.25),
        Box::new(shape),
    )
    .expect("刚体参数合法");
    roller.set_linear_velocity(Vec3::new(2.0, -2.0, 0.0));
    let index = world.add_body(roller);

    let mut saw_spin = false;
    let mut max_spin = 0.0f64;
    for _ in 0..60 {
        world.step(DT).expect("步进成功");
        let roller = world.body(index).expect("刚体仍在世界里");
        max_spin = max_spin.max(roller.angular_velocity().length());
        if roller.angular_velocity().length() > 0.05 {
            saw_spin = true;
        }
    }
    assert!(
        saw_spin,
        "偏心接触必须产生角速度（滚动/翻倒），而不是只平移"
    );
    assert!(
        max_spin > 0.3,
        "滚动角速度必须有实际量级，实际峰值 = {max_spin}"
    );
    let roller = world.body(index).expect("刚体仍在世界里");
    assert!(
        (roller.orientation().angle() - 0.25).abs() > 1.0e-6,
        "角速度必须真正积分进姿态，实际角度 = {}",
        roller.orientation().angle()
    );
}

#[test]
fn box_on_ledge_tips_because_support_leaves_the_center_of_mass() {
    let mut geometry = StaticWorld::new();
    for x in 0..=3 {
        for z in 0..=3 {
            geometry.add_block_default(x, 0, z);
        }
    }
    let mut world = world(geometry);
    // 重心落在方块右边缘（x=4）之外：支撑面无法覆盖质心 ⇒ 必须翻落
    let index = world.add_body(cube("tipper", 1.0, Vec3::new(4.15, 1.05, 1.5), 0.7));

    for _ in 0..80 {
        world.step(DT).expect("步进成功");
    }
    let tipper = world.body(index).expect("刚体仍在世界里");
    assert!(
        tipper.position().y < 1.2,
        "重心出支撑面后必须翻落到地面，实际 y = {}",
        tipper.position().y
    );
    assert!(tipper.position().is_finite());
}
