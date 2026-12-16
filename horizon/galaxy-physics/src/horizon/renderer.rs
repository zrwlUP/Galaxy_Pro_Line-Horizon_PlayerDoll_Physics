//! 用玩家真实皮肤把布娃娃画成玩家模型。
//!
//! ## 为什么走「实体渲染器」这条路
//!
//! typed API 的**世界空间**绘制上下文（`WorldDrawContext`）只有线和无贴图的面：
//! 带贴图的模型部件（`model_part`）只存在于**实体的局部上下文**里。
//! 而布娃娃是永久的、不是实体，死玩家的实体 20 tick 后就没了——
//! 所以不能靠死玩家自己画。
//!
//! 于是用 Horizon 自带的机制绕开这堵墙：
//!
//! * 模组声明一个 content 实体类型（`data/galaxy_physics/horizon/entity_type/ragdoll.json`）
//!   当**锚点实体**；服务端每 tick 把它挪到布娃娃根节点上。
//! * 客户端给这个类型注册一个渲染器。渲染器的姿势栈起点就是**实体的位置**
//!   （世界空间），而 `model_part` 能指定 sprite 名——皮肤在共享图集里的
//!   sprite 名就是皮肤 URL ⇒ 带真实皮肤的玩家模型就画出来了。
//!
//! ⚠️ 锚点模板**必须**是 living（`minecraft:villager`），**不能**是投射物
//! （`minecraft:snowball`）：客户端会对投射物类型**自己跑一套本地物理**，把锚点
//! 拉到地面，而服务端把锚点钉在渲染原点 ⇒ 两边不一致 ⇒ 尸体整体画偏。
//! 生物模板在客户端是服务端权威的，客户端的锚点坐标就等于服务端的。
//! 实测见 [`crate::horizon::server::summon_anchor`] 的注释。
//!
//! 不用 native / mixin，不用重建游戏。
//!
//! ## 坐标约定
//!
//! 照搬 Java `RagdollModelRenderer.applySegment`，顺序一步不改：
//!
//! ```text
//! translate(相对锚点的位移)
//!   × 物理朝向（四元数）
//!   × R_y(π)            模型前(−Z) → 物理前(+Z)
//!   × scale(−1,−1,1)    模型 +Y(下) → 世界上方
//!   × translate(−center) 模型方块中心对到胶囊中心
//! ```
//!
//! 「相对锚点的位移」= `身体的世界坐标 − 渲染原点`，而**渲染原点就是同一采样
//! 时刻插值出来的根节点位置**——锚点实体正好钉在那个位置上（贴体锚点，见
//! [`crate::horizon::server::follow_anchor`]）。于是这个差值摆到锚点实体上之后，
//! 世界坐标就是物理算出来的**绝对坐标**——和 Java 主模组
//! `transform.position() - camera` 一个口径。
//!
//! ⚠️ 锚点与姿态**必须用同一对帧插值**：引擎插值锚点位置用的是"上一 tick →
//! 本 tick"按 partial 插，我们的姿态也必须用同样的两帧、同样的 partial，
//! 否则整具尸体会整体偏掉一 tick 的位移（下落时约半格，画面上就是"画高一点、
//! 然后下落"）。喂快照的时机因此改成"渲染时喂"，见
//! [`crate::horizon::state::pump`]。
//!
//! 盔甲用同一套变换（主模组的 `RagdollArmorRenderer` 也是这么做的：它复用
//! `RagdollModelRenderer.applySegment`）；手持物在这之后还要接上原版
//! `HeldItemLayer` 的那几步（手臂枢轴 → 绕 X −90° → 绕 Y 180° → 手掌偏移），
//! 见 [`draw_hand_items`]。

use std::sync::{LazyLock, Mutex};

use mod_api::{
    BlockEntityDrawContext, ClientHost, EntityRenderState, EntityRenderer, ItemDisplayContext,
    ItemStack, ModelPart,
};

use crate::physics::math::{Quat, Vec3};

use super::equipment::{self, ArmorSlot};
use super::player_model::{self, Segment};
use super::playerskin::FALLBACK_SKIN;
use super::state;

/// 锚点实体的类型 id。
///
/// 对应包里的 `data/galaxy_physics/horizon/entity_type/ragdoll.json`。
pub const ENTITY_TYPE: &str = "galaxy_physics:ragdoll";

/// 宽手臂玩家模型层。
const LAYER_WIDE: &str = "minecraft:player#main";
/// 细手臂玩家模型层。
const LAYER_SLIM: &str = "minecraft:player_slim#main";
/// 鞘翅的模型层（翅膀可能在玩家模型里，也可能单独一层——几种都试）。
const LAYER_ELYTRA: [&str; 3] = [
    "minecraft:elytra#main",
    "minecraft:elytra",
    "minecraft:player#elytra",
];

