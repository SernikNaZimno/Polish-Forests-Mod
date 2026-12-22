//! The Horizon declarations: `data/polishforests/horizon/block/*.json`, `item/*.json` and the creative tab
//! (docs/mods.md, "Content mods (API 0.2)"; field names as `horizon_mods::content::BlockFile` reads them).
use crate::mapping::{self, Kind};
use crate::registry::{BlockEntry, NAMESPACE, Property, Registry};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

/// A block declaration and what the report says about it.
#[derive(Clone, Debug)]
pub struct BlockDecl {
    pub id: String,
    pub kind: Kind,
    pub json: Value,
    /// Properties of the mod declared as `state_properties` (the template lacks them).
    pub declared: Vec<String>,
    /// Template properties the mod's block does not have (extra states in Horizon).
    pub extra: Vec<String>,
    pub item: bool,
}

/// An item that is not a block item: its template, or why it is left out.
#[derive(Clone, Debug)]
pub enum ItemDecl {
    Declared { id: String, template: String, json: Value },
    Skipped { id: String, reason: String },
}

/// Declares a block from its registry entry. Errors when a property the mod and the template share has other values,
/// which no declaration can express.
pub fn block(entry: &BlockEntry, kind: Kind, item: bool) -> Result<BlockDecl, String> {
    let t = mapping::template(kind);
    let mut declared = Vec::new();
    let mut state_properties = Map::new();
    for prop in &entry.properties {
        match t.properties.iter().find(|(name, _)| *name == prop.name) {
            Some((_, values)) => {
                let same = values.len() == prop.values.len() && prop.values.iter().all(|v| values.contains(&v.as_str()));
                if !same {
                    return Err(format!(
                        "{}: property {} has values {:?}, the template {} has {:?}",
                        entry.id, prop.name, prop.values, t.block, values
                    ));
                }
            }
            None => {
                declared.push(prop.name.clone());
                state_properties.insert(prop.name.clone(), state_property(prop));
            }
        }
    }
    let extra: Vec<String> = t
        .properties
        .iter()
        .filter(|(name, _)| entry.property(name).is_none())
        .map(|(name, _)| name.to_string())
        .collect();
    let mut obj = Map::new();
    obj.insert("template".into(), json!(t.block));
    let properties = mapping::property_overrides(kind, &entry.id);
    if !properties.is_empty() {
        obj.insert("properties".into(), Value::Object(properties));
    }
    if !state_properties.is_empty() {
        obj.insert("state_properties".into(), Value::Object(state_properties));
    }
    // The snapshot's default for every property, so the default state is the Java one whatever the template's is.
    if !entry.default.is_empty() {
        let default: Map<String, Value> = entry.default.iter().map(|(k, v)| (k.clone(), json!(v))).collect();
        obj.insert("default_state".into(), Value::Object(default));
    }
    if matches!(kind, Kind::Trunk | Kind::StrippedTrunk | Kind::TreeRoot | Kind::RootFlare) {
        let (outline, collision) = trunk_shapes(entry)?;
        obj.insert("shapes".into(), outline);
        obj.insert("collision_shapes".into(), collision);
    }
    // A standing or ceiling sign's item places the mod's wall form (docs/mods.md, signs).
    match kind {
        Kind::Sign => {
            let wall = entry.id.strip_suffix("_sign").map(|p| format!("{NAMESPACE}:{p}_wall_sign"));
            obj.insert("wall_block".into(), json!(wall));
        }
        Kind::HangingSign => {
            let wall = entry.id.strip_suffix("_hanging_sign").map(|p| format!("{NAMESPACE}:{p}_wall_hanging_sign"));
            obj.insert("wall_block".into(), json!(wall));
        }
        _ => {}
    }
    obj.insert("item".into(), json!(item));
    Ok(BlockDecl { id: entry.id.clone(), kind, json: Value::Object(obj), declared, extra, item })
}

fn state_property(prop: &Property) -> Value {
    if prop.is_boolean() {
        json!({ "type": "boolean" })
    } else {
        json!({ "type": "enum", "values": prop.values })
    }
}

