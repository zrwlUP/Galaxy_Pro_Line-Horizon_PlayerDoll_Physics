//! 尸体身上的装备：盔甲与手持物。
//!
//! 布娃娃画的是"死者本人"：除了皮肤，还该有他当时穿的盔甲和手里拿着的东西。
//!
//! 服务端在玩家死亡的那一刻把他的装备读下来（死亡后物品会掉在地上、盔甲也会
//! 被游戏收走），随"生成"消息发给客户端；客户端照着画。
//!
//! ## 盔甲贴图
//!
//! Horizon 26.3 把盔甲贴图做成了**装备资产**（equipment asset）：
//!
//! * 头盔/胸甲/靴子 → 实体图集里的 `entity/equipment/humanoid/<资产>`
//! * 护腿 → `entity/equipment/humanoid_leggings/<资产>`
//! * 鞘翅 → `entity/equipment/wings/<资产>`
//!
//! 资产名就是盔甲的材质（`diamond`、`leather`、`iron`、`gold`、`chainmail`、
//! `netherite`、`turtle_scute`）。原版盔甲按物品 id 推（物品 id 就是
//! `<材质>_<部位>`，只有海龟壳是 `turtle_helmet` 而资产叫 `turtle_scute`）；
//! 模组盔甲的资产写在物品定义的 `minecraft:equippable` 组件里（`asset_id`）。
//!
//! ## 为什么要带 NBT
//!
//! 只带物品 id 会丢掉**染色**这类组件：染色的皮革盔甲和没染的是同一个 id，
//! 光看 id 分不出来。所以装备里还带一份 `ItemStack` 的 NBT（`id` / `count` /
//! `components`），客户端据此还原出**真正的物品**。
//!
//! 有了真物品就能拿到**染色颜色**（`minecraft:dyed_color`）：装备贴图是灰白的
//! （原版皮革装备贴图本来就是给染色用的），而 `model_part` 的 tint 是**乘**在
//! 贴图上的 ⇒ 乘上染料色就是正确的颜色，和背包里看到的一致。
//!
//! ⚠️ **盔甲一律走装备贴图**（`model_part` + sprite），不走物品模型：
//! 物品模型画出来的是"背包里那个图标"（扁片），叠在玩家模型上又怪又不像盔甲
//! （用户实测"染色盔甲以错误的方式渲染，还叠加了默认皮肤纹理"）。

/// 一件盔甲的**装备资产**（equipment asset）。
///
/// Horizon 把盔甲贴图做成了装备资产：原版是 `entity/equipment/humanoid/<材质>`，
/// 模组则是自己的命名空间（模组的 `assets/<mod>/equipment/<资产>.json` 里写着
/// `"texture": "<mod>:<资产>"`）。
///
/// **这是模组盔甲真正的身份。** 物品 id 推不出来——`mythicupgrades:ametrine_helmet`
/// 是"头盔"，但它的资产是 `mythicupgrades:ametrine`（一套盔甲共用一个资产）。
/// 它写在物品定义的 `minecraft:equippable` 组件的 `asset_id` 里，由服务端读出来。
#[derive(Clone, Debug, PartialEq)]
pub struct EquipmentAsset {
    /// 资产 id（`minecraft:diamond` 或 `mythicupgrades:ametrine`）。
    pub asset_id: String,
    /// 装备层（`humanoid` 或 `humanoid_leggings`）。
    pub layer: String,
}

/// 原版盔甲的资产 id（`minecraft:diamond` 这样的）。
///
/// 只认 `minecraft:` 命名空间下形如 `<材质>_<部位>` 的 id——模组物品常常拿原版物品
/// 当模板（`mythicupgrades:ametrine_helmet` 的模板是 `minecraft:diamond_helmet`），
/// 按 id 猜会把模组盔甲画成原版盔甲。
pub fn vanilla_asset(item_id: &str) -> Option<&str> {
    let path = item_id.strip_prefix("minecraft:")?;
    let material = path
        .strip_suffix("_helmet")
        .or_else(|| path.strip_suffix("_chestplate"))
        .or_else(|| path.strip_suffix("_leggings"))
        .or_else(|| path.strip_suffix("_boots"))?;
    // 原版就这几种材质；别的（模组加的）不猜，宁可不画。
    match material {
        "leather" | "chainmail" | "iron" | "gold" | "diamond" | "netherite" | "turtle" => {
            Some(material)
        }
        _ => None,
    }
}