/// 盔甲的模型层。
///
/// Horizon 26.3 按槽位分开画盔甲：头盔、胸甲、靴子各一层，护腿单独一层
/// （`player#leggings`）。每层只画自己那部分的部件。
const ARMOR_LAYERS: [(ArmorSlot, &str); 4] = [
    (ArmorSlot::Head, "minecraft:player#helmet"),
    (ArmorSlot::Chest, "minecraft:player#chestplate"),
    (ArmorSlot::Legs, "minecraft:player#leggings"),
    (ArmorSlot::Feet, "minecraft:player#boots"),
];

/// 白色（不染色）。`model_part` 的 tint 是 `0xRRGGBB`。
const TINT_WHITE: u32 = 0x00FF_FFFF;

/// 烘焙好的玩家模型。
///
/// 烘焙一次就够：API 文档说「烘一次，像渲染器那样，每帧只摆姿势」；
/// 而且**玩家模型层是「没有生物用的原版层」、每次调用都要重读资源**，很慢。
static MODELS: LazyLock<Mutex<Models>> = LazyLock::new(|| Mutex::new(Models::default()));

/// 两套玩家模型 + 盔甲模型。
#[derive(Default)]
struct Models {
    /// 宽手臂（Steve）。
    wide: Option<ModelPart>,
    /// 细手臂（Alex）。
    slim: Option<ModelPart>,
    /// 盔甲模型：按槽位。
    armor: Vec<(ArmorSlot, ModelPart)>,
    /// 鞘翅的翅膀模型（单独一层时才有；几种层名都试）。
    elytra: Vec<ModelPart>,
}

/// 按"皮肤层位"改过的玩家模型（玩家在设置里关掉的那些层不画）。
///
/// 键是 `(细手臂?, 皮肤层位)`；同一组设置只改一次，之后直接复用。
///
/// 单独一个静态：改模型要**可变**借用，而渲染时盔甲模型那边要**不可变**借用
/// 同一把锁——分开放才不会互相卡住。
static VARIANTS: LazyLock<Mutex<std::collections::HashMap<(bool, u8), ModelPart>>> =
    LazyLock::new(|| Mutex::new(std::collections::HashMap::new()));

/// 皮肤层位（`PlayerModelPart`）与模型部件名的对应。
///
/// 原版：`CAPE=0x01, JACKET=0x02, LEFT_SLEEVE=0x04, RIGHT_SLEEVE=0x08,
/// LEFT_PANTS=0x10, RIGHT_PANTS=0x20, HAT=0x40`。
///
/// ⚠️ **披风不在这里**：披风不是玩家模型里的一层（它是独立的一张贴图 +
/// 一个单独的 `cloak` 部件），画法见 [`draw_cape`]。
const SKIN_PART_PARTS: [(u8, &str); 6] = [
    (0x40, "hat"),
    (0x02, "jacket"),
    (0x04, "left_sleeve"),
    (0x08, "right_sleeve"),
    (0x10, "left_pants"),
    (0x20, "right_pants"),
];

/// 披风层位（`PlayerModelPart.CAPE`）。
const SKIN_PART_CAPE: u8 = 0x01;

/// 按皮肤层位备好一份玩家模型（关掉的层不画）。
///
/// 收包时做一次（每种设置只做一次，之后直接复用）。
pub fn ensure_variant(slim: bool, bits: u8) {
    if bits == super::server::ALL_SKIN_PARTS {
        return;
    }
    let Ok(models) = MODELS.lock() else {
        return;
    };
    let key = (slim, bits);
    if VARIANTS
        .lock()
        .map(|variants| variants.contains_key(&key))
        .unwrap_or(true)
    {
        return;
    }
    let base = if slim {
        models.slim.clone()
    } else {
        models.wide.clone()
    };
    let Some(mut model) = base else {
        return;
    };
    for (bit, name) in SKIN_PART_PARTS {
        if bits & bit == 0 {
            hide_named(&mut model, name);
        }
    }
    if let Ok(mut variants) = VARIANTS.lock() {
        variants.insert(key, model);
    }
}

/// 在模型树里按名字找部件并把它藏起来（连它的子部件一起不画）。
fn hide_named(part: &mut ModelPart, name: &str) -> bool {
    if let Some(child) = part.get_child_mut(name) {
        child.visible = false;
        return true;
    }
    for (_, child) in part.children_mut() {
        if hide_named(child, name) {
            return true;
        }
    }
    false
}

/// 在模型树里按名字找部件（递归）。
fn find_part<'a>(part: &'a ModelPart, name: &str) -> Option<&'a ModelPart> {
    if let Some(child) = part.get_child(name) {
        return Some(child);
    }
    for (_, child) in part.children() {
        if let Some(found) = find_part(child, name) {
            return Some(found);
        }
    }
    None
}

