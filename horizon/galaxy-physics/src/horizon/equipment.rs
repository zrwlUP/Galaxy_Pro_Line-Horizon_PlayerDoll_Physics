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
//!
//! 资产名就是盔甲的材质（`diamond`、`leather`、`iron`、`gold`、`chainmail`、
//! `netherite`、`turtle_scute`）。这里按物品 id 推出来——原版盔甲的物品 id 就是
//! `<材质>_<部位>`，只有海龟壳是 `turtle_helmet` 而资产叫 `turtle_scute`。
//!
//! ## 为什么要带 NBT
//!
//! 只带物品 id 会丢掉**染色**这类组件：染色的皮革盔甲和没染的是同一个 id，
//! 光看 id 分不出来。所以装备里还带一份 `ItemStack` 的 NBT（`id` / `count` /
//! `components`），客户端据此还原出**真正的物品**。
//!
//! 有了真物品就能分两路画：
//!
//! * **原版盔甲** → 仍走装备资产贴图（`model_part` + `humanoid/<材质>`），
//!   形状与原版一致；染色靠 NBT 里的颜色做 tint。
//! * **模组盔甲 / 鞘翅** → 走 `draw.item`（游戏自己的物品模型解析），
//!   资源包与物品模型都认，模组自己的盔甲也能显示。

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
}

impl Item {
    pub fn new(id: String, count: u32) -> Item {
        Item {
            id,
            count,
            nbt: None,
        }
    }

    /// 带 NBT 的物品。
    pub fn with_nbt(id: String, count: u32, nbt: Option<Vec<u8>>) -> Item {
        Item { id, count, nbt }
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

/// 从盔甲的物品 id 推出它的装备资产名。
///
/// `minecraft:diamond_chestplate` → `diamond`；不是盔甲（或者认不出的）返回 `None`。
pub fn armor_asset(item_id: &str) -> Option<&str> {
    let path = item_id.strip_prefix("minecraft:").unwrap_or(item_id);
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

/// 盔甲贴图在实体图集里的 sprite 名。
///
/// `minecraft:diamond_chestplate` → `entity/equipment/humanoid/diamond`；
/// 护腿 → `entity/equipment/humanoid_leggings/diamond`。
pub fn armor_sprite(item_id: &str, slot: ArmorSlot) -> Option<String> {
    let asset = armor_asset(item_id)?;
    let layer = if slot.leggings() {
        "humanoid_leggings"
    } else {
        "humanoid"
    };
    Some(format!("entity/equipment/{layer}/{asset}"))
}

/// 这件物品是不是盔甲。
pub fn is_armor(item_id: &str) -> bool {
    armor_asset(item_id).is_some()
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
        assert_eq!(armor_asset("minecraft:diamond_chestplate"), Some("diamond"));
        assert_eq!(armor_asset("minecraft:leather_helmet"), Some("leather"));
        assert_eq!(armor_asset("minecraft:netherite_boots"), Some("netherite"));
        // 不是盔甲。
        assert_eq!(armor_asset("minecraft:diamond_sword"), None);
        assert_eq!(armor_asset("minecraft:stone"), None);
        // 认不出的材质不猜。
        assert_eq!(armor_asset("minecraft:ruby_chestplate"), None);
    }

    #[test]
    fn the_sprite_is_the_equipment_asset_path() {
        assert_eq!(
            armor_sprite("minecraft:diamond_chestplate", ArmorSlot::Chest).as_deref(),
            Some("entity/equipment/humanoid/diamond")
        );
        assert_eq!(
            armor_sprite("minecraft:diamond_leggings", ArmorSlot::Legs).as_deref(),
            Some("entity/equipment/humanoid_leggings/diamond")
        );
        assert_eq!(
            armor_sprite("minecraft:leather_helmet", ArmorSlot::Head).as_deref(),
            Some("entity/equipment/humanoid/leather")
        );
        assert_eq!(armor_sprite("minecraft:apple", ArmorSlot::Head), None);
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
}
