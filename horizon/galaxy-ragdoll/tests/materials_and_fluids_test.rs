//! 特殊地表与流体材质：弹性/粘性/滑动/浮力必须表现正确，且布娃娃必须能静止下来。
//!
//! 对应 Java `dev.galaxyproline.physics.MaterialsAndFluidsTest`。

mod common;

use common::{capsule, DT};
use galaxy_ragdoll::physics::collision::{
    Aabb, BlockCollider, CollisionWorld, FluidMaterial, FluidVolume, SurfaceMaterial,
};
use galaxy_ragdoll::physics::core::{PhysicsWorld, RigidBody};
use galaxy_ragdoll::physics::math::{Quat, Vec3};
use galaxy_ragdoll::physics::ragdoll::{JointDefinition, NodeDefinition, Ragdoll, RagdollDefinition};
use galaxy_ragdoll::physics::solver::SolverConfig;

/// Java 版 `world(CollisionWorld geometry)`。
fn world(geometry: Box<dyn CollisionWorld>) -> PhysicsWorld {
    PhysicsWorld::new(
        Vec3::new(0.0, -9.81, 0.0),
        geometry,
        SolverConfig::defaults(),
    )
}

/// Java 版 `minimalDefinition()`：一个头 + 一个躯干 + 一个脖子关节。
fn minimal_definition() -> RagdollDefinition {
    RagdollDefinition::try_new(
        vec![
            NodeDefinition {
                name: "head".to_string(),
                mass: 1.0,
                rest_position: Vec3::new(0.0, 0.9, 0.0),
                capsule_radius: 0.15,
                capsule_half_length: 0.15,
            },
            NodeDefinition {
                name: "torso".to_string(),
                mass: 5.0,
                rest_position: Vec3::new(0.0, 0.35, 0.0),
                capsule_radius: 0.2,
                capsule_half_length: 0.45,
            },
        ],
        vec![JointDefinition {
            name: "neck".to_string(),
            parent: "head".to_string(),
            child: "torso".to_string(),
            anchor: Vec3::new(0.0, 0.825, 0.0),
            swing_angle: 0.7,
            twist_min: -0.5,
            twist_max: 0.5,
        }],
    )
    .expect("最小布娃娃定义必须合法")
}

/// Java 版 `StaticWorldSlime`：用 `ArrayList` 保持插入顺序的小型碰撞世界。
struct StaticWorldSlime {
    blocks: Vec<BlockCollider>,
    floor_y: Option<f64>,
}

impl StaticWorldSlime {
    fn new() -> StaticWorldSlime {
        StaticWorldSlime {
            blocks: Vec::new(),
            floor_y: None,
        }
    }

    fn with_floor(mut self, y: f64) -> StaticWorldSlime {
        self.floor_y = Some(y);
        self
    }

    fn add_block(
        mut self,
        x: i32,
        y: i32,
        z: i32,
        material: SurfaceMaterial,
    ) -> StaticWorldSlime {
        let bounds = Aabb::new(
            Vec3::new(x as f64, y as f64, z as f64),
            Vec3::new(x as f64 + 1.0, y as f64 + 1.0, z as f64 + 1.0),
        );
        self.blocks.push(BlockCollider::with_material(bounds, material));
        self
    }
}

impl CollisionWorld for StaticWorldSlime {
    fn floor_y(&self) -> Option<f64> {
        self.floor_y
    }

    fn colliders_near(&self, query: Aabb) -> Vec<BlockCollider> {
        self.blocks
            .iter()
            .filter(|block| block.bounds.overlaps(&query))
            .cloned()
            .collect()
    }
}

#[test]
fn ragdoll_sleeps_after_coming_to_rest() {
    let floor = common::FloorWorld::new(Some(0.0));
    let mut world = world(Box::new(floor));
    let mut ragdoll = Ragdoll::create(
        "dude",
        &minimal_definition(),
        Vec3::new(0.0, 1.0, 0.0),
        Quat::IDENTITY,
        Vec3::UNIT_Y,
        0.8,
    )
    .expect("布娃娃创建必须成功");
    ragdoll.add_to(&mut world).expect("布娃娃入世界必须成功");
    ragdoll.release(&mut world, Vec3::new(0.3, -0.5, 0.0), Vec3::ZERO);

    let mut ever_settled = false;
    for _ in 0..160 {
        world.step(DT).expect("step 必须成功");
        if ragdoll.is_at_rest(&world, 0.06, 0.2) {
            ever_settled = true;
            break;
        }
    }
    assert!(
        ever_settled,
        "布娃娃必须能在几秒内完全静止，而不是一直抖动"
    );
    ragdoll.sleep(&mut world);
    assert!(ragdoll.is_asleep(&world), "静止后应能整体休眠");
    for body in ragdoll.bodies(&world) {
        assert!(body.is_asleep(), "所有肢体都应进入休眠：{}", body.id());
    }
}