/// 烘焙玩家模型与盔甲模型（客户端 setup 时调用）。
pub fn bake(host: &dyn ClientHost) {
    let wide = host.bake_layer(LAYER_WIDE);
    let slim = host.bake_layer(LAYER_SLIM);
    let elytra = LAYER_ELYTRA
        .iter()
        .filter_map(|layer| host.bake_layer(layer))
        .collect();
    let armor = ARMOR_LAYERS
        .iter()
        .filter_map(|(slot, layer)| host.bake_layer(layer).map(|model| (*slot, model)))
        .collect();
    if let Ok(mut models) = MODELS.lock() {
        models.wide = wide;
        models.slim = slim;
        models.armor = armor;
        models.elytra = elytra;
    }
}

/// 玩家模型烘焙好了吗？
///
/// 没烘好的话，线框那条退路才顶上（见 [`crate::horizon::render`]）。
pub fn model_ready() -> bool {
    MODELS
        .lock()
        .map(|models| models.wide.is_some())
        .unwrap_or(false)
}

/// 布娃娃的客户端渲染器。
///
/// 每具布娃娃对应一个锚点实体；渲染器按实体 id 找回自己的姿态与皮肤。
pub struct RagdollRenderer;

impl EntityRenderer for RagdollRenderer {
    fn submit(
        &self,
        entity: &EntityRenderState,
        draw: &mut dyn BlockEntityDrawContext,
    ) -> Result<(), String> {
        let Some(frame) = state::sample_entity(entity.id, entity.partial as f64) else {
            // 这具布娃娃没有姿态（锚点是存档里留下的旧实体，物理状态已经没了）：
            // 什么都不画，让实体的默认画法接手。
            return Ok(());
        };
        let segments = player_model::segments(frame.slim);
        if segments.is_empty() {
            return Ok(());
        }
        // 渲染原点：**同一采样时刻**插值出来的根节点位置。
        //
        // 锚点实体就钉在这个位置上（贴体锚点），于是各段按
        // `身体的世界坐标 − 原点` 摆 ⇒ 画面上的世界坐标就是物理算出来的
        // 绝对坐标，和 Java 主模组一致。
        let origin = frame.origin;

        let Ok(models) = MODELS.lock() else {
            return Ok(());
        };
        let Ok(variants) = VARIANTS.lock() else {
            return Ok(());
        };
        // 玩家模型：按"皮肤层位"取（玩家在设置里关掉的层，这具尸体上一样关）。
        let model = if frame.skin_parts == super::server::ALL_SKIN_PARTS {
            if frame.slim {
                models.slim.as_ref()
            } else {
                models.wide.as_ref()
            }
        } else {
            variants.get(&(frame.slim, frame.skin_parts))
        };
        let Some(model) = model else {
            return Ok(());
        };

        // 皮肤：拿不到就用原版默认皮肤——**绝不因为拿不到皮肤就不画**。
        let skin = frame.skin.as_deref().unwrap_or(FALLBACK_SKIN);
        for segment in segments {
            let Some(body) = frame.bodies.get(segment.node) else {
                continue;
            };
            let Some(part) = model.get_child(segment.part) else {
                continue;
            };
            draw_segment(draw, segment, body, origin, part, skin);
        }

        // 披风：独立的一张贴图，画在躯干后面。
        draw_cape(draw, &frame, segments, origin, model, &models.elytra);

        // 盔甲：压在皮肤之上。
        draw_armor(draw, &frame, segments, origin, &models.armor, &models.elytra);

        // 两只手拿着的东西。
        draw_hand_items(draw, &frame, segments, origin, model);
        Ok(())
    }
}

/// 披风贴图在图集里的**候选** sprite 名。
///
/// 披风是**另一张贴图**（玩家档案里的 `CAPE`），图集里的键名没有文档：
/// 皮肤是 `skins/<哈希>`，披风可能也在 `skins/` 下，也可能单独一个 `capes/`。
///
/// ⇒ 两种都试；`model_part` 对不认识的 sprite 返回 false ⇒ 画不出来就换下一个。
fn cape_sprites(sprite: &str) -> Vec<String> {
    let mut out = vec![sprite.to_owned()];
    if let Some(rest) = sprite.strip_prefix("skins/") {
        out.push(format!("capes/{rest}"));
        out.push(format!("cape/{rest}"));
        out.push(format!("skins/cape_{rest}"));
        out.push(rest.to_owned());
    }
    out
}

/// 找披风那个薄板部件。
///
/// ⚠️ **原版里披风与鞘翅共用同一个部件**（玩家模型里的 `cloak`：10×16×1 的薄板）：
/// 披风用它挂一块披风的贴图，鞘翅用它当翅膀。
///
/// ⇒ 玩家模型里找 `cloak`/`cape`，**鞘翅的模型层里也要找**（原版的鞘翅层
/// 就是这块薄板）。找不到或那块板子没有几何（空部件）都算没有。
fn find_cape_part<'a>(player: &'a ModelPart, elytra: &'a [ModelPart]) -> Option<&'a ModelPart> {
    for root in std::iter::once(player).chain(elytra.iter()) {
        for name in ["cloak", "cape"] {
            if let Some(part) = find_part(root, name) {
                if !part.polygons.is_empty() {
                    return Some(part);
                }
            }
        }
    }
    None
}

