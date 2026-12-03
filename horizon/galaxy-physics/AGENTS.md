# AGENTS.md — Horizon 原生布娃娃模组

本目录是 `galaxy_physics`（Horizon 原生 `.hmod` 模组）。
物理内核源码只有一份，在 `src/physics/`；独立测试 crate 在 `../galaxy-ragdoll/`，用 `#[path]` 引用同一份。

---

## ⚠️ 先读这个：Horizon 在线文档已失效

自 **2026-12-02** 起，Horizon 的**官网 / GitHub / 在线 API 手册都无法访问**。
**不要再去尝试联网查 Horizon API**——用下面的离线副本：

| 需要查什么 | 去哪查 |
|---|---|
| **精确查 API**（749 钩子 / 1652 类型 / 1779 句柄，全部带官方正文） | `python ../tools/horizon_api.py hooks <关键字>` ← **首选** |
| 引擎语义、踩过的坑、**实机挖出来的结论** | `../docs/HORIZON_API_REFERENCE.md` ← **先看这个** |
| 手册数据结构说明 + 本项目重点钩子的官方原文佐证 | `../docs/HORIZON_API_SURFACE.md` |
| **钩子 ↔ NeoForge/Fabric 对照速查**（源码形态里没有的信息） | `../docs/horizon-hooks-counterparts.md` |
| 全部钩子 + 事件结构体（含官方 doc 正文） | `../docs/horizon-mod-hooks.md` |
| Host 接口 + 核心类型方法 | `../docs/horizon-mod-host-api.md` |
| 打包规范 / 数据 schema / CLI | `../docs/horizon-pack-and-cli.md` |
| **权威原始来源**（6.8 MB JSON，官方手册的机器可读形态） | `../_offline/surface-f00125f6.json` |
| 权威原始来源（1.45 MB，官方手册的 Rust 源码形态） | `.horizon/sdk/api/crates/horizon-mod-vocab/generated/mod_api_generated.rs` |
| 只读镜像（4 个 SDK 版本快照） | `../_sdk_src/{f00125f6,6d765e0e,0b14f8ac,dd67b76f}/crates/` |
| 本机 CLI 帮助原文（启动器 / ctl / 打包器） | `../_offline/cli-help/` |

SDK commit：`f00125f61f794aaa3d4e950d301f353b35b6ee3d`。

**官网地址（已失效，留档）**：站点 `https://playhorizon.dev`；
文档仓库 `https://github.com/horizon-rust/horizon/blob/main/docs/modding/src/introduction.md`
（仓库内文档路径已知：`docs/modding/src/how-to/native-mods.md`、`docs/mod-browser.md`、
`docs/modpacks.md`、`docs/telemetry.md`）。

**`../tools/horizon_api.py` 是查 API 的唯一推荐入口**（零依赖，只用标准库）。
常用：`index` / `hooks <kw>` / `hooks <kw> --full` / `show <id>` / `find <kw>` /
`traits <kw>` / `types <kw>` / `neoforge <kw>`。带中文路径时先按通配符解析基址，别硬编码。

`HORIZON_API_REFERENCE.md` 里的 §1（实体/渲染/碰撞）、§2（载荷）、§3（输入）是本项目代价最高的知识，
**不要凭印象改这些地方**——每一条都有实机证据链。

---

## 硬性规则

1. **物理数值逐字照搬 Java**：公式、常量、运算顺序、阈值全部照搬
   `D:\GalaxyProLine物理Lib\src\main\java\dev\galaxyproline\physics\`，不做任何"优化"。
   Java 原库源码**绝对不改动**（事实来源）。
2. **物理内核零外部 crate**：手写 JSON 解析器 / base64 / SHA-1 都在本仓内。
3. **不要新增调试命令**；临时诊断代码在调查结束后**必须清除并重新发布干净包**。
4. **注释写中文**，写清"为什么"，特别是反直觉的地方。
5. 常量的文档用 `///`（`//!` 会报 E0753）。
6. **许可 = ARR**（原 `fabric.mod.json` 的 MIT 是占位符，以用户口述为准）。
   `fabric.mod.json` 不在 `.hmod` 包内。
7. **写代码前先查 `horizon_api.py`**，不要凭印象写 Horizon API。
   Hook 的 `counterparts` 字段直接给出 NeoForge/Fabric 对照名。

## 构建链路（顺序不能错）

```powershell
$env:CARGO_NET_OFFLINE='true'
$env:CARGO_TARGET_DIR = <base>\horizon\_cargo_target      # 必须 D 盘，C 盘紧张
Set-Location <base>\horizon\galaxy-physics; cargo check --offline
$env:HORIZON_SDK_BASE = <workspace>\_sdk_mirror             # 必须是父目录
& <base>\horizon\_tools\cargo-horizon-mod.exe build          # 必须在项目目录里跑
Copy-Item .\target\horizon-mod\galaxy_physics.hmod <AppData>\horizon\horizon-native-mods\galaxy_physics.hmod -Force
horizon-launcher.exe account select CCTL312
horizon-launcher.exe native-build --instance horizon --json --trust-native-code
```

**装完 hmod 必须重跑 `native-build`**，否则游戏跑的是旧源码。
路径含中文（`物理Lib`）⇒ 用通配符解析，不要硬编码。

## 本项目当前架构（2026-12-02）

- **贴体锚点**：服务端每 tick 把锚点实体 `teleport_to` 到尸体根节点；
  已取消 4 格 reanchor 阈值与换实体 churn；锚点**不能冻结 tick**（否则 `entity_size` 不触发）。
- **锚点模板必须是 living**（`minecraft:villager`）⇒ 客户端服务端权威，不会本地模拟。
- **服务端碰撞箱**靠 `entity_size` 清零（只管服务端）；客户端侧压不掉，只能保证"贴在尸体身上"。
- 渲染原点 = 同一采样时刻插值出的 ROOT（`"body"`）刚体位置；快照喂入时机在**渲染时**。
- 两条频道：快照 `galaxy_physics:ragdoll`（**raw**，服务端→客户端）；
  控制 `galaxy_physics:ragdoll_ctrl`（**typed `play_to_server` + `optional()`**，客户端→服务端）。
  ⚠️ raw 频道**不能**用于客户端→服务端。

## 测试与验收

```powershell
Set-Location <base>\horizon\galaxy-ragdoll; cargo test --offline    # 物理内核 34 项
Set-Location <base>\horizon\galaxy-physics; cargo test --offline    # 模组单测 31 项
```

实机验收必须在**主实例 `horizon`**、账号 `CCTL312`、用户的超平坦世界 `test`（`LevelName=ragdoll_test`）里做。
验收基线见 `../docs/HORIZON_API_REFERENCE.md` §10。

## 事实来源（只读）

- 物理库根：`D:\GalaxyProLine物理Lib\`（Java `src\main\java\dev\galaxyproline\physics\`）
- 主模组仓库：`D:\Galaxy Pro Line-No End By Murder\`（拖动逻辑在 `physics\ServerRagdolls.java` 行 258–386）
