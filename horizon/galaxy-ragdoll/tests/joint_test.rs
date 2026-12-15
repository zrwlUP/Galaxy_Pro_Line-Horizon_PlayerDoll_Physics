//! 移植自 Java `JointTest`：球窝抗扯开、swing 锥限位、twist 区间限位。

mod common;

use common::DT;
use galaxy_ragdoll::physics::collision::BoxShape;
use galaxy_ragdoll::physics::core::RigidBody;
use galaxy_ragdoll::physics::joint::BallSocketJoint;
use galaxy_ragdoll::physics::math::{Quat, Vec3};

fn box_body(id: &str, position: Vec3, mass: f64) -> RigidBody {
    let shape = BoxShape::try_new(Vec3::new(0.2, 0.2, 0.2)).expect("方块尺寸合法");
    let inertia = shape.inertia_diagonal(mass);
    RigidBody::try_new(
        id,
        mass,
        inertia,
        0.5,
        0.0,
        position,
        Quat::IDENTITY,
        Box::new(shape),
    )
    .expect("刚体参数合法")
}

fn joint(
    bodies: &[RigidBody],
    swing: f64,
    twist_min: f64,
    twist_max: f64,
) -> BallSocketJoint {
    BallSocketJoint::try_new(
        "j",
        0,
        1,
        Vec3::new(0.0, 1.7, 0.0),
        Vec3::UNIT_Y,
        swing,
        twist_min,
        twist_max,
        0.35,
        3.0,
        bodies,
    )
    .expect("关节参数合法")
}

#[test]
fn ball_socket_resists_separation_under_velocity() {
    let mut bodies = vec![
        box_body("parent", Vec3::new(0.0, 2.0, 0.0), 5.0),
        box_body("child", Vec3::new(0.0, 1.4, 0.0), 1.0),
    ];
    let mut joint = joint(&bodies, std::f64::consts::PI, -std::f64::consts::PI, std::f64::consts::PI);

    bodies[1].set_linear_velocity(Vec3::new(0.0, -8.0, 0.0));
    let mut worst = 0.0f64;
    for _ in 0..40 {
        joint.pre_step(&mut bodies, DT);
        for _ in 0..8 {
            joint.solve_velocity(&mut bodies, DT);
        }
        bodies[0].integrate(Vec3::ZERO, DT);
        bodies[1].integrate(Vec3::ZERO, DT);
        worst = worst.max(joint.anchor_error(&bodies));
    }
    assert!(
        joint.anchor_error(&bodies) < 0.05,
        "球窝必须把锚点误差压回来，实际 = {}",
        joint.anchor_error(&bodies)
    );
    assert!(
        worst < 0.5,
        "求解过程中锚点也不应被扯开，实际最大 = {worst}"
    );
}

#[test]
fn swing_limit_pulls_deviation_back_inside_cone() {
    let mut bodies = vec![
        box_body("parent", Vec3::new(0.0, 2.0, 0.0), 6.0),
        box_body("child", Vec3::new(0.0, 1.4, 0.0), 2.0),
    ];
    let mut joint = joint(&bodies, 0.25, -std::f64::consts::PI, std::f64::consts::PI);

    bodies[1].set_orientation(Quat::from_axis_angle(Vec3::UNIT_Z, 1.2));
    let initial = joint.swing_angle(&bodies);
    assert!(initial > 1.0, "初始偏离必须超过限位，实际 = {initial}");

    for _ in 0..60 {
        joint.pre_step(&mut bodies, DT);
        for _ in 0..8 {
            joint.solve_velocity(&mut bodies, DT);
        }
        bodies[0].integrate(Vec3::ZERO, DT);
        bodies[1].integrate(Vec3::ZERO, DT);
    }
    assert!(
        joint.swing_angle(&bodies) < 0.35,
        "swing 限位必须把偏离收回锥内，实际 = {}",
        joint.swing_angle(&bodies)
    );
}

#[test]
fn twist_limit_restores_angle_inside_range() {
    let mut bodies = vec![
        box_body("parent", Vec3::new(0.0, 2.0, 0.0), 6.0),
        box_body("child", Vec3::new(0.0, 1.4, 0.0), 2.0),
    ];
    let mut joint = joint(
        &bodies,
        std::f64::consts::PI,
        -0.2,
        0.2,
    );

    bodies[1].set_orientation(Quat::from_axis_angle(Vec3::UNIT_Y, 1.0));
    assert!(
        joint.twist_angle(&bodies) > 0.9,
        "初始扭转必须超出限位，实际 = {}",
        joint.twist_angle(&bodies)
    );

    for _ in 0..60 {
        joint.pre_step(&mut bodies, DT);
        for _ in 0..8 {
            joint.solve_velocity(&mut bodies, DT);
        }
        bodies[0].integrate(Vec3::ZERO, DT);
        bodies[1].integrate(Vec3::ZERO, DT);
    }
    assert!(
        joint.twist_angle(&bodies) < 0.3,
        "twist 限位必须把扭转收回区间，实际 = {}",
        joint.twist_angle(&bodies)
    );
}