/// 从盔甲的物品 id 推出它的装备资产（**只对原版盔甲**）。
///
/// `minecraft:diamond_chestplate` → `minecraft:diamond`；模组盔甲返回 `None`
/// ——它们得靠 `minecraft:equippable` 的 `asset_id`（见 [`EquipmentAsset`]）。
pub fn armor_asset(item_id: &str) -> Option<String> {
    vanilla_asset(item_id).map(|material| format!("minecraft:{material}"))
}

use mod_api::{Compound, Tag};

/// 一件物品：物品 id（`minecraft:diamond_chestplate`）、数量与可选的 NBT。
///
/// NBT 是 `ItemStack` 的网络格式（`id` / `count` / `components` 全在里面），
/// 客户端用它还原真正的物品——染色、附魔、模组物品的数据都在 `components` 里。
/// 拿不到时是 `None`（比如物品 id 不可解析），此时只画得出"是什么东西"。
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    /// 物品 id。
    pub id: String,
    /// 数量。
    pub count: u32,
    /// `ItemStack` 的 NBT 字节（网络格式）。
    pub nbt: Option<Vec<u8>>,
    /// 盔甲的装备资产（`minecraft:diamond` 或 `mythicupgrades:ametrine`）。
    ///
    /// 只有盔甲有：它决定用哪张装备贴图。模组盔甲的资产 id 藏在物品定义的
    /// `minecraft:equippable` 组件里，客户端自己读不到（那是别的模组的数据），
    /// 所以由服务端读出来一起发。
    pub asset: Option<String>,
}

impl Item {
    pub fn new(id: String, count: u32) -> Item {
        Item {
            id,
            count,
            nbt: None,
            asset: None,
        }
    }

    /// 带 NBT 的物品。
    pub fn with_nbt(id: String, count: u32, nbt: Option<Vec<u8>>) -> Item {
        Item {
            id,
            count,
            nbt,
            asset: None,
        }
    }

    /// 带 NBT 与装备资产的物品。
    pub fn with_asset(
        id: String,
        count: u32,
        nbt: Option<Vec<u8>>,
        asset: Option<String>,
    ) -> Item {
        Item {
            id,
            count,
            nbt,
            asset,
        }
    }
}

/// 一具尸体身上的东西。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Equipment {
    /// 头盔。
    pub head: Option<Item>,
    /// 胸甲。
    pub chest: Option<Item>,
    /// 护腿。
    pub legs: Option<Item>,
    /// 靴子。
    pub feet: Option<Item>,
    /// 主手拿着的东西。
    pub hand: Option<Item>,
    /// 副手拿着的东西。
    ///
    /// 主模组两只手都画（`RagdollModelRenderer.renderHeldItem`），所以这边也留副手。
    pub off_hand: Option<Item>,
}

impl Equipment {
    /// 空的（什么都没有）。
    pub fn empty() -> Equipment {
        Equipment::default()
    }

    /// 这具尸体身上有几件东西。
    pub fn count(&self) -> usize {
        [
            &self.head,
            &self.chest,
            &self.legs,
            &self.feet,
            &self.hand,
            &self.off_hand,
        ]
        .iter()
        .filter(|item| item.is_some())
        .count()
    }

    /// 按顺序列出（头、胸、腿、脚、主手、副手），给命令打印用。
    pub fn items(&self) -> Vec<(&'static str, &Item)> {
        let mut out = Vec::new();
        for (name, item) in [
            ("头盔", &self.head),
            ("胸甲", &self.chest),
            ("护腿", &self.legs),
            ("靴子", &self.feet),
            ("主手", &self.hand),
            ("副手", &self.off_hand),
        ] {
            if let Some(item) = item {
                out.push((name, item));
            }
        }
        out
    }
}

/// 盔甲的部位。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArmorSlot {
    /// 头盔。
    Head,
    /// 胸甲。
    Chest,
    /// 护腿。
    Legs,
    /// 靴子。
    Feet,
}

