//! 移植自 Java `MathTest`：四元数旋转保长与零向量归一化。

use galaxy_ragdoll::physics::math::{Quat, Vec3};

#[test]
fn quaternion_rotation_preserves_vector_length() {
    let rotation = Quat::from_axis_angle(Vec3::new(0.0, 1.0, 0.0), std::f64::consts::PI / 3.0);
    let value = Vec3::new(1.0, 2.0, 3.0);
    assert!(
        (value.length() - rotation.rotate(value).length()).abs() < 1.0e-10,
        "旋转必须保长：原长 {}，旋转后 {}",
        value.length(),
        rotation.rotate(value).length()
    );
}

#[test]
fn vector_normalization_handles_zero() {
    assert_eq!(Vec3::ZERO.normalized().length_squared(), 0.0);
}