/// 玩家**看得见**披风吗（设置里没把披风关掉）？
fn cape_visible(frame: &state::EntityFrame) -> bool {
    frame.skin_parts & SKIN_PART_CAPE != 0
}

/// 画披风。
///
/// 披风是**独立的一张贴图**（玩家档案里的 `CAPE`），挂在躯干后面那块
/// 披风薄板上（`cloak` 部件）。
///
/// ⚠️ 两条规矩：
///
/// * 玩家在设置里**关掉**披风 ⇒ 不画；
/// * 穿着**鞘翅**时，鞘翅的翅膀用**披风的贴图**（原版就是这样，见 [`draw_armor`]），
///   但披风本身照样画（用户实测：披风开着时尸体上要看得见披风）。
fn draw_cape(
    draw: &mut dyn BlockEntityDrawContext,
    frame: &state::EntityFrame,
    segments: &[Segment],
    origin: [f64; 3],
    model: &ModelPart,
    elytra: &[ModelPart],
) {
    let Some(cape) = frame.cape.as_deref() else {
        return;
    };
    if !cape_visible(frame) {
        return;
    }
    let Some(part) = find_cape_part(model, elytra) else {
        // 找不到披风那块薄板 ⇒ 不画（宁可没有，也不要画成别的东西）。
        return;
    };
    let Some(body) = frame.bodies.get("body") else {
        return;
    };
    let Some(segment) = segments.iter().find(|segment| segment.node == "body") else {
        return;
    };
    for sprite in cape_sprites(cape) {
        if draw_cape_plane(draw, segment, body, origin, part, &sprite) {
            return;
        }
    }
}

/// 画披风那块薄板。
///
/// ⚠️ **必须把它推到背后**：原版 `CapeLayer` 在画之前先
/// `translate(0, 0, 0.125)`——玩家模型里那块薄板本来是**贴在躯干正中间**的，
/// 不推出去就埋在身体里看不见（用户实测"披风开着但看不到"）。
///
/// 这里是**模型空间**（+Y 向下、前方 −Z），模型空间的 +Z 就是背后 ✓。
fn draw_cape_plane(
    draw: &mut dyn BlockEntityDrawContext,
    segment: &Segment,
    body: &crate::physics::state::BodyTransform,
    origin: [f64; 3],
    part: &ModelPart,
    sprite: &str,
) -> bool {
    draw.push();
    let offset = [
        (body.position.x - origin[0]) as f32,
        (body.position.y - origin[1]) as f32,
        (body.position.z - origin[2]) as f32,
    ];
    draw.translate(offset);
    apply_orientation(draw, body.orientation);
    draw.rotate_about([0.0, 1.0, 0.0], 180.0, [0.0; 3]);
    draw.scale([-1.0, -1.0, 1.0]);
    draw.translate([
        -(segment.center[0] as f32),
        -(segment.center[1] as f32),
        -(segment.center[2] as f32),
    ]);
    // 推到背后（原版 `CapeLayer` 的 `translate(0, 0, 0.125)`）。
    draw.translate([0.0, 0.0, 0.125]);
    let ok = draw.model_part(part, sprite, TINT_WHITE);
    draw.pop();
    ok
}

/// 画一段：把「胶囊中心 + 四元数」变成模型方块要用的位姿。
///
/// 返回皮肤贴图有没有画出来（sprite 不在图集里就是没有）。
fn draw_segment(
    draw: &mut dyn BlockEntityDrawContext,
    segment: &Segment,
    body: &crate::physics::state::BodyTransform,
    origin: [f64; 3],
    part: &ModelPart,
    sprite: &str,
) -> bool {
    draw_segment_painted(draw, segment, body, origin, part, sprite, TINT_WHITE, true)
}

/// 画一段**盔甲**：贴图找不到时**什么都不画**。
///
/// ⚠️ 盔甲**绝不能**退回皮肤贴图：盔甲层上叠一层皮肤贴图，就是用户实测看到的
/// "官方默认的皮肤纹理"（模组盔甲的贴图名拼错 ⇒ 找不到 ⇒ 画上皮肤）。
/// 宁可少画一件盔甲，也不要画成别的东西。
fn draw_armor_part(
    draw: &mut dyn BlockEntityDrawContext,
    segment: &Segment,
    body: &crate::physics::state::BodyTransform,
    origin: [f64; 3],
    part: &ModelPart,
    sprite: &str,
    tint: u32,
) -> bool {
    draw_segment_painted(draw, segment, body, origin, part, sprite, tint, false)
}