#[test]
fn slime_block_bounces() {
    let slime = StaticWorldSlime::new().add_block(0, 0, 0, SurfaceMaterial::SLIME);
    let mut world = world(Box::new(slime));
    let body = capsule("jumper", Vec3::new(0.0, 2.0, 0.0), Vec3::ZERO);
    let index = world.add_body(body);

    let mut bounced_up = false;
    for _ in 0..100 {
        world.step(DT).expect("step 必须成功");
        if world.body(index).unwrap().linear_velocity().y > 1.0 {
            bounced_up = true;
            break;
        }
    }
    assert!(
        bounced_up,
        "粘液块必须把落下的刚体弹回来，峰值向上速度未超过 1 m/s"
    );
}

#[test]
fn ice_slides_far() {
    // 对比冰面与石面：冰面必须滑得更远（或至少不更近），且不得发散
    let ice = slide_distance(SurfaceMaterial::ICE);
    let stone = slide_distance(SurfaceMaterial::DEFAULT);
    assert!(ice.is_finite(), "冰面位移必须是有限值");
    assert!(ice > 1.0, "冰面上必须滑出明显距离，实际={}", ice);
    assert!(
        ice >= stone - 1.0e-6,
        "冰面阻力不能大于石面：ice={} stone={}",
        ice,
        stone
    );
}

/// Java 版 `slideDistance(SurfaceMaterial material)`。
fn slide_distance(material: SurfaceMaterial) -> f64 {
    let ground = StaticWorldSlime::new().add_block(0, 0, 0, material);
    let mut world = world(Box::new(ground));
    // 胶囊底部恰好贴在方块顶面（y=1）：中心 = 1 + 半长 0.4 + 半径 0.2
    let body = capsule(
        "slider",
        Vec3::new(0.5, 1.6, 0.5),
        Vec3::new(3.0, 0.0, 0.0),
    );
    let index = world.add_body(body);
    let start_x = world.body(index).unwrap().position().x;
    for _ in 0..40 {
        world.step(DT).expect("step 必须成功");
    }
    world.body(index).unwrap().position().x - start_x
}

#[test]
fn honey_keeps_body_pressed_to_wall() {
    let wall_world = StaticWorldSlime::new()
        .with_floor(0.0)
        .add_block(4, 0, 0, SurfaceMaterial::HONEY);
    let mut world = world(Box::new(wall_world));
    // 墙面在 x=4，刚体半径 0.2，中心放在 x=3.81（与墙面重叠 0.05），靠在走道上
    let body = capsule(
        "sticker",
        Vec3::new(3.81, 0.6, 0.5),
        Vec3::new(0.5, 0.0, 0.0),
    );
    let index = world.add_body(body);

    for _ in 0..80 {
        world.step(DT).expect("step 必须成功");
    }
    // 粘附必须让贴墙刚体不弹开：x 应保持在墙面附近，不回弹到 3.6 以下
    let x = world.body(index).unwrap().position().x;
    assert!(
        x > 3.6,
        "蜂蜜粘附后刚体不得从墙面弹开，实际 x={}",
        x
    );
}

#[test]
fn water_makes_body_float_up() {
    /// 一整片深水，保证刚体完全浸没。
    struct WaterWorld;

    impl CollisionWorld for WaterWorld {
        fn floor_y(&self) -> Option<f64> {
            None
        }

        fn colliders_near(&self, _query: Aabb) -> Vec<BlockCollider> {
            Vec::new()
        }

        fn fluids_near(&self, _query: Aabb) -> Vec<FluidVolume> {
            vec![FluidVolume::new(
                Aabb::new(Vec3::new(-4.0, -4.0, -4.0), Vec3::new(4.0, 4.0, 4.0)),
                FluidMaterial::WATER,
            )]
        }
    }

    let mut world = world(Box::new(WaterWorld));
    let body: RigidBody = capsule("floater", Vec3::new(0.0, 0.3, 0.0), Vec3::ZERO);
    let index = world.add_body(body);

    let mut max_y = world.body(index).unwrap().position().y;
    for _ in 0..100 {
        world.step(DT).expect("step 必须成功");
        max_y = max_y.max(world.body(index).unwrap().position().y);
    }
    assert!(
        max_y > 1.5,
        "完全浸没在水里的刚体应当上浮，最高 y={}",
        max_y
    );
}
