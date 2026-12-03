//! 移植自 Java `PlayerTopologyTest`：6 段玩家拓扑、粗/细手臂尺寸、静止不重叠与站立高度。

mod common;

use common::{player6_definition, player6_slim_definition, world_with_floor_and_gravity, DT};
use galaxy_ragdoll::physics::math::{Quat, Vec3};
use galaxy_ragdoll::physics::ragdoll::{JointDefinition, NodeDefinition, Ragdoll, RagdollDefinition};

fn capsule_gap(a: &NodeDefinition, b: &NodeDefinition) -> f64 {
    let pa = a.rest_position;
    let pb = b.rest_position;
    let dx = pa.x - pb.x;
    let dz = pa.z - pb.z;
    let horizontal = (dx * dx + dz * dz).sqrt();
    let a_top = pa.y + a.capsule_half_length;
    let a_bottom = pa.y - a.capsule_half_length;
    let b_top = pb.y + b.capsule_half_length;
    let b_bottom = pb.y - b.capsule_half_length;
    let vertical = 0.0;
    let vertical = if a_bottom > b_top {
        a_bottom - b_top
    } else if b_bottom > a_top {
        b_bottom - a_top
    } else {
        vertical
    };
    let center_distance = (horizontal * horizontal + vertical * vertical).sqrt();
    center_distance - (a.capsule_radius + b.capsule_radius)
}

#[test]
fn player_topologies_have_six_segments() {
    for (path, definition) in [
        ("/ragdolls/player6.json", player6_definition()),
        ("/ragdolls/player6_slim.json", player6_slim_definition()),
    ] {
        assert_eq!(
            definition.nodes().len(),
            6,
            "{path} 必须正好 6 段（玩家模型只有 6 个方块）"
        );
        assert_eq!(definition.joints().len(), 5, "{path} 必须有 5 个关节");
        let mut names: Vec<&str> = definition
            .nodes()
            .iter()
            .map(|node| node.name.as_str())
            .collect();
        names.sort_unstable();
        assert_eq!(
            names,
            vec!["armL", "armR", "body", "head", "legL", "legR"],
            "{path} 段名必须与模型方块同名"
        );
    }
}

#[test]
fn slim_arms_are_thinner_than_wide_arms() {
    let wide = player6_definition();
    let slim = player6_slim_definition();

    let wide_radius = wide.node("armL").expect("armL 存在").capsule_radius;
    let slim_radius = slim.node("armL").expect("armL 存在").capsule_radius;
    assert!(
        (wide_radius - 0.125).abs() < 1.0e-9,
        "粗手臂是 4px 宽 ⇒ 半径 0.125，实际 {wide_radius}"
    );
    assert!(
        (slim_radius - 0.09375).abs() < 1.0e-9,
        "细手臂是 3px 宽 ⇒ 半径 0.09375，实际 {slim_radius}"
    );

    // 12px 长 = 0.75 格，两种手臂总长必须一致
    let wide_length =
        2.0 * (wide_radius + wide.node("armL").expect("armL 存在").capsule_half_length);
    let slim_length =
        2.0 * (slim_radius + slim.node("armL").expect("armL 存在").capsule_half_length);
    assert!((wide_length - 0.75).abs() < 1.0e-9, "实际 {wide_length}");
    assert!((slim_length - 0.75).abs() < 1.0e-9, "实际 {slim_length}");
}

#[test]
fn non_connected_segments_do_not_overlap_at_rest() {
    // 这条是"默认自碰撞深度=1"能成立的前提：
    // 6 段是星形拓扑（body 连头/双臂/双腿），深度 1 只屏蔽 5 对相连段，
    // 其余 10 对必须几何上互不重叠，否则每 tick 都会产生穿透对推 ⇒ 持续抖动。
    for (path, definition) in [
        ("/ragdolls/player6.json", player6_definition()),
        ("/ragdolls/player6_slim.json", player6_slim_definition()),
    ] {
        let ragdoll = Ragdoll::create(
            "t",
            &definition,
            Vec3::ZERO,
            Quat::IDENTITY,
            Vec3::UNIT_Y,
            0.8,
        )
        .expect("布娃娃创建成功");
        let exclusions = ragdoll.collision_exclusions();

        for i in 0..definition.nodes().len() {
            for j in (i + 1)..definition.nodes().len() {
                let a = &definition.nodes()[i];
                let b = &definition.nodes()[j];
                let excluded = exclusions
                    .get(&a.name)
                    .map(|set| set.contains(&b.name))
                    .unwrap_or(false);
                if excluded {
                    continue;
                }
                let gap = capsule_gap(a, b);
                assert!(
                    gap > -1.0e-9,
                    "{path}：{} 与 {} 静止时重叠了 {} 格（应靠深度 1 之外的屏蔽解决）",
                    a.name,
                    b.name,
                    -gap
                );
            }
        }
    }
}

