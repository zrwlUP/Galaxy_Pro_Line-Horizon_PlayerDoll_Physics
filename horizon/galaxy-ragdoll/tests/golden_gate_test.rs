//! 移植自 Java `GoldenGateTest`：静止支撑力与落地方位。

mod common;

use common::{cube, world_with_floor, DT};
use galaxy_ragdoll::physics::math::Vec3;

#[test]
fn resting_normal_force_equals_weight() {
    let mut world = world_with_floor();
    let index = world.add_body(cube("cube", 3.0, Vec3::new(0.0, 0.5, 0.0), 0.7));

    for _ in 0..120 {
        world.step(DT).expect("步进成功");
    }
    let stats = world.last_stats();
    let support = stats.support_force("cube", DT);
    let expected = 3.0 * 9.81;
    assert!(
        (support - expected).abs() < expected * 0.05,
        "静止刚体的支撑力必须等于 m·g：期望 {expected}，实际 {support}"
    );
    let cube = world.body(index).expect("刚体仍在世界里");
    assert!(
        cube.linear_velocity().length() < 0.05,
        "静止后速度必须趋零，实际 = {}",
        cube.linear_velocity().length()
    );
}

#[test]
fn box_rests_with_bottom_on_floor() {
    let mut world = world_with_floor();
    let index = world.add_body(cube("cube", 1.0, Vec3::new(0.0, 0.52, 0.0), 0.7));
    for _ in 0..120 {
        world.step(DT).expect("步进成功");
    }
    let cube = world.body(index).expect("刚体仍在世界里");
    assert!(
        (cube.position().y - 0.5).abs() < 0.02,
        "方块底面应停在 y=0.5，实际 y = {}",
        cube.position().y
    );
}
