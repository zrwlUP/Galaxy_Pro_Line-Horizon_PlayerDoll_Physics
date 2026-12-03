//! 移植自 Java `RagdollTest`：拓扑、自碰撞屏蔽、下落、静止、回收与 JSON 环检测。

mod common;

use common::{humanoid_definition, world_with_floor, DT};
use galaxy_ragdoll::physics::math::{Quat, Vec3};
use galaxy_ragdoll::physics::ragdoll::{Ragdoll, RagdollJson};

#[test]
fn adjacent_and_shared_root_bodies_do_not_self_collide() {
    let definition = humanoid_definition();
    let ragdoll = Ragdoll::create(
        "humanoid",
        &definition,
        Vec3::ZERO,
        Quat::IDENTITY,
        Vec3::UNIT_Y,
        0.8,
    )
    .expect("布娃娃创建成功");
    let exclusions = ragdoll.collision_exclusions();

    let bicep_l = exclusions.get("bicepL").expect("bicepL 必须有屏蔽集合");
    assert!(
        bicep_l.contains("forearmL"),
        "上臂和下臂必须关闭自碰撞"
    );
    assert!(
        bicep_l.contains("chest"),
        "上臂和胸部的连接根部必须关闭自碰撞"
    );
    assert!(
        !bicep_l.contains("head"),
        "非直接连接的头部仍应允许自碰撞"
    );
    assert!(
        !bicep_l.contains("shinL"),
        "非连接远端仍应允许自碰撞"
    );
    assert!(
        !exclusions
            .get("forearmL")
            .expect("forearmL 必须有屏蔽集合")
            .contains("forearmR"),
        "两条手臂远端不能被全局屏蔽"
    );
}

#[test]
fn humanoid_definition_has_eleven_segments() {
    let definition = humanoid_definition();
    assert_eq!(definition.nodes().len(), 11);
    assert_eq!(definition.joints().len(), 10);
    assert_eq!(definition.joints()[0].parent, "hips");
}

#[test]
fn ragdoll_falls_under_gravity_and_keeps_joints_together() {
    let mut world = world_with_floor();
    let definition = humanoid_definition();
    let mut ragdoll = Ragdoll::create(
        "humanoid",
        &definition,
        Vec3::new(0.0, 3.0, 0.0),
        Quat::IDENTITY,
        Vec3::UNIT_Y,
        0.8,
    )
    .expect("布娃娃创建成功");
    ragdoll.add_to(&mut world).expect("挂进世界成功");

    let start_height = ragdoll.center_of_mass(&world).y;
    for _ in 0..60 {
        world.step(DT).expect("步进成功");
    }
    assert!(
        ragdoll.center_of_mass(&world).y < start_height - 0.5,
        "必须真的受重力下落：起始 {start_height}，当前 {}",
        ragdoll.center_of_mass(&world).y
    );
    assert!(
        ragdoll.max_anchor_error(&world) < 0.25,
        "关节不得被扯开，实际 = {}",
        ragdoll.max_anchor_error(&world)
    );
}

#[test]
fn ragdoll_comes_to_rest_without_exploding() {
    let mut world = world_with_floor();
    let definition = humanoid_definition();
    let mut ragdoll = Ragdoll::create(
        "humanoid",
        &definition,
        Vec3::new(0.0, 2.5, 0.0),
        Quat::from_axis_angle(Vec3::UNIT_Z, 0.4),
        Vec3::UNIT_Y,
        0.8,
    )
    .expect("布娃娃创建成功");
    ragdoll.add_to(&mut world).expect("挂进世界成功");
    ragdoll.release(
        &mut world,
        Vec3::new(2.0, 0.0, 0.0),
        Vec3::new(0.5, 0.0, 0.3),
    );

    for _ in 0..200 {
        world.step(DT).expect("步进成功");
    }

    for body in ragdoll.bodies(&world) {
        assert!(body.position().is_finite(), "{} 位置出现 NaN/Inf", body.id());
        assert!(
            body.linear_velocity().is_finite(),
            "{} 速度出现 NaN/Inf",
            body.id()
        );
        assert!(
            body.position().length() < 50.0,
            "{} 飞出世界范围：{}",
            body.id(),
            body.position()
        );
    }
    let mut speed = 0.0;
    for body in ragdoll.bodies(&world) {
        speed += body.linear_velocity().length();
    }
    assert!(speed < 8.0, "静止阶段残余速度过大：{speed}");
    assert!(
        ragdoll.max_anchor_error(&world) < 0.3,
        "静止后关节误差过大：{}",
        ragdoll.max_anchor_error(&world)
    );
}

#[test]
fn ragdoll_segments_land_above_the_floor() {
    let mut world = world_with_floor();
    let definition = humanoid_definition();
    let mut ragdoll = Ragdoll::create(
        "humanoid",
        &definition,
        Vec3::new(0.0, 2.5, 0.0),
        Quat::IDENTITY,
        Vec3::UNIT_Y,
        0.8,
    )
    .expect("布娃娃创建成功");
    ragdoll.add_to(&mut world).expect("挂进世界成功");
    for _ in 0..200 {
        world.step(DT).expect("步进成功");
    }

    for body in ragdoll.bodies(&world) {
        assert!(
            body.position().y > -0.25,
            "{} 陷入地面：{}",
            body.id(),
            body.position().y
        );
    }
}

#[test]
fn removing_a_ragdoll_detaches_bodies_and_joints() {
    let mut world = world_with_floor();
    let definition = humanoid_definition();
    let mut ragdoll = Ragdoll::create(
        "humanoid",
        &definition,
        Vec3::new(0.0, 2.0, 0.0),
        Quat::IDENTITY,
        Vec3::UNIT_Y,
        0.8,
    )
    .expect("布娃娃创建成功");
    ragdoll.add_to(&mut world).expect("挂进世界成功");
    assert_eq!(world.bodies().len(), 11);
    assert_eq!(world.joints().len(), 10);

    for _ in 0..5 {
        world.step(DT).expect("步进成功");
    }
    ragdoll.remove_from(&mut world).expect("回收成功");
    assert_eq!(world.bodies().len(), 0, "回收后刚体必须全部离开物理世界");
    assert_eq!(world.joints().len(), 0, "回收后关节必须全部离开物理世界");

    world.step(DT).expect("步进成功");
    assert_eq!(world.last_stats().contact_count, 0);
}

#[test]
fn json_rejects_cyclic_joints() {
    let cyclic = r#"{
        "nodes":[
          {"name":"a","mass":1,"position":[0,0,0],"capsuleRadius":0.1,"capsuleHalfLength":0.1},
          {"name":"b","mass":1,"position":[0,1,0],"capsuleRadius":0.1,"capsuleHalfLength":0.1}
        ],"joints":[
          {"name":"ab","parent":"a","child":"b","anchor":[0,0.5,0],"swingAngle":1,"twistMin":-1,"twistMax":1},
          {"name":"ba","parent":"b","child":"a","anchor":[0,0.5,0],"swingAngle":1,"twistMin":-1,"twistMax":1}
        ]}"#;
    assert!(
        RagdollJson::read(cyclic).is_err(),
        "有环的关节图必须被拒绝"
    );
}
