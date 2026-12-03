//! 测试公用工具（对应 Java 测试里各类的 private static 辅助方法）。
#![allow(dead_code)]

use galaxy_ragdoll::physics::collision::{BoxShape, CapsuleShape, CollisionWorld, StaticWorld};
use galaxy_ragdoll::physics::core::{PhysicsWorld, RigidBody};
use galaxy_ragdoll::physics::math::{Quat, Vec3};
use galaxy_ragdoll::physics::ragdoll::{RagdollDefinition, RagdollJson};
use galaxy_ragdoll::physics::solver::SolverConfig;

pub const DT: f64 = 1.0 / 20.0;

/// 人形拓扑资源（编译期内嵌，运行目录无关）。
pub use galaxy_ragdoll::physics::ragdoll::data::{HUMANOID_JSON, PLAYER6_JSON, PLAYER6_SLIM_JSON};

pub fn humanoid_definition() -> RagdollDefinition {
    RagdollJson::read(HUMANOID_JSON).expect("humanoid.json 必须能解析")
}

pub fn player6_definition() -> RagdollDefinition {
    RagdollJson::read(PLAYER6_JSON).expect("player6.json 必须能解析")
}

pub fn player6_slim_definition() -> RagdollDefinition {
    RagdollJson::read(PLAYER6_SLIM_JSON).expect("player6_slim.json 必须能解析")
}

/// 1×1×1 的方块刚体。
pub fn cube(id: &str, mass: f64, position: Vec3, friction: f64) -> RigidBody {
    let shape = BoxShape::try_new(Vec3::new(0.5, 0.5, 0.5)).expect("方块尺寸合法");
    let inertia = shape.inertia_diagonal(mass);
    RigidBody::try_new(
        id,
        mass,
        inertia,
        friction,
        0.0,
        position,
        Quat::IDENTITY,
        Box::new(shape),
    )
    .expect("刚体参数合法")
}

/// 半径 0.2、圆柱半长 0.4 的胶囊刚体。
pub fn capsule(id: &str, position: Vec3, linear_velocity: Vec3) -> RigidBody {
    let shape = CapsuleShape::try_new(0.2, 0.4).expect("胶囊尺寸合法");
    let inertia = shape.inertia_diagonal(1.0).expect("质量合法");
    let mut body = RigidBody::try_new(
        id,
        1.0,
        inertia,
        0.6,
        0.0,
        position,
        Quat::IDENTITY,
        Box::new(shape),
    )
    .expect("刚体参数合法");
    body.set_linear_velocity(linear_velocity);
    body
}

/// 带无限地面的世界。
pub fn world_with_floor() -> PhysicsWorld {
    PhysicsWorld::new(
        Vec3::new(0.0, -9.81, 0.0),
        Box::new(StaticWorld::new().with_floor(0.0)),
        SolverConfig::defaults(),
    )
}

/// 带无限地面的世界（自定义重力）。
pub fn world_with_floor_and_gravity(gravity: Vec3) -> PhysicsWorld {
    PhysicsWorld::new(
        gravity,
        Box::new(StaticWorld::new().with_floor(0.0)),
        SolverConfig::defaults(),
    )
}

/// 只有地面、没有方块的极简世界（对应 Java 测试里的 `FloorWorld`）。
pub struct FloorWorld {
    floor_y: Option<f64>,
}

impl FloorWorld {
    pub fn new(floor_y: Option<f64>) -> FloorWorld {
        FloorWorld { floor_y }
    }
}

impl CollisionWorld for FloorWorld {
    fn floor_y(&self) -> Option<f64> {
        self.floor_y
    }

    fn colliders_near(&self, _query: galaxy_ragdoll::physics::collision::Aabb) -> Vec<galaxy_ragdoll::physics::collision::BlockCollider> {
        Vec::new()
    }
}