impl ArmorSlot {
    /// 这个部位用哪层盔甲贴图。
    ///
    /// 护腿是单独的一层（`humanoid_leggings`），其余三个共用 `humanoid`。
    pub fn leggings(self) -> bool {
        matches!(self, ArmorSlot::Legs)
    }
}

/// 鞘翅的装备资产。
///
/// 鞘翅是**唯一**"层由物品自己决定"的装备：它穿在胸槽，但贴图在 `wings` 层
/// （原版就是 `textures/entity/equipment/wings/elytra.png`），不在 `humanoid` 层。
pub const ELYTRA_ASSET: &str = "minecraft:elytra";

/// 装备贴图在哪一层。
///
/// * 护腿单独一层（`humanoid_leggings`），其余三件共用 `humanoid`。
/// * 鞘翅例外：它是 `wings` 层（由物品本身决定，不由槽位决定）。
pub fn armor_layer(asset_id: &str, slot: ArmorSlot) -> &'static str {
    if asset_id == ELYTRA_ASSET {
        return "wings";
    }
    if slot.leggings() {
        "humanoid_leggings"
    } else {
        "humanoid"
    }
}

/// 盔甲贴图在实体图集里的 sprite 名**候选**（按顺序试，第一个画得出来的算对）。
///
/// ⚠️ 为什么要候选：SDK 的文档只说「sprite 名 = 贴图相对
/// `assets/<命名空间>/textures/` 的路径」（原版不带命名空间、模组带），
/// 但**装备贴图这一族是由装备资产驱动的**，命名规则未必一样：
///
/// * 原版可能是 `entity/equipment/humanoid/leather`（不带命名空间），
///   也可能是 `minecraft:entity/equipment/humanoid/leather`（带）；
/// * 模组一定是 `mythicupgrades:entity/equipment/humanoid/ametrine`。
///
/// `model_part` 对**不认识的 sprite 返回 false**（SDK 文档："False for an
/// unknown sprite"）⇒ 可以逐个试，**画不出来就换下一个**。
///
/// 这比"猜一个"稳：猜错的后果是盔甲**画成别的东西**（旧实现会退回皮肤贴图，
/// 用户实测看到"盔甲上叠着默认皮肤纹理"），而试错的最坏后果只是"画不出来"。
pub fn armor_sprites(asset_id: &str, slot: ArmorSlot) -> Vec<String> {
    let Some((namespace, name)) = asset_id.split_once(':') else {
        return Vec::new();
    };
    if namespace.is_empty() || name.is_empty() {
        return Vec::new();
    }
    let layer = armor_layer(asset_id, slot);
    let mut out = Vec::new();
    if namespace == "minecraft" {
        // 原版：先试不带命名空间的（文档里的写法），再试带命名空间的。
        out.push(format!("entity/equipment/{layer}/{name}"));
        out.push(format!("minecraft:entity/equipment/{layer}/{name}"));
        // 再退一步：有些实现把层并进文件名（`humanoid_leather`）。
        out.push(format!("entity/equipment/{layer}_{name}"));
        out.push(format!("minecraft:entity/equipment/{layer}_{name}"));
    } else {
        // 模组：带命名空间是文档里的写法（实测可行），不带也试一下。
        out.push(format!("{namespace}:entity/equipment/{layer}/{name}"));
        out.push(format!("entity/equipment/{layer}/{name}"));
        out.push(format!("{namespace}:entity/equipment/{layer}_{name}"));
    }
    out
}

/// 盔甲贴图在实体图集里的 sprite 名（第一个候选）。
///
/// ⚠️ **只是候选**：真正画的时候要**逐个试**（见 [`armor_sprites`]），
/// 画得出来的那个才算对。
pub fn armor_sprite(asset_id: &str, slot: ArmorSlot) -> Option<String> {
    armor_sprites(asset_id, slot).into_iter().next()
}

/// 这件物品是不是原版盔甲。
///
/// 模组盔甲**不算**：它的装备资产要从 `minecraft:equippable` 读，不是从 id 推。
pub fn is_armor(item_id: &str) -> bool {
    vanilla_asset(item_id).is_some()
}

