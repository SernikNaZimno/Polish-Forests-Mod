//! The mod's registry: every block with its state properties and default state, and every item.
//!
//! Source: `src/test/resources/registry_snapshot.txt`, the frozen snapshot that `RegistrySnapshotTest` compares the Java
//! registry with (PW-11). It lists exactly what goes into saved worlds, so the Horizon declarations keep the same ids,
//! properties and values. The ground plant kinds come from `GroundPlant.java` (the enum constants and their `Kind`).
use std::collections::BTreeMap;

/// The mod's namespace (Fabric mod id, Horizon mod id).
pub const NAMESPACE: &str = "polishforests";

/// A state property of a block: its name and values in the snapshot's order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Property {
    pub name: String,
    pub values: Vec<String>,
}

impl Property {
    /// `true` and `false` and nothing else.
    pub fn is_boolean(&self) -> bool {
        self.values.len() == 2
            && self.values.iter().any(|v| v == "true")
            && self.values.iter().any(|v| v == "false")
    }
}

/// A block: its path (without the namespace), properties and default state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlockEntry {
    pub id: String,
    pub properties: Vec<Property>,
    pub default: BTreeMap<String, String>,
}

impl BlockEntry {
    pub fn property(&self, name: &str) -> Option<&Property> {
        self.properties.iter().find(|p| p.name == name)
    }
}

/// An item: its path and, for a block item, the block's path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ItemEntry {
    pub id: String,
    pub block: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Registry {
    pub blocks: Vec<BlockEntry>,
    pub items: Vec<ItemEntry>,
    /// The other registries of the snapshot (`entity`, `biome`, `dimension_type`, `world_preset`, `attachment`,
    /// `gamerule`): kind and id, for the report (none of them goes into a content mod).
    pub others: Vec<(String, String)>,
}

impl Registry {
    pub fn block(&self, id: &str) -> Option<&BlockEntry> {
        self.blocks.iter().find(|b| b.id == id)
    }

    /// Whether the block has a block item (same id).
    pub fn has_item(&self, block: &str) -> bool {
        self.items.iter().any(|i| i.block.as_deref() == Some(block))
    }

    /// Parses the snapshot text.
    pub fn parse(text: &str) -> Result<Registry, String> {
        let mut reg = Registry::default();
        let mut states: Vec<usize> = Vec::new();
        for (n, raw) in text.lines().enumerate() {
            let line_no = n + 1;
            let err = |m: &str| format!("registry snapshot line {line_no}: {m}: {raw:?}");
            if raw.trim().is_empty() || raw.starts_with('#') {
                continue;
            }
            if let Some(rest) = raw.strip_prefix("block ") {
                let mut parts = rest.split(' ');
                let id = strip_ns(parts.next().unwrap_or("")).ok_or_else(|| err("block id"))?;
                let mut count = None;
                let mut default = BTreeMap::new();
                for part in parts {
                    if let Some(s) = part.strip_prefix("states=") {
                        count = Some(s.parse::<usize>().map_err(|_| err("states"))?);
                    } else if let Some(d) = part.strip_prefix("default=") {
                        for kv in d.split(',').filter(|s| !s.is_empty()) {
                            let (k, v) = kv.split_once('=').ok_or_else(|| err("default"))?;
                            default.insert(k.to_string(), v.to_string());
                        }
                    } else {
                        return Err(err("unknown field"));
                    }
                }
                states.push(count.ok_or_else(|| err("missing states="))?);
                reg.blocks.push(BlockEntry { id: id.to_string(), properties: Vec::new(), default });
            } else if let Some(rest) = raw.strip_prefix("  property ") {
                let (name, values) = rest.split_once(':').ok_or_else(|| err("property"))?;
                let block = reg.blocks.last_mut().ok_or_else(|| err("property before a block"))?;
                let values: Vec<String> = values.split_whitespace().map(str::to_string).collect();
                if values.is_empty() {
                    return Err(err("property without values"));
                }
                block.properties.push(Property { name: name.trim().to_string(), values });
            } else if let Some(rest) = raw.strip_prefix("item ") {
                let mut parts = rest.split(' ');
                let id = strip_ns(parts.next().unwrap_or("")).ok_or_else(|| err("item id"))?;
                let block = match parts.next() {
                    Some(b) => Some(
                        b.strip_prefix("block=")
                            .and_then(strip_ns)
                            .ok_or_else(|| err("item block="))?
                            .to_string(),
                    ),
                    None => None,
                };
                reg.items.push(ItemEntry { id: id.to_string(), block });
            } else if let Some((kind, rest)) = raw.split_once(' ')
                && OTHER_KINDS.contains(&kind)
            {
                let id = rest.split(' ').next().unwrap_or("");
                reg.others.push((kind.to_string(), id.to_string()));
            } else {
                return Err(err("unknown line"));
            }
        }
        // The state counts and defaults agree with the properties.
        for (block, count) in reg.blocks.iter().zip(states) {
            let product: usize = block.properties.iter().map(|p| p.values.len()).product();
            if product != count {
                return Err(format!("{}: states={count} but the properties give {product}", block.id));
            }
            if block.default.len() != block.properties.len()
                || block
                    .properties
                    .iter()
                    .any(|p| !block.default.get(&p.name).is_some_and(|v| p.values.contains(v)))
            {
                return Err(format!("{}: the default state does not match the properties", block.id));
            }
        }
        Ok(reg)
    }
}

