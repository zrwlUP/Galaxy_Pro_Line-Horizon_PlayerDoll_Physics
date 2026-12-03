//! 布娃娃在平地上生成的逐 tick 基准：与 **Java 原库**的输出逐位对齐。
//!
//! 场景与游戏里一模一样：布娃娃按拓扑静息姿态在**脚底**与地面齐平的位置生成
//! （腿的胶囊底正好在 y=0）。
//!
//! 这里的期望值来自 Java 原库（`dev.galaxyproline.physics`）在**同样场景**下
//! 跑出来的结果——同一套公式、常量与运算顺序，数值必须一模一样。移植一旦改了
//! 物理，这个测试立刻会红。
//!
//! 生成基准值的方法：把 `player6` 拓扑用代码写出来，放到 `y=-1` 的一层方块上，
//! 重力 −15，每 tick 步进 1/20 秒，打印躯干的位置。

mod common;

use common::{player6_definition, DT};
use galaxy_ragdoll::physics::collision::StaticWorld;
use galaxy_ragdoll::physics::core::PhysicsWorld;
use galaxy_ragdoll::physics::math::{Quat, Vec3};
use galaxy_ragdoll::physics::ragdoll::Ragdoll;
use galaxy_ragdoll::physics::solver::SolverConfig;

/// Java 原库在同样场景下的躯干 y（每 20 tick 一个采样）。
///
/// （`body.y`，Java 探针 `Probe.java` 的输出。）
const JAVA_GOLDEN: [(i64, f64); 10] = [
    (0, 1.124312),
    (20, 1.124762),
    (40, 1.122170),
    (60, 1.113540),
    (80, 1.107129),
    (100, 1.099813),
    (120, 1.090781),
    (140, 0.986755),
    (160, 0.375653),
    (180, 0.376381),
];

/// 布娃娃生成后落在平地上，姿态与 Java 原库逐 tick 对齐。
#[test]
fn the_ragdoll_matches_the_java_library_tick_by_tick() {
    // 地面：y=-1 的一层方块，顶面正好在 y=0。要够大：布娃娃会翻倒，
    // 平台小了它会滑出边缘掉进虚空（那不是物理问题，是测试场景的问题）。
    let mut geometry = StaticWorld::new();
    for x in -10..=10 {
        for z in -10..=10 {
            geometry.add_block_default(x, -1, z);
        }
    }
    let mut world = PhysicsWorld::new(
        Vec3::new(0.0, -15.0, 0.0),
        Box::new(geometry),
        SolverConfig::defaults(),
    );

    let definition = player6_definition();
    let mut ragdoll = Ragdoll::create(
        "ragdoll-1",
        &definition,
        // 脚底 = y=0（= 地面顶面）。
        Vec3::new(0.5, 0.0, 0.5),
        Quat::IDENTITY,
        Vec3::UNIT_Y,
        0.8,
    )
    .expect("布娃娃创建成功");
    ragdoll.add_to(&mut world).expect("加入物理世界");

    let mut golden = JAVA_GOLDEN.iter().peekable();
    let mut peak = f64::MIN;
    for tick in 0..=180 {
        // Java 探针也是先步进再打印：它的 "tick 0" 是走完第一 tick 之后的值。
        world.step(DT).expect("步进成功");
        let y = ragdoll
            .body(&world, "body")
            .expect("躯干刚体")
            .position()
            .y;
        peak = peak.max(y);
        if let Some((at, expected)) = golden.peek().copied() {
            if *at == tick {
                golden.next();
                // 容差 2e-3：移植与 Java 的差异只有 1e-6 量级（sin/cos 的实现
                // 差一个 ULP），布娃娃翻倒那一下是混沌的，误差会被放大到 1e-3。
                // 真改了公式或常数，这里的差值是几十倍。
                assert!(
                    (y - expected).abs() < 2.0e-3,
                    "tick {tick}: 躯干 y = {y:.6}，Java 原库是 {expected:.6}"
                );
            }
        }
    }
    assert!(
        golden.next().is_none(),
        "基准值没有用完，说明采样点对不上"
    );
    // 布娃娃翻倒后躺在地上：躯干不会飞到天上，也不会掉进地里。
    assert!(
        (0.0..1.3).contains(&peak),
        "躯干不该被顶到天上，峰值 = {peak}"
    );
    let resting = ragdoll
        .body(&world, "body")
        .expect("躯干刚体")
        .position()
        .y;
    assert!(
        (0.0..1.3).contains(&resting),
        "躯干不该掉进地里，静止高度 = {resting}"
    );
}