/// The outline and collision of a trunk without its arms (`TrunkShapes.part(parent, radius, radius)`): a square of
/// `2 * radius` pixels around the centre, reaching the face of its parent. A horizontal trunk of the least radius has no
/// collision (`TrunkShapes.collides`). Keyed by `parent,radius`.
pub fn trunk_shapes(entry: &BlockEntry) -> Result<(Value, Value), String> {
    let parents = entry.property("parent").ok_or_else(|| format!("{}: a trunk without parent", entry.id))?;
    let radii = entry.property("radius").ok_or_else(|| format!("{}: a trunk without radius", entry.id))?;
    let mut outline = BTreeMap::new();
    let mut collision = BTreeMap::new();
    for parent in &parents.values {
        for radius in &radii.values {
            let r: f64 = radius.parse().map_err(|_| format!("{}: radius {radius}", entry.id))?;
            let mut lo = [8.0 - r; 3];
            let mut hi = [8.0 + r; 3];
            let (axis, positive) = match parent.as_str() {
                "down" => (1, false),
                "up" => (1, true),
                "north" => (2, false),
                "south" => (2, true),
                "west" => (0, false),
                "east" => (0, true),
                other => return Err(format!("{}: parent {other}", entry.id)),
            };
            if positive {
                lo[axis] = 8.0 - r;
                hi[axis] = 16.0;
            } else {
                lo[axis] = 0.0;
                hi[axis] = 8.0 + r;
            }
            let b = [lo[0] / 16.0, lo[1] / 16.0, lo[2] / 16.0, hi[0] / 16.0, hi[1] / 16.0, hi[2] / 16.0];
            let key = format!("{parent},{radius}");
            let collides = r > 1.0 || axis == 1;
            outline.insert(key.clone(), json!([b]));
            collision.insert(key, if collides { json!([b]) } else { json!([]) });
        }
    }
    let table = |values: BTreeMap<String, Value>| json!({ "properties": ["parent", "radius"], "values": values });
    Ok((table(outline), table(collision)))
}

/// The template of the mod's spawn eggs.
pub const SPAWN_EGG_TEMPLATE: &str = "minecraft:paper";

/// Declares the items that are not block items: the bilberries as a food, the boats as vanilla's boats (the entity
/// is the template's oak boat until the native mod), the spawn eggs as plain items the native mod gives their use
/// (the animals are the native mod's, 02-adapter.md section 26; without it an egg does nothing).
pub fn items(reg: &Registry) -> Vec<ItemDecl> {
    let mut out = Vec::new();
    for item in reg.items.iter().filter(|i| i.block.is_none()) {
        let id = item.id.clone();
        let decl = if id == "bilberries" {
            // FoodProperties nutrition 2, saturation modifier 0.1 (saturation 2 * 0.1 * 2), as vanilla sweet berries; an
            // apple is a plain food item (sweet berries would place a berry bush).
            let template = "minecraft:apple".to_string();
            let json = json!({ "template": template, "components": { "minecraft:food": { "nutrition": 2, "saturation": 0.4 } } });
            ItemDecl::Declared { id, template, json }
        } else if id.ends_with("_chest_boat") {
            let template = "minecraft:oak_chest_boat".to_string();
            ItemDecl::Declared { id, json: json!({ "template": template }), template }
        } else if id.ends_with("_boat") {
            let template = "minecraft:oak_boat".to_string();
            ItemDecl::Declared { id, json: json!({ "template": template }), template }
        } else if id.ends_with("_spawn_egg") {
            // A content mod has no living entity types, so no real spawn egg: paper is an item without a use of its
            // own (a vanilla spawn egg template would spawn its vanilla mob), with the egg's stack size of 64.
            let template = SPAWN_EGG_TEMPLATE.to_string();
            ItemDecl::Declared { id, json: json!({ "template": template }), template }
        } else {
            ItemDecl::Skipped { id, reason: "no template chosen for this item".into() }
        };
        out.push(decl);
    }
    out
}