/// 画一段，带 tint。
///
/// `fallback_skin`：贴图找不到时是否退回原版默认皮肤（只有**皮肤**该退；
/// 盔甲不该退，见 [`draw_armor_part`]）。
///
/// 返回贴图有没有画出来（sprite 不在图集里就是没有）。
fn draw_segment_painted(
    draw: &mut dyn BlockEntityDrawContext,
    segment: &Segment,
    body: &crate::physics::state::BodyTransform,
    origin: [f64; 3],
    part: &ModelPart,
    sprite: &str,
    tint: u32,
    fallback_skin: bool,
) -> bool {
    draw.push();
    // 1. 位移到该段相对渲染原点的位置（= 相对锚点实体的位置）。
    let offset = [
        (body.position.x - origin[0]) as f32,
        (body.position.y - origin[1]) as f32,
        (body.position.z - origin[2]) as f32,
    ];
    draw.translate(offset);
    // 2. 物理朝向。
    apply_orientation(draw, body.orientation);
    // 3. 模型坐标 → 世界坐标：模型前(−Z) 对上物理前(+Z)，模型 +Y(下) 翻成上。
    draw.rotate_about([0.0, 1.0, 0.0], 180.0, [0.0; 3]);
    draw.scale([-1.0, -1.0, 1.0]);
    // 4. 方块中心对到胶囊中心。
    draw.translate([
        -(segment.center[0] as f32),
        -(segment.center[1] as f32),
        -(segment.center[2] as f32),
    ]);
    // 5. 画。皮肤还没下好时退回原版默认皮肤——**绝不因为拿不到皮肤就不画**。
    //    盔甲没有默认皮肤可退：贴图不在图集里就是没有。
    let ok = draw.model_part(part, sprite, tint)
        || (fallback_skin && draw.model_part(part, FALLBACK_SKIN, tint));
    draw.pop();
    ok
}

/// 画死者身上的盔甲。
///
/// **一律走装备贴图**（`model_part` + 装备资产的 sprite）：
///
/// * 原版盔甲 → `entity/equipment/humanoid/<材质>`（护腿是 `humanoid_leggings`）。
/// * 模组盔甲 → `<模组>:entity/equipment/humanoid/<资产>`——用**它自己的**装备贴图，
///   资源包改那张贴图就生效。
/// * 染色的颜色从物品 NBT 的 `minecraft:dyed_color` 取，做 tint 乘在贴图上
///   （装备贴图是灰白的，乘上染料色就是正确的颜色）。
///
/// ⚠️ **不走物品模型**（`draw.item`）：物品模型画出来是"背包里那个图标"（一片扁的），
/// 叠在玩家模型上又怪又不像盔甲——用户实测"染色盔甲以错误的方式渲染"。
///
/// 各槽位画哪些部件照搬主模组 `RagdollArmorRenderer.partsFor`：
/// 头盔画头（连同帽子那层），胸甲画躯干与两条手臂，护腿画躯干与两条腿，
/// 靴子只画两条腿——免得"靴子把整条腿涂满"。
fn draw_armor(
    draw: &mut dyn BlockEntityDrawContext,
    frame: &state::EntityFrame,
    segments: &[Segment],
    origin: [f64; 3],
    armor: &[(ArmorSlot, ModelPart)],
    elytra: &[ModelPart],
) {
    // 解好的盔甲（收包时解好的真物品）：染色颜色与（鞘翅的退路）真物品都在这儿。
    let armor_set = state::armor_of(&frame.id);
    for (index, (slot, item)) in [
        (ArmorSlot::Head, &frame.equipment.head),
        (ArmorSlot::Chest, &frame.equipment.chest),
        (ArmorSlot::Legs, &frame.equipment.legs),
        (ArmorSlot::Feet, &frame.equipment.feet),
    ]
    .into_iter()
    .enumerate()
    {
        let Some(item) = item else {
            continue;
        };
        let Some((_, model)) = armor.iter().find(|(candidate, _)| *candidate == slot) else {
            continue;
        };

        // 装备资产 → 装备贴图 sprite（**逐个试**，见 [`equipment::armor_sprites`]）。
        //
        // **这是模组盔甲真正的身份**：原版从物品 id 推（`minecraft:diamond_chestplate`
        // → `minecraft:diamond`），模组从物品定义的 `minecraft:equippable` 组件的
        // `asset_id` 读（服务端读出来发给我们；见 `server::equipment_asset_of`）。
        let Some(asset) = item.asset.as_deref() else {
            continue;
        };
        let sprites = equipment::armor_sprites(asset, slot);
        if sprites.is_empty() {
            continue;
        }

        // 染色：装备贴图是灰白的，tint 是**乘**在贴图上的 ⇒ 乘上染料色。
        let tint = match armor_set.as_ref().and_then(|set| set.colors[index]) {
            Some(color) => color & 0x00FF_FFFF,
            None => TINT_WHITE,
        };

        // 鞘翅：翅膀不是普通盔甲部件，走它自己的部件（见 `elytra_wings`）。
        if asset == equipment::ELYTRA_ASSET {
            // 玩家**看得见**披风时，鞘翅的翅膀用**披风**的贴图——原版就是这样
            // （披风与鞘翅共用那块薄板）。披风被关掉 ⇒ 用鞘翅自己的装备贴图。
            //
            // ⚠️ 但披风的贴图**不一定在图集里**（玩家把披风关掉 ⇒ 游戏没去下载
            // 它）⇒ 披风的候选**排在前面但不是唯一**：画不出来就接着用鞘翅自己的
            // 装备贴图。否则翅膀会整个消失（用户实测"鞘翅没显示"）。
            let mut sprites = Vec::new();
            if cape_visible(frame) {
                if let Some(cape) = frame.cape.as_deref() {
                    sprites.extend(cape_sprites(cape));
                }
            }
            sprites.extend(equipment::armor_sprites(asset, slot));
            match elytra_wings(model, elytra) {
                Some((left, right)) => {
                    let Some(body) = frame.bodies.get("body") else {
                        continue;
                    };
                    let Some(segment) = segments.iter().find(|segment| segment.node == "body") else {
                        continue;
                    };
                    for sprite in &sprites {
                        let mut drew = false;
                        for part in [left, right] {
                            drew |= draw_armor_part(draw, segment, body, origin, part, sprite, tint);
                        }
                        if drew {
                            break;
                        }
                    }
                }
                None => {
                    // 没找到翅膀部件 ⇒ 退回物品模型（鞘翅的物品模型本身就是一副翅膀）。
                    let Some(stack) = armor_set.as_ref().and_then(|set| set.pieces[index].clone())
                    else {
                        continue;
                    };
                    draw_item_at_body(draw, frame, origin, &stack);
                }
            }
            continue;
        }

        // 逐个候选 sprite 试：第一个画得出来的算对。
        for sprite in &sprites {
            let mut drew_any = false;
            for (node, part_names) in armor_parts(slot) {
                let Some(body) = frame.bodies.get(*node) else {
                    continue;
                };
                let Some(segment) = segments.iter().find(|segment| segment.node == *node) else {
                    continue;
                };
                for part_name in part_names.iter() {
                    let Some(part) = model.get_child(part_name) else {
                        continue;
                    };
                    drew_any |= draw_armor_part(draw, segment, body, origin, part, sprite, tint);
                }
            }
            if drew_any {
                break;
            }
        }
    }
}