#[test]
fn renderer_center_mapping_keeps_feet_on_the_ground() {
    // 渲染层用 model_y = 1.5 - root_y 把物理静止位置翻到模型空间（原点在头顶）。
    // 腿的模型空间中心必须是 18px = 1.125，否则身体和腿之间会裂开 0.75 格。
    let wide = player6_definition();
    let leg_l = wide.node("legL").expect("legL 存在").rest_position.y;
    let leg_r = wide.node("legR").expect("legR 存在").rest_position.y;
    let body = wide.node("body").expect("body 存在").rest_position.y;
    let head = wide.node("head").expect("head 存在").rest_position.y;
    let arm_l = wide.node("armL").expect("armL 存在").rest_position;

    assert!(
        (1.5 - leg_l - 1.125).abs() < 1.0e-9,
        "腿中心应为模型空间 1.125，实际 {}",
        1.5 - leg_l
    );
    assert!((1.5 - leg_r - 1.125).abs() < 1.0e-9);
    assert!(
        (1.5 - body - 0.375).abs() < 1.0e-9,
        "身体中心应为 6px，实际 {}",
        1.5 - body
    );
    assert!(
        (1.5 - head + 0.25).abs() < 1.0e-9,
        "头中心应在原点上方 4px，实际 {}",
        1.5 - head
    );
    assert!(
        (1.5 - arm_l.y - 0.375).abs() < 1.0e-9,
        "手臂中心应为 6px，实际 {}",
        1.5 - arm_l.y
    );
    assert!(
        (arm_l.x - 0.375).abs() < 1.0e-9,
        "粗手臂中心在 x=6px，实际 {}",
        arm_l.x
    );
    let slim_arm_l = player6_slim_definition()
        .node("armL")
        .expect("armL 存在")
        .rest_position
        .x;
    assert!(
        (slim_arm_l - 0.28125).abs() < 1.0e-9,
        "细手臂中心在 x=4.5px，实际 {slim_arm_l}"
    );
}

#[test]
fn player_ragdoll_stands_at_roughly_two_blocks_tall() {
    let mut world = world_with_floor_and_gravity(Vec3::new(0.0, -32.0, 0.0));
    let definition = player6_definition();
    let mut ragdoll = Ragdoll::create(
        "p",
        &definition,
        Vec3::new(0.0, 0.05, 0.0),
        Quat::IDENTITY,
        Vec3::UNIT_Y,
        0.8,
    )
    .expect("布娃娃创建成功");
    ragdoll.add_to(&mut world).expect("挂进世界成功");

    for _ in 0..40 {
        world.step(DT).expect("步进成功");
    }

    let mut lowest = f64::MAX;
    let mut highest = -f64::MAX;
    for body in ragdoll.bodies(&world) {
        lowest = lowest.min(body.position().y - 0.3);
        highest = highest.max(body.position().y + 0.3);
    }
    assert!(lowest > -0.5, "不得穿地，最低点={lowest}");
    assert!(
        highest < 2.6,
        "总高必须接近 2 格（模型 32px），实际顶={highest}"
    );
    assert!(
        ragdoll.max_anchor_error(&world) < 0.3,
        "关节不得被扯开，实际 = {}",
        ragdoll.max_anchor_error(&world)
    );
}

// 让 `JointDefinition` 的导入不被判为未使用（保持与 Java 端定义结构一致）。
#[allow(dead_code)]
fn _joint_definition_is_used(joint: &JointDefinition) -> &str {
    &joint.name
}

// 确保 `RagdollDefinition` 在本文件里被显式引用（类型路径检查）。
#[allow(dead_code)]
fn _definition_type(definition: RagdollDefinition) -> usize {
    definition.nodes().len()
}