/// The creative tab of the mod: every declared item, blocks first in the order of [`Kind`] then by id, then the other
/// items. Java inserts them into vanilla's tabs, which a content mod cannot do; one own tab instead.
pub fn creative_tab(blocks: &[BlockDecl], items: &[ItemDecl]) -> Value {
    let mut with_item: Vec<&BlockDecl> = blocks.iter().filter(|b| b.item).collect();
    with_item.sort_by(|a, b| (a.kind, &a.id).cmp(&(b.kind, &b.id)));
    let mut list: Vec<String> = with_item.iter().map(|b| format!("{NAMESPACE}:{}", b.id)).collect();
    for item in items {
        if let ItemDecl::Declared { id, .. } = item {
            list.push(format!("{NAMESPACE}:{id}"));
        }
    }
    let icon = if list.iter().any(|i| i == "polishforests:scots_pine_sapling") {
        "polishforests:scots_pine_sapling".to_string()
    } else {
        list.first().cloned().unwrap_or_default()
    };
    json!({ "title": "Polish Forests", "icon": icon, "items": list })
}

/// The loot table of a wall sign: its standing form's (Java `overrideLootTable`), with its own random sequence.
pub fn wall_loot(standing_table: &Value, wall_id: &str) -> Value {
    let mut table = standing_table.clone();
    if let Some(obj) = table.as_object_mut()
        && obj.contains_key("random_sequence")
    {
        obj.insert("random_sequence".into(), json!(format!("{NAMESPACE}:blocks/{wall_id}")));
    }
    table
}