/// 鞘翅的翅膀部件（左右各一）。
///
/// 翅膀**可能在玩家模型里**（子部件名带 `wing`），也**可能在单独的模型层里**
/// （原版是 `minecraft:elytra`）——按**名字**找，不写死部件名：
/// 不同实现里它可能叫 `left_wing` / `elytra_left_wing` / `wing_left`。
fn elytra_wings<'a>(
    player: &'a ModelPart,
    elytra: &'a [ModelPart],
) -> Option<(&'a ModelPart, &'a ModelPart)> {
    if let Some(wings) = find_wings(player) {
        return Some(wings);
    }
    for layer in elytra {
        if let Some(wings) = find_wings(layer) {
            return Some(wings);
        }
    }
    None
}

/// 在模型树里找「左翅膀 + 右翅膀」。
fn find_wings(root: &ModelPart) -> Option<(&ModelPart, &ModelPart)> {
    let mut left = None;
    let mut right = None;
    collect_wings(root, &mut left, &mut right, 0);
    match (left, right) {
        (Some(left), Some(right)) => Some((left, right)),
        _ => None,
    }
}

/// 递归找名字里带 `wing` 的部件（左边一个、右边一个）。
fn collect_wings<'a>(
    part: &'a ModelPart,
    left: &mut Option<&'a ModelPart>,
    right: &mut Option<&'a ModelPart>,
    depth: u32,
) {
    if depth > 4 {
        return;
    }
    for (name, child) in part.children() {
        let lower = name.to_ascii_lowercase();
        if lower.contains("wing") {
            if lower.contains("left") {
                *left = Some(child);
            } else if lower.contains("right") {
                *right = Some(child);
            }
        }
        collect_wings(child, left, right, depth + 1);
    }
}