/// 在 NBT 的 compound 里按名字找一个值。
///
/// `Compound` 是 `BTreeMap<JavaString, Tag>`，键是 UTF-16 的 `JavaString`——
/// 而 `mod_api` 没有重导出 `JavaString`，所以拿不到它的类型名，没法直接
/// `get("minecraft:dyed_color")`。改用**遍历**：键能拿到，转成字符串比对。
fn compound_get<'a>(compound: &'a Compound, key: &str) -> Option<&'a Tag> {
    compound.iter().find_map(|(name, value)| {
        (name.to_string_lossy() == key).then_some(value)
    })
}

/// 染色皮革盔甲的颜色（`0xRRGGBB`）。
///
/// 从物品的 NBT 里取：`components` 下的染色组件。
///
/// Horizon 26.3 用的是数据组件，键是 `minecraft:dyed_color`，值是一个整数
/// （`0xRRGGBB`，没有 alpha）。老式的 NBT 键 `color`（`CustomModelData` 时代
/// 之前的 `DyeableLeatherItem`）也认，读到就一起算上。
///
/// 取不到就是 `None` ⇒ 按不染色画。
pub fn dyed_color(nbt: &[u8]) -> Option<u32> {
    let (root, _) = Tag::from_network_bytes(nbt, None).ok()?;
    let Tag::Compound(compound) = root else {
        return None;
    };
    let components = match compound_get(&compound, "components") {
        Some(Tag::Compound(patch)) => patch,
        _ => return None,
    };
    // 数据组件：`minecraft:dyed_color`（整数，0xRRGGBB）。
    // 值是 Int 还是 Long 取决于引擎的 NBT 写入，两种都认。
    if let Some(color) = int_value(compound_get(components, "minecraft:dyed_color")) {
        return Some(color as u32 & 0x00FF_FFFF);
    }
    // 老式 NBT 键。
    if let Some(color) = int_value(compound_get(components, "color")) {
        return Some(color as u32 & 0x00FF_FFFF);
    }
    None
}