/// **硬约束**：被"按住"（持续外力）时，肢体绝不允许散开。
///
/// 这是用户明确要的："肢体绝不允许散开"。软约束做不到——位置误差只以
/// 速度目标进入求解，回拉速度还被 `max_bias_velocity` 钳着，所以被压住时
/// 误差会一直攒着（用户看到的"散架 + 慢慢复原"）。
///
/// 这里模拟"方块搭在身上"：持续给子刚体一个把它往外拽的力，每 tick 都
/// 解算 + 积分 + **硬投影**。
#[test]
fn the_hard_projection_never_lets_a_limb_come_apart() {
    let mut bodies = vec![
        box_body("parent", Vec3::new(0.0, 2.0, 0.0), 20.0),
        box_body("child", Vec3::new(0.0, 1.4, 0.0), 1.0),
    ];
    let mut joint = joint(&bodies, std::f64::consts::PI, -std::f64::consts::PI, std::f64::consts::PI);

    // 持续把子刚体往外拽（模拟被方块压住、只能被顶开）。
    for _ in 0..200 {
        bodies[1].set_linear_velocity(Vec3::new(0.0, -8.0, 0.0));
        joint.pre_step(&mut bodies, DT);
        for _ in 0..8 {
            joint.solve_velocity(&mut bodies, DT);
        }
        bodies[0].integrate(Vec3::ZERO, DT);
        bodies[1].integrate(Vec3::ZERO, DT);
        // 硬约束：误差一大就拉回来。
        joint.project_positions(&mut bodies);
        assert!(
            joint.anchor_error(&bodies) <= joint.max_projection() + 1.0e-6,
            "硬约束之后锚点误差必须回到阈值内，实际 = {}（阈值 {}）",
            joint.anchor_error(&bodies),
            joint.max_projection()
        );
    }
}

/// 关掉硬约束（阈值 0）时，软约束**确实**会让肢体被扯开——这正是要修的现象。
///
/// 这条测试同时钉住两件事：硬约束是有意义的（关了就会散），以及阈值是有效的。
#[test]
fn without_the_hard_projection_a_limb_can_be_pulled_apart() {
    let mut bodies = vec![
        box_body("parent", Vec3::new(0.0, 2.0, 0.0), 20.0),
        box_body("child", Vec3::new(0.0, 1.4, 0.0), 1.0),
    ];
    let mut joint = joint(&bodies, std::f64::consts::PI, -std::f64::consts::PI, std::f64::consts::PI);
    joint.set_max_projection(0.0);

    for _ in 0..200 {
        bodies[1].set_linear_velocity(Vec3::new(0.0, -8.0, 0.0));
        joint.pre_step(&mut bodies, DT);
        for _ in 0..8 {
            joint.solve_velocity(&mut bodies, DT);
        }
        bodies[0].integrate(Vec3::ZERO, DT);
        bodies[1].integrate(Vec3::ZERO, DT);
    }
    assert!(
        joint.anchor_error(&bodies) > joint.max_projection(),
        "关掉硬约束后，软约束应当允许肢体被扯开（这才是要修的现象），实际 = {}",
        joint.anchor_error(&bodies)
    );
}

/// 硬约束不该影响**正常的小幅摆动**：误差没超阈值时，什么都不做。
#[test]
fn the_hard_projection_leaves_small_motions_alone() {
    let mut bodies = vec![
        box_body("parent", Vec3::new(0.0, 2.0, 0.0), 6.0),
        box_body("child", Vec3::new(0.0, 1.4, 0.0), 2.0),
    ];
    let mut joint = joint(&bodies, std::f64::consts::PI, -std::f64::consts::PI, std::f64::consts::PI);

    // 极小的扰动：远小于阈值。
    bodies[1].set_position(Vec3::new(0.0, 1.45, 0.0));
    let before = bodies[1].position();
    let moved = joint.project_positions(&mut bodies);
    assert_eq!(moved, 0.0, "误差没超阈值时不该投影");
    assert_eq!(
        bodies[1].position(),
        before,
        "误差没超阈值时位置不该被改"
    );
}
