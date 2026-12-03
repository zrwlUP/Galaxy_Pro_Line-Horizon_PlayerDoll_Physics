//! 移植自 Java `SnapshotTest`：编解码往返、损坏包拒绝、插值与过期包丢弃。

use galaxy_ragdoll::physics::math::{Quat, Vec3};
use galaxy_ragdoll::physics::net::RagdollSnapshotCodec;
use galaxy_ragdoll::physics::render::PoseInterpolator;
use galaxy_ragdoll::physics::state::{BodyTransform, RagdollSnapshot};

fn snapshot(id: &str, tick: i64, position: Vec3) -> RagdollSnapshot {
    RagdollSnapshot::try_new(
        id,
        tick,
        vec![
            BodyTransform::try_new("hips", position, Quat::IDENTITY).expect("变换合法"),
            BodyTransform::try_new(
                "head",
                position.add(Vec3::new(0.0, 0.6, 0.0)),
                Quat::from_axis_angle(Vec3::UNIT_Y, 0.4),
            )
            .expect("变换合法"),
        ],
    )
    .expect("快照合法")
}

#[test]
fn codec_round_trip_preserves_pose() {
    let original = snapshot("r1", 42, Vec3::new(1.5, 2.25, -3.125));
    let encoded = RagdollSnapshotCodec::encode(&original).expect("编码成功");
    let decoded = RagdollSnapshotCodec::decode(&encoded).expect("解码成功");

    assert_eq!(original.id, decoded.id);
    assert_eq!(original.tick, decoded.tick);
    assert_eq!(original.bodies.len(), decoded.bodies.len());
    for (a, b) in original.bodies.iter().zip(decoded.bodies.iter()) {
        assert_eq!(a.node, b.node);
        assert!((a.position.x - b.position.x).abs() < 1.0e-4);
        assert!((a.position.y - b.position.y).abs() < 1.0e-4);
        assert!((a.position.z - b.position.z).abs() < 1.0e-4);
        assert!((1.0 - a.orientation.dot(b.orientation).abs()).abs() < 1.0e-4);
    }
}

#[test]
fn codec_rejects_corrupt_payload() {
    let encoded = RagdollSnapshotCodec::encode(&snapshot("r1", 1, Vec3::ZERO)).expect("编码成功");
    assert!(
        RagdollSnapshotCodec::decode(&[]).is_err(),
        "空包必须被拒绝"
    );
    assert!(
        RagdollSnapshotCodec::decode(&[0u8; 4]).is_err(),
        "过短的包必须被拒绝"
    );
    let mut tampered = encoded.clone();
    tampered[0] = 0;
    assert!(
        RagdollSnapshotCodec::decode(&tampered).is_err(),
        "魔数被破坏必须被拒绝"
    );
    let truncated = &encoded[..encoded.len() - 5];
    assert!(
        RagdollSnapshotCodec::decode(truncated).is_err(),
        "被截断的包必须被拒绝"
    );
}

#[test]
fn interpolator_blends_between_two_ticks() {
    let mut interpolator = PoseInterpolator::of(snapshot("r1", 1, Vec3::ZERO));
    assert!(interpolator.accept(snapshot("r1", 2, Vec3::new(2.0, 0.0, 0.0))));

    let at_zero = interpolator.sample(0.0).expect("采样成功");
    let at_half = interpolator.sample(0.5).expect("采样成功");
    let at_one = interpolator.sample(1.0).expect("采样成功");
    assert!((at_zero.body("hips").expect("hips 存在").position.x).abs() < 1.0e-9);
    assert!(
        (at_half.body("hips").expect("hips 存在").position.x - 1.0).abs() < 1.0e-9
    );
    assert!(
        (at_one.body("hips").expect("hips 存在").position.x - 2.0).abs() < 1.0e-9
    );
}

#[test]
fn interpolator_drops_stale_snapshots() {
    let mut interpolator = PoseInterpolator::of(snapshot("r1", 5, Vec3::ZERO));
    assert!(
        !interpolator.accept(snapshot("r1", 5, Vec3::new(9.0, 9.0, 9.0))),
        "同 tick 必须被丢弃"
    );
    assert!(
        !interpolator.accept(snapshot("r1", 4, Vec3::new(9.0, 9.0, 9.0))),
        "过期包必须被丢弃"
    );
    assert_eq!(interpolator.tick(), 5);
    assert!(
        !interpolator.has_interpolation_pair(),
        "只有一帧时不应标记可插值"
    );
}

#[test]
fn interpolation_uses_shortest_quaternion_path() {
    let a = RagdollSnapshot::try_new(
        "r",
        1,
        vec![BodyTransform::try_new(
            "hips",
            Vec3::ZERO,
            Quat::from_axis_angle(Vec3::UNIT_Y, 3.0),
        )
        .expect("变换合法")],
    )
    .expect("快照合法");
    let b = RagdollSnapshot::try_new(
        "r",
        2,
        vec![BodyTransform::try_new(
            "hips",
            Vec3::ZERO,
            Quat::from_axis_angle(Vec3::UNIT_Y, -3.0),
        )
        .expect("变换合法")],
    )
    .expect("快照合法");
    let blend = RagdollSnapshot::interpolate(Some(&a), &b, 0.5)
        .body("hips")
        .expect("hips 存在")
        .orientation;
    // 沿短弧插值必须落在 ±180° 附近，而不是回到 0°
    assert!(blend.w.abs() < 0.2, "插值走了长弧: {blend}");
}