/// 从一个 NBT 值里取整数（Int 或 Long 都算）。
fn int_value(tag: Option<&Tag>) -> Option<i64> {
    match tag? {
        Tag::Int(value) => Some(i64::from(*value)),
        Tag::Long(value) => Some(*value),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_asset_comes_from_the_item_id() {
        // 原版：物品 id 就是 `<材质>_<部位>`。
        assert_eq!(
            armor_asset("minecraft:diamond_chestplate").as_deref(),
            Some("minecraft:diamond")
        );
        assert_eq!(
            armor_asset("minecraft:leather_helmet").as_deref(),
            Some("minecraft:leather")
        );
        assert_eq!(
            armor_asset("minecraft:netherite_boots").as_deref(),
            Some("minecraft:netherite")
        );
        // 不是盔甲。
        assert_eq!(armor_asset("minecraft:diamond_sword"), None);
        assert_eq!(armor_asset("minecraft:stone"), None);
        // 认不出的材质不猜。
        assert_eq!(armor_asset("minecraft:ruby_chestplate"), None);
        // 模组物品：**不从 id 推**（它的资产在 `minecraft:equippable` 里）。
        assert_eq!(armor_asset("mythicupgrades:ametrine_helmet"), None);
    }

    #[test]
    fn the_sprite_is_the_equipment_asset_path() {
        assert_eq!(
            armor_sprite("minecraft:diamond", ArmorSlot::Chest).as_deref(),
            Some("entity/equipment/humanoid/diamond")
        );
        assert_eq!(
            armor_sprite("minecraft:diamond", ArmorSlot::Legs).as_deref(),
            Some("entity/equipment/humanoid_leggings/diamond")
        );
        assert_eq!(
            armor_sprite("minecraft:leather", ArmorSlot::Head).as_deref(),
            Some("entity/equipment/humanoid/leather")
        );
        // 模组盔甲：sprite 名带命名空间，路径按装备资产的文件布局拼
        // （`assets/<mod>/textures/entity/equipment/<层>/<资产>.png`）。
        assert_eq!(
            armor_sprite("mythicupgrades:ametrine", ArmorSlot::Head).as_deref(),
            Some("mythicupgrades:entity/equipment/humanoid/ametrine")
        );
        assert_eq!(
            armor_sprite("mythicupgrades:ametrine", ArmorSlot::Legs).as_deref(),
            Some("mythicupgrades:entity/equipment/humanoid_leggings/ametrine")
        );
        // 没有命名空间的资产不画。
        assert_eq!(armor_sprite("nonsense", ArmorSlot::Head), None);
    }

    /// 鞘翅在 `wings` 层，不在 `humanoid` 层。
    ///
    /// 鞘翅穿在胸槽，但贴图是 `entity/equipment/wings/elytra`（原版如此）——
    /// 按槽位推层会推错。
    #[test]
    fn the_elytra_lives_in_the_wings_layer() {        assert_eq!(armor_layer(ELYTRA_ASSET, ArmorSlot::Chest), "wings");
        assert_eq!(
            armor_sprite(ELYTRA_ASSET, ArmorSlot::Chest).as_deref(),
            Some("entity/equipment/wings/elytra")
        );
        // 其他盔甲还是按槽位分层。
        assert_eq!(armor_layer("minecraft:diamond", ArmorSlot::Chest), "humanoid");
        assert_eq!(
            armor_layer("minecraft:diamond", ArmorSlot::Legs),
            "humanoid_leggings"
        );
    }

    /// 候选贴图名：原版与模组都要能把正确的那个排在前面。
    ///
    /// 原版先试不带命名空间的（SDK 文档里的写法），再试带命名空间的；
    /// 模组先试带命名空间的（实测可行）。
    #[test]
    fn the_sprite_candidates_cover_both_namespaces() {
        let vanilla = armor_sprites("minecraft:leather", ArmorSlot::Chest);
        assert_eq!(vanilla[0], "entity/equipment/humanoid/leather");
        assert!(
            vanilla
                .iter()
                .any(|sprite| sprite == "minecraft:entity/equipment/humanoid/leather"),
            "候选里必须有不带命名空间与带命名空间两种写法：{vanilla:?}"
        );
        let modded = armor_sprites("mythicupgrades:ametrine", ArmorSlot::Head);
        assert_eq!(modded[0], "mythicupgrades:entity/equipment/humanoid/ametrine");
        // 没有命名空间的资产：没有候选 ⇒ 不画。
        assert!(armor_sprites("nonsense", ArmorSlot::Head).is_empty());
    }

    /// 造一份 `ItemStack` 的 NBT（网络格式），带或不带染色组件。
    fn nbt_with_dyed_color(color: Option<i32>) -> Vec<u8> {
        let mut components = Compound::new();
        if let Some(color) = color {
            components.insert("minecraft:dyed_color".into(), Tag::Int(color));
        }
        let mut root = Compound::new();
        root.insert("id".into(), Tag::String("minecraft:leather_helmet".into()));
        root.insert("count".into(), Tag::Int(1));
        root.insert("components".into(), Tag::Compound(components));
        Tag::Compound(root).to_network_bytes().expect("nbt bytes")
    }
    /// 染色的颜色能从 NBT 里读出来。
    #[test]
    fn the_dyed_color_comes_from_the_nbt() {
        let nbt = nbt_with_dyed_color(Some(0x00C0_0C_0C));
        assert_eq!(dyed_color(&nbt), Some(0x00C0_0C0C));
    }

    /// 没有染色组件 ⇒ 按不染色画。
    #[test]
    fn an_undyed_item_has_no_color() {
        let nbt = nbt_with_dyed_color(None);
        assert_eq!(dyed_color(&nbt), None);
    }

    /// 坏字节不会 panic，只是读不出颜色。
    #[test]
    fn broken_bytes_have_no_color() {
        assert_eq!(dyed_color(&[0xff, 0xff, 0xff]), None);
        assert_eq!(dyed_color(&[]), None);
    }

    /// 物品的 NBT 是可选的：没有 NBT 也能画（只画得出"是什么东西"）。
    #[test]
    fn an_item_without_nbt_is_still_an_item() {
        let item = Item::new("minecraft:diamond_chestplate".to_owned(), 1);
        assert_eq!(item.nbt, None);
        assert!(is_armor(&item.id));
        let with_nbt = Item::with_nbt(
            "minecraft:leather_helmet".to_owned(),
            1,
            Some(nbt_with_dyed_color(Some(0x0000_FF00))),
        );
        assert_eq!(
            dyed_color(with_nbt.nbt.as_deref().unwrap()),
            Some(0x0000_FF00)
        );
    }

    /// **模组的物品不会被当成原版盔甲。**
    ///
    /// 这些 id 是真实存在的模组物品（从 Horizon 注册表里下载模组后从包里读出来的）：
    ///
    /// * `artifacts:bunny_hoppers`（模板 `minecraft:stick`）
    /// * `vastadventures:gem_ballast`（模板 `minecraft:diamond`）
    /// * `vastadventures:faded_cloth`（模板 `minecraft:amethyst_shard`）
    ///
    /// ⚠️ 关键在于**模板**：模组物品拿原版物品当模板，所以它**长得像**那个原版物品。
    /// 旧实现按**物品 id** 反推材质，于是
    /// `minecraft:xxx_chestplate` 这样的模组物品会被认成原版的 `xxx` 盔甲
    /// ——用户看到的"模组盔甲被换成同等的原版盔甲"就是这个机制。
    ///
    /// 现在按命名空间判断：只有 `minecraft:` 下的才是原版盔甲；
    /// 模组盔甲靠 `minecraft:equippable` 的 `asset_id` 认（见
    /// [`crate::horizon::server::equipment_asset_of`]）。
    #[test]
    fn a_mods_own_item_is_never_taken_for_vanilla_armour() {
        for id in [
            "artifacts:bunny_hoppers",
            "artifacts:feral_claws",
            "vastadventures:gem_ballast",
            "vastadventures:faded_cloth",
        ] {
            assert_eq!(armor_asset(id), None, "{id} 不是原版盔甲");
            assert!(!is_armor(id), "{id} 不是原版盔甲");
        }
        // 原版盔甲仍然认得。
        assert_eq!(
            armor_asset("minecraft:diamond_chestplate").as_deref(),
            Some("minecraft:diamond")
        );
        // 别的命名空间里长得像原版盔甲的 id，也不认。
        assert_eq!(armor_asset("othermod:diamond_chestplate"), None);
    }

    /// **模组的盔甲有自己的装备资产。**
    ///
    /// 真实的例子（从 Horizon 注册表里下载 `mythicupgrades` 后从包里读出来的）：
    /// 物品 `mythicupgrades:ametrine_helmet` 的定义里写着
    ///
    /// ```json
    /// "minecraft:equippable": { "asset_id": "mythicupgrades:ametrine", "slot": "head" }
    /// ```
    ///
    /// 而它的装备模型 `assets/mythicupgrades/equipment/ametrine.json` 里写着
    /// `"texture": "mythicupgrades:ametrine"` ⇒ 贴图文件在
    /// `assets/mythicupgrades/textures/entity/equipment/humanoid/ametrine.png`
    /// ⇒ sprite 名是 `mythicupgrades:entity/equipment/humanoid/ametrine`。
    ///
    /// ⇒ 模组盔甲**能画对形状**，用的是它自己的装备贴图（资源包改那张贴图就生效）。
    #[test]
    fn a_mods_armour_uses_its_own_equipment_asset() {
        let asset = "mythicupgrades:ametrine";
        // 资产 id 是模组自己的命名空间 ⇒ sprite 带命名空间 + 装备贴图的路径。
        assert_eq!(
            armor_sprite(asset, ArmorSlot::Head).as_deref(),
            Some("mythicupgrades:entity/equipment/humanoid/ametrine")
        );
        // 一套盔甲的四个部件共用一个资产（所以不能从物品 id 推）。
        assert_ne!(
            armor_asset("mythicupgrades:ametrine_helmet"),
            Some(asset.to_owned())
        );
        // 但只要资产 id 到了，四个部位都能画。
        for slot in [
            ArmorSlot::Head,
            ArmorSlot::Chest,
            ArmorSlot::Legs,
            ArmorSlot::Feet,
        ] {
            assert!(armor_sprite(asset, slot).is_some());
        }
    }

    /// 鞘翅不是 `<材质>_<部位>`，所以旧实现认不出它、不画它。
    ///
    /// 它是**原版物品**，应该走物品模型那一路（会显示出来）。
    #[test]
    fn an_elytra_is_not_vanilla_armour_but_is_a_real_item() {
        assert_eq!(armor_asset("minecraft:elytra"), None);
        assert!(!is_armor("minecraft:elytra"));
    }
}