/// 把一件物品画在**躯干**上（物品模型那一路）。
///
/// ⚠️ 这是**退路**，不是常规画法：物品模型是"盔甲的平面图标"，形状与原版盔甲
/// 不同。常规画法是装备贴图（见 [`draw_armor`]）。
///
/// 什么时候用：鞘翅在模型里找不到翅膀部件（`left_wing` / `right_wing`）时，
/// 退到物品模型——鞘翅的物品模型本身就是一副翅膀的形状，至少能显示出来，
/// 而且尊重资源包（游戏自己的物品模型解析会读资源包）。
fn draw_item_at_body(
    draw: &mut dyn BlockEntityDrawContext,
    frame: &state::EntityFrame,
    origin: [f64; 3],
    stack: &ItemStack,
) {
    let Some(body) = frame.bodies.get("body") else {
        return;
    };
    let Some(segment) = player_model::segments(frame.slim)
        .iter()
        .find(|segment| segment.node == "body")
    else {
        return;
    };
    draw.push();
    let offset = [
        (body.position.x - origin[0]) as f32,
        (body.position.y - origin[1]) as f32,
        (body.position.z - origin[2]) as f32,
    ];
    draw.translate(offset);
    apply_orientation(draw, body.orientation);
    draw.rotate_about([0.0, 1.0, 0.0], 180.0, [0.0; 3]);
    draw.scale([-1.0, -1.0, 1.0]);
    draw.translate([
        -(segment.center[0] as f32),
        -(segment.center[1] as f32),
        -(segment.center[2] as f32),
    ]);
    draw.item(stack, ItemDisplayContext::Fixed, None, 0);
    draw.pop();
}

/// 各槽位的盔甲要画哪些部件：`(物理节点名, 模型部件名)`。
fn armor_parts(slot: ArmorSlot) -> &'static [(&'static str, &'static [&'static str])] {
    match slot {
        ArmorSlot::Head => &[("head", &["head", "hat"])],
        ArmorSlot::Chest => &[
            ("body", &["body"]),
            ("armL", &["left_arm"]),
            ("armR", &["right_arm"]),
        ],
        ArmorSlot::Legs => &[
            ("body", &["body"]),
            ("legL", &["left_leg"]),
            ("legR", &["right_leg"]),
        ],
        ArmorSlot::Feet => &[("legL", &["left_leg"]), ("legR", &["right_leg"])],
    }
}

/// 画两只手拿着的东西。
///
/// 变换**一步不差地照搬** Java 主模组 `RagdollModelRenderer.renderHeldItem`
/// （那套数学本身照搬的是原版 `HeldItemLayer#renderArmWithItem`）：
///
/// 1. `applySegment`：与身体同一套变换（位移 → 物理朝向 → `R_y(π)` → `scale(−1,−1,1)`
///    → `translate(−center)`）。
/// 2. `ModelPart.translateAndRotate`：手臂方块自己的枢轴与旋转。
/// 3. 原版手持物变换：绕 X 转 −90°、绕 Y 转 180°。
/// 4. 手掌偏移：右手 `−1/16 + 2/16`，左手 `+1/16 − 2/16`；y `0.125`、z `−0.625`。
///
/// 物品自身的显示变换（`thirdperson_righthand` 那一套）由物品模型带，
/// `draw.item` 会自己套上——所以这里**不要**再翻坐标系。
fn draw_hand_items(
    draw: &mut dyn BlockEntityDrawContext,
    frame: &state::EntityFrame,
    segments: &[Segment],
    origin: [f64; 3],
    model: &ModelPart,
) {
    // 主手在哪只胳膊：玩家可以在设置里把主手换成左手（"自定义皮肤"那一栏）。
    let (main_arm, off_arm) = if frame.main_hand_left {
        (
            ("armL", "left_arm", ItemDisplayContext::ThirdPersonLeftHand),
            ("armR", "right_arm", ItemDisplayContext::ThirdPersonRightHand),
        )
    } else {
        (
            ("armR", "right_arm", ItemDisplayContext::ThirdPersonRightHand),
            ("armL", "left_arm", ItemDisplayContext::ThirdPersonLeftHand),
        )
    };
    for (node, part_name, hand, display) in [
        (main_arm.0, main_arm.1, mod_api::Hand::Main, main_arm.2),
        (off_arm.0, off_arm.1, mod_api::Hand::Off, off_arm.2),
    ] {
        // 真物品优先（带组件：染色、名字、模组物品的数据）。
        // 解不出来就退回「物品键 + 数量」——至少画得出是什么东西。
        let stack = state::hand_stack_of(&frame.id, hand).or_else(|| {
            let (key, count) = state::hand_item_of(&frame.id, hand)?;
            ItemStack::new(key, count)
        });
        let Some(stack) = stack else {
            continue;
        };
        let Some(body) = frame.bodies.get(node) else {
            continue;
        };
        let Some(segment) = segments.iter().find(|segment| segment.node == node) else {
            continue;
        };
        let Some(part) = model.get_child(part_name) else {
            continue;
        };
        // ⚠️ 偏移看的是**胳膊**（不是"主手/副手"）：原版 `HeldItemLayer` 是按
        // `HumanoidArm`（左胳膊还是右胳膊）选那一套变换与显示上下文的。
        // 玩家把主手换成左手时，东西在**左胳膊**里 ⇒ 用左手的那一套。
        let left = node == "armL";

        draw.push();
        // 1. 与身体同一套变换（Java `applySegment`）。
        let offset = [
            (body.position.x - origin[0]) as f32,
            (body.position.y - origin[1]) as f32,
            (body.position.z - origin[2]) as f32,
        ];
        draw.translate(offset);
        apply_orientation(draw, body.orientation);
        draw.rotate_about([0.0, 1.0, 0.0], 180.0, [0.0; 3]);
        draw.scale([-1.0, -1.0, 1.0]);
        draw.translate([
            -(segment.center[0] as f32),
            -(segment.center[1] as f32),
            -(segment.center[2] as f32),
        ]);
        // 2. 手臂方块自己的枢轴与旋转（Java `ModelPart.translateAndRotate`）。
        draw.translate([part.x / 16.0, part.y / 16.0, part.z / 16.0]);
        if part.z_rot != 0.0 {
            draw.rotate_about([0.0, 0.0, 1.0], part.z_rot.to_degrees(), [0.0; 3]);
        }
        if part.y_rot != 0.0 {
            draw.rotate_about([0.0, 1.0, 0.0], part.y_rot.to_degrees(), [0.0; 3]);
        }
        if part.x_rot != 0.0 {
            draw.rotate_about([1.0, 0.0, 0.0], part.x_rot.to_degrees(), [0.0; 3]);
        }
        // 3. 原版 `HeldItemLayer`：绕 X 转 −90°、绕 Y 转 180°。
        draw.rotate_about([1.0, 0.0, 0.0], -90.0, [0.0; 3]);
        draw.rotate_about([0.0, 1.0, 0.0], 180.0, [0.0; 3]);
        // 4. 手掌偏移（Java：`side/16 + shiftX/16, 0.125 + shiftY/16, −0.625 + shiftZ/16`）。
        //    ⚠️ 副手的 X 偏移必须**镜像**，否则两只手的物品会往同一侧跑。
        let (side, shift_x) = if left { (1.0, -2.0) } else { (-1.0, 2.0) };
        draw.translate([side / 16.0 + shift_x / 16.0, 0.125, -0.625]);
        // 5. 物品本体。
        draw.item(&stack, display, None, 0);
        draw.pop();
    }
}

