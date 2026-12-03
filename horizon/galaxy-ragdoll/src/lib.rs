//! GalaxyProLine 布娃娃物理核心 —— Java 库的逐文件 Rust 移植。
//!
//! 设计要点与 Java 版完全一致：
//!
//! * **速度域 sequential impulse**：法向冲量只把接触点相对法向速度推到目标值，
//!   摩擦按库仑圆锥截断（`‖λt‖ ≤ μλn`），穿透只用 Baumgarte 速度目标消除，
//!   绝不直接掰位置或四元数。
//! * **一 tick 多子步**：每子步顺序固定为「积分速度 → 生成接触 → 预热 → 迭代 → 积分姿态」。
//! * **预热冲量跨 tick 复用**，法向改变超过 45°（`dot < 0.707`）时丢弃。
//!
//! 与 Java 版唯一的结构性差异是所有权模型：Java 用对象引用连接刚体，
//! Rust 改用索引（`PhysicsWorld` 拥有 `Vec<RigidBody>`，关节与接触点持有 `usize` 身体索引）。

#![forbid(unsafe_code)]

// 物理源码只有一份，住在 Horizon 模组包内（原生模组的 `.hmod` 只收包内的源码，
// 路径逃出包外会导致 launcher 编译时找不到文件）；本 crate 通过 `#[path]` 引用同一份。
#[path = "../../galaxy-physics/src/physics/mod.rs"]
pub mod physics;

pub use physics::collision::{
    Aabb, BlockCollider, BoxShape, CapsuleShape, CollisionShape, CollisionWorld, FluidMaterial,
    FluidVolume, SphereSample, StaticWorld, SurfaceMaterial,
};
pub use physics::core::{PhysicsError, PhysicsWorld, RigidBody, StepStats};
pub use physics::joint::BallSocketJoint;
pub use physics::math::{Mat3, Quat, Vec3};
pub use physics::net::{CodecError, RagdollSnapshotCodec};
pub use physics::ragdoll::{Ragdoll, RagdollDefinition, RagdollJson, RagdollParseError};
pub use physics::solver::{ContactSolver, SolverConfig};
pub use physics::state::{BodyTransform, RagdollSnapshot};
