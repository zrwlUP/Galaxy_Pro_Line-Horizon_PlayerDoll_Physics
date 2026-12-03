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