/// 把物理四元数变成一次绕轴旋转。
///
/// Horizon 的绘制上下文只有「绕轴转多少度」，没有四元数。
/// 单位四元数 `(x, y, z, w)` 就是绕轴 `(x, y, z)` 转 `2·atan2(‖v‖, w)`，
/// 一次 `rotate_about` 就精确等价。
fn apply_orientation(draw: &mut dyn BlockEntityDrawContext, orientation: Quat) {
    let q = orientation.normalized();
    let axis = Vec3::new(q.x, q.y, q.z);
    let length = axis.length();
    if length < 1.0e-9 {
        // 单位四元数（或它的相反数）：不用转。
        return;
    }
    let angle = 2.0 * length.atan2(q.w);
    draw.rotate_about(
        [
            (axis.x / length) as f32,
            (axis.y / length) as f32,
            (axis.z / length) as f32,
        ],
        angle.to_degrees() as f32,
        [0.0; 3],
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 单位四元数不转；绕 Y 转 90° 的四元数拆出来是 90°。
    #[test]
    fn a_quaternion_becomes_one_axis_angle() {
        // 绕 +Y 转 90°：sin(45°), cos(45°)。
        let q = Quat::from_axis_angle(Vec3::UNIT_Y, std::f64::consts::FRAC_PI_2);
        let axis = Vec3::new(q.x, q.y, q.z);
        let length = axis.length();
        assert!(length > 1.0e-9);
        let angle = 2.0 * length.atan2(q.w);
        assert!((angle - std::f64::consts::FRAC_PI_2).abs() < 1.0e-9);
    }

    /// 相反数表示同一个旋转：角度会落在 (π, 2π]，但轴角等价。
    #[test]
    fn the_negated_quaternion_is_the_same_rotation() {
        let q = Quat::from_axis_angle(Vec3::UNIT_Y, std::f64::consts::FRAC_PI_2);
        let negated = Quat::new(-q.x, -q.y, -q.z, -q.w);
        let axis = Vec3::new(negated.x, negated.y, negated.z);
        let length = axis.length();
        let angle = 2.0 * length.atan2(negated.w);
        // 2π − 90° = 270°，绕同轴转 270° 等于绕反向轴转 90°。
        assert!((angle - 3.0 * std::f64::consts::FRAC_PI_2).abs() < 1.0e-9);
    }

    /// 盔甲的部件划分照搬主模组：靴子只画腿，护腿还要画躯干。
    #[test]
    fn the_armor_parts_follow_the_main_mod() {
        assert_eq!(armor_parts(ArmorSlot::Head), &[("head", &["head", "hat"][..])]);
        let feet = armor_parts(ArmorSlot::Feet);
        assert!(feet.iter().all(|(node, _)| node.starts_with("leg")));
        let legs = armor_parts(ArmorSlot::Legs);
        assert!(legs.iter().any(|(node, _)| *node == "body"));
    }
}