/// Snapshot lines of registries a content mod does not declare.
const OTHER_KINDS: &[&str] = &["entity", "biome", "dimension_type", "world_preset", "attachment", "gamerule"];

fn strip_ns(id: &str) -> Option<&str> {
    id.strip_prefix(NAMESPACE)?.strip_prefix(':').filter(|p| !p.is_empty())
}

/// The kind of a ground plant (`GroundPlant.Kind`): which Java class the block is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum GroundKind {
    /// `BerryShrubBlock` (VegetationBlock, bonemealable, `berries`, `mossy`).
    BerryShrub,
    /// `SeasonalPlantBlock` (FlowerBedBlock: `facing`, `flower_amount`).
    Seasonal,
    /// `GroundCoverBlock` (LeafLitterBlock: `facing`, `segment_amount`, `mossy`).
    Cover,
    /// Vanilla `DoublePlantBlock` (a tall fern: `half`).
    Tall,
    /// `SeasonalHerbBlock` (VegetationBlock, one block).
    Herb,
    /// `ClimberBlock` (a climber on one side: `facing`).
    Climber,
    /// `SeasonalTallHerbBlock` (DoublePlantBlock: `half`).
    TallHerb,
}

/// Reads `GroundPlant.java`: the lines `\tNAME(Kind.KIND)` (with a `,` or `;` after) give the plant ids and kinds.
pub fn parse_ground_plants(java: &str) -> Result<BTreeMap<String, GroundKind>, String> {
    let mut out = BTreeMap::new();
    for line in java.lines() {
        let Some(rest) = line.strip_prefix('\t') else { continue };
        let Some((name, rest)) = rest.split_once("(Kind.") else { continue };
        if name.is_empty() || !name.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_') {
            continue;
        }
        let Some((kind, _)) = rest.split_once(')') else { continue };
        let kind = match kind {
            "BERRY_SHRUB" => GroundKind::BerryShrub,
            "SEASONAL" => GroundKind::Seasonal,
            "COVER" => GroundKind::Cover,
            "TALL" => GroundKind::Tall,
            "HERB" => GroundKind::Herb,
            "CLIMBER" => GroundKind::Climber,
            "TALL_HERB" => GroundKind::TallHerb,
            other => return Err(format!("GroundPlant.java: unknown kind {other} of {name}")),
        };
        out.insert(name.to_ascii_lowercase(), kind);
    }
    if out.is_empty() {
        return Err("GroundPlant.java: no plants found".into());
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SNAPSHOT: &str = concat!(
        "# header\n",
        "block polishforests:oak_leaves states=224 default=distance=7,marcescent=false,persistent=false,phase=0,waterlogged=false\n",
        "  property distance: 1 2 3 4 5 6 7\n",
        "  property marcescent: true false\n",
        "  property persistent: true false\n",
        "  property phase: 0 1 2 3\n",
        "  property waterlogged: true false\n",
        "block polishforests:ash_planks states=1 default=\n",
        "item polishforests:ash_planks block=polishforests:ash_planks\n",
        "item polishforests:bilberries\n",
        "entity polishforests:roe_deer saved=Buck,WinterCoat\n",
        "biome polishforests:fen\n",
    );

    #[test]
    fn parses_blocks_properties_and_items() {
        let reg = Registry::parse(SNAPSHOT).unwrap();
        assert_eq!(reg.blocks.len(), 2);
        let leaves = reg.block("oak_leaves").unwrap();
        assert_eq!(leaves.properties.len(), 5);
        assert!(leaves.property("marcescent").unwrap().is_boolean());
        assert!(!leaves.property("phase").unwrap().is_boolean());
        assert_eq!(leaves.default["phase"], "0");
        assert!(reg.has_item("ash_planks"));
        assert!(!reg.has_item("oak_leaves"));
        assert_eq!(reg.items[1], ItemEntry { id: "bilberries".into(), block: None });
        assert_eq!(reg.others, [("entity".to_string(), "polishforests:roe_deer".to_string()), ("biome".to_string(), "polishforests:fen".to_string())]);
        assert!(Registry::parse("weird polishforests:x
").is_err());
    }

    #[test]
    fn refuses_wrong_state_counts_and_defaults() {
        let bad = "block polishforests:x states=3 default=a=true\n  property a: true false\n";
        assert!(Registry::parse(bad).unwrap_err().contains("states=3"));
        let bad = "block polishforests:x states=2 default=a=maybe\n  property a: true false\n";
        assert!(Registry::parse(bad).unwrap_err().contains("default"));
        assert!(Registry::parse("block minecraft:x states=1 default=\n").is_err());
    }

    #[test]
    fn reads_ground_plant_kinds() {
        let java = "public enum GroundPlant {\n\t/** doc */\n\tBILBERRY(Kind.BERRY_SHRUB),\n\tHOP(Kind.CLIMBER),\n\
\tTALL_NETTLE(Kind.TALL_HERB);\n\tGroundPlant(Kind kind) {\n";
        let plants = parse_ground_plants(java).unwrap();
        assert_eq!(plants.len(), 3);
        assert_eq!(plants["bilberry"], GroundKind::BerryShrub);
        assert_eq!(plants["tall_nettle"], GroundKind::TallHerb);
    }
}