/// The standing form of a wall sign: `ash_wall_sign` → `ash_sign`, `ash_wall_hanging_sign` → `ash_hanging_sign`.
pub fn standing_of(wall_id: &str) -> Option<String> {
    if let Some(p) = wall_id.strip_suffix("_wall_hanging_sign") {
        return Some(format!("{p}_hanging_sign"));
    }
    wall_id.strip_suffix("_wall_sign").map(|p| format!("{p}_sign"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::ItemEntry;

    fn entry(id: &str, props: &[(&str, &[&str])], default: &[(&str, &str)]) -> BlockEntry {
        BlockEntry {
            id: id.into(),
            properties: props
                .iter()
                .map(|(n, v)| Property { name: n.to_string(), values: v.iter().map(|s| s.to_string()).collect() })
                .collect(),
            default: default.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(),
        }
    }

    #[test]
    fn leaves_declare_phase_and_marcescent() {
        let e = entry(
            "beech_leaves",
            &[
                ("distance", &["1", "2", "3", "4", "5", "6", "7"]),
                ("marcescent", &["true", "false"]),
                ("persistent", &["true", "false"]),
                ("phase", &["0", "1", "2", "3"]),
                ("waterlogged", &["true", "false"]),
            ],
            &[("distance", "7"), ("marcescent", "false"), ("persistent", "false"), ("phase", "0"), ("waterlogged", "false")],
        );
        let d = block(&e, Kind::Leaves, true).unwrap();
        assert_eq!(d.json["template"], "minecraft:oak_leaves");
        assert_eq!(d.declared, ["marcescent", "phase"]);
        assert!(d.extra.is_empty());
        assert_eq!(d.json["state_properties"]["marcescent"], json!({"type": "boolean"}));
        assert_eq!(d.json["state_properties"]["phase"], json!({"type": "enum", "values": ["0", "1", "2", "3"]}));
        assert_eq!(d.json["default_state"]["phase"], "0");
        assert_eq!(d.json["item"], true);
        assert!(d.json.get("properties").is_none());
    }

    #[test]
    fn mismatched_shared_values_are_refused() {
        let e = entry("odd_sapling", &[("stage", &["0", "1", "2"])], &[("stage", "0")]);
        assert!(block(&e, Kind::Sapling, true).unwrap_err().contains("stage"));
    }

    #[test]
    fn climber_reports_the_templates_extra_waterlogged() {
        let e = entry("hop", &[("facing", &["north", "south", "west", "east"])], &[("facing", "north")]);
        let d = block(&e, Kind::Climber, true).unwrap();
        assert_eq!(d.extra, ["waterlogged"]);
        assert_eq!(d.json["properties"]["sounds"], "minecraft:vine");
    }

    #[test]
    fn signs_name_their_wall_forms() {
        let e = entry("ash_sign", &[("rotation", mapping_rotation()), ("waterlogged", &["true", "false"])], &[("rotation", "8"), ("waterlogged", "false")]);
        assert_eq!(block(&e, Kind::Sign, true).unwrap().json["wall_block"], "polishforests:ash_wall_sign");
        let e = entry(
            "ash_hanging_sign",
            &[("attached", &["true", "false"]), ("rotation", mapping_rotation()), ("waterlogged", &["true", "false"])],
            &[("attached", "false"), ("rotation", "8"), ("waterlogged", "false")],
        );
        assert_eq!(block(&e, Kind::HangingSign, true).unwrap().json["wall_block"], "polishforests:ash_wall_hanging_sign");
        let wall = entry("ash_wall_sign", &[("facing", &["north", "south", "west", "east"]), ("waterlogged", &["true", "false"])], &[("facing", "north"), ("waterlogged", "false")]);
        let d = block(&wall, Kind::WallSign, false).unwrap();
        assert_eq!(d.json["item"], false);
        assert!(d.json.get("wall_block").is_none());
        assert_eq!(standing_of("ash_wall_sign").as_deref(), Some("ash_sign"));
        assert_eq!(standing_of("ash_wall_hanging_sign").as_deref(), Some("ash_hanging_sign"));
        assert_eq!(standing_of("ash_sign"), None);
    }

    fn mapping_rotation() -> &'static [&'static str] {
        &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15"]
    }

    #[test]
    fn trunks_get_shapes_by_parent_and_radius() {
        let e = entry(
            "oak_trunk",
            &[
                ("parent", &["down", "up", "north", "south", "west", "east"]),
                ("radius", &["1", "2", "3", "4", "5", "6", "7"]),
                ("waterlogged", &["true", "false"]),
            ],
            &[("parent", "down"), ("radius", "4"), ("waterlogged", "false")],
        );
        let d = block(&e, Kind::Trunk, true).unwrap();
        assert_eq!(d.declared, ["parent", "radius"]);
        assert_eq!(d.json["default_state"]["radius"], "4");
        let values = &d.json["shapes"]["values"];
        assert_eq!(values.as_object().unwrap().len(), 42);
        // Radius 4 down to the parent below: x and z 4..12 px, y 0..12 px.
        assert_eq!(values["down,4"], json!([[0.25, 0.0, 0.25, 0.75, 0.75, 0.75]]));
        assert_eq!(values["east,2"], json!([[0.375, 0.375, 0.375, 1.0, 0.625, 0.625]]));
        let collision = &d.json["collision_shapes"]["values"];
        assert_eq!(collision["north,1"], json!([]));
        assert_eq!(collision["up,1"], json!([[0.4375, 0.4375, 0.4375, 0.5625, 1.0, 0.5625]]));
    }

    #[test]
    fn items_take_templates_or_are_skipped() {
        let reg = Registry {
            blocks: vec![],
            items: vec![
                ItemEntry { id: "bilberries".into(), block: None },
                ItemEntry { id: "ash_boat".into(), block: None },
                ItemEntry { id: "ash_chest_boat".into(), block: None },
                ItemEntry { id: "roe_deer_spawn_egg".into(), block: None },
                ItemEntry { id: "ash_planks".into(), block: Some("ash_planks".into()) },
            ],
            others: vec![],
        };
        let items = items(&reg);
        assert_eq!(items.len(), 4);
        let templates: Vec<String> = items
            .iter()
            .filter_map(|i| match i {
                ItemDecl::Declared { template, .. } => Some(template.clone()),
                ItemDecl::Skipped { .. } => None,
            })
            .collect();
        assert_eq!(templates, ["minecraft:apple", "minecraft:oak_boat", "minecraft:oak_chest_boat", "minecraft:paper"]);
        assert!(matches!(&items[3], ItemDecl::Declared { id, .. } if id == "roe_deer_spawn_egg"));
    }

    #[test]
    fn wall_loot_copies_the_standing_table() {
        let standing = json!({"type": "minecraft:block", "pools": [], "random_sequence": "polishforests:blocks/ash_sign"});
        let wall = wall_loot(&standing, "ash_wall_sign");
        assert_eq!(wall["random_sequence"], "polishforests:blocks/ash_wall_sign");
        assert_eq!(wall["pools"], standing["pools"]);
    }
}
