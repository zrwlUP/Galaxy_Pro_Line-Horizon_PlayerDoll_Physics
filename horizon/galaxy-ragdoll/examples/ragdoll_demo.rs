//! 布娃娃演示：11 段人形从 3.2 格高释放，撞上台阶后坍塌。
//!
//! 对应 Java `dev.galaxyproline.physics.demo.RagdollDemo`。
//! 运行：`cargo run --example ragdoll_demo`
//!
//! 每 10 tick 打印一次 pos/vel/angVel/quat 与接触数，最后打印锚点误差。
//! 参考输出（tick 190）：`anchorError=0.0047`，各段线速度 < 0.08，角速度 < 0.6。

use galaxy_ragdoll::physics::demo::run_demo;

fn main() {
    if let Err(error) = run_demo(std::io::stdout()) {
        eprintln!("ragdoll demo failed: {error}");
        std::process::exit(1);
    }
}
