//! The tree palette of the configured feature `polishforests:tree_stand` (`worldgen/feature/tree_stand.json` of the
//! mod's generated data), resolved for planning as `TreeStandFeature` resolves it: a [`Palette`] whose rules name trees
//! by index into [`TreePalette::trees`], the placed feature ids in the order of first use (for each entry its tree, then
//! its alternative; the layers in the order managed canopy, subcanopy, regeneration, gap regeneration, the composition
//! canopies, the admixture).
//!
//! Floats are read as the game's codecs read them: `Float.parseFloat` of the JSON number's text (serde_json keeps the
//! text with `arbitrary_precision`), then widened to `f64` where the Java record holds a double.

use super::habitat_match::HabitatMatch;
use super::tree_stand_plan::{Admixture, Layers, Palette, Rule};
use crate::habitat::{Association, ForestSiteType, HabitatBiome, Soil, Species, Zone};
use crate::tree::stand_composition::StandComposition;
use serde_json::{Map, Value};

/// The resolved palette and its tree list.
#[derive(Clone, Debug)]
pub struct TreePalette {
    pub plan: Palette,
    /// Placed feature id of each tree index (`polishforests:tree/<species>[/<form>]`, `tree_substitute/…`, `shrub/…`).
    pub trees: Vec<String>,
    /// Species of each tree index (the species of its first use).
    pub species: Vec<Species>,
}

type Obj = Map<String, Value>;

impl TreePalette {
    /// Reads the configured feature JSON (`{"type": "polishforests:tree_stand", "rules": [...]}`).
    pub fn from_json(text: &str) -> Result<TreePalette, String> {
        let root: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
        let rules = root.get("rules").and_then(Value::as_array).ok_or("no rules")?;
        let mut p = TreePalette { plan: Palette::new(Vec::new()), trees: Vec::new(), species: Vec::new() };
        let mut out = Vec::new();
        for r in rules {
            let r = r.as_object().ok_or("rule is not an object")?;
            let matcher = matcher(r)?;
            let per_chunk = float(r.get("trees_per_chunk").ok_or("no trees_per_chunk")?)?;
            let mut rule = p.rule(matcher, per_chunk, array(r, "trees"))?;
            if let Some(s) = r.get("stand").and_then(Value::as_object) {
                let managed = array(s, "managed_canopy");
                let managed = if managed.is_empty() { None } else { Some(p.rule(matcher, per_chunk, managed)?) };
                let subcanopy = p.rule(matcher, per_chunk, array(s, "subcanopy"))?;
                let regeneration = p.rule(matcher, per_chunk, array(s, "regeneration"))?;
                let gap_regeneration = p.rule(matcher, per_chunk, array(s, "gap_regeneration"))?;
                let layers = Layers::new(
                    managed,
                    subcanopy,
                    regeneration,
                    gap_regeneration,
                    chances(array(s, "managed_chance"))?,
                    chances(array(s, "natural_chance"))?,
                    float(s.get("gap_chance").ok_or("no gap_chance")?)? as f64,
                    match s.get("subcanopy_chance") {
                        Some(v) => float(v)? as f64,
                        None => 1.0,
                    },
                );
                let mut compositions: Option<Vec<Option<Rule>>> = None;
                for c in array(s, "compositions") {
                    let c = c.as_object().ok_or("composition is not an object")?;
                    let id = c.get("type").and_then(Value::as_str).ok_or("no composition type")?;
                    let kind = StandComposition::by_id(id)
                        .filter(|&k| k != StandComposition::BASIC)
                        .ok_or_else(|| format!("Unknown composition type: {id}"))?;
                    let canopy = p.rule(matcher, per_chunk, array(c, "canopy"))?;
                    compositions.get_or_insert_with(|| vec![None; StandComposition::ALL.len()])[kind.ordinal()] = Some(canopy);
                }
                let admixture = match s.get("admixture").and_then(Value::as_object) {
                    Some(a) => {
                        let trees = p.rule(matcher, per_chunk, array(a, "trees"))?;
                        let managed = float(a.get("managed_share").ok_or("no managed_share")?)? as f64;
                        let natural = match a.get("natural_share") {
                            Some(v) => float(v)? as f64,
                            None => 0.0,
                        };
                        let larch = match a.get("range").and_then(Value::as_str) {
                            None | Some("none") => false,
                            Some("larch") => true,
                            Some(other) => return Err(format!("Unknown admixture range: {other}")),
                        };
                        Some(Admixture::new(trees, managed, natural, larch))
                    }
                    None => None,
                };
                rule = rule.with_layers(layers.with(compositions, admixture));
            }
            out.push(rule);
        }
        p.plan = Palette::new(out);
        Ok(p)
    }

    /// Reads the palette from a file.
    pub fn load(path: &std::path::Path) -> Result<TreePalette, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::from_json(&text)
    }

    fn rule(&mut self, matcher: HabitatMatch, per_chunk: f32, entries: &[Value]) -> Result<Rule, String> {
        let n = entries.len();
        let (mut index, mut weights, mut flags) = (vec![0; n], vec![0; n], vec![0; n]);
        let (mut alternatives, mut alternative_flags, mut depth) = (vec![-1; n], vec![0; n], vec![0; n]);
        for (i, e) in entries.iter().enumerate() {
            let e = e.as_object().ok_or("entry is not an object")?;
            let s = species(e)?;
            index[i] = self.index(text(e, "tree")?, s);
            weights[i] = int(e, "weight")?.ok_or("no weight")?;
            let ramp = e.get("range_ramp").map_or(Ok(true), |v| v.as_bool().ok_or("bad range_ramp"))?;
            flags[i] = if ramp { s.flag() } else { 0 };
            if let Some(a) = e.get("alternative").and_then(Value::as_object) {
                let alt = species(a)?;
                alternatives[i] = self.index(text(a, "tree")?, alt);
                alternative_flags[i] = alt.flag();
            }
            depth[i] = int(e, "max_water_depth")?.unwrap_or(0);
        }
        Ok(Rule::new(matcher, per_chunk, index, weights, flags, alternatives, alternative_flags, depth))
    }

    fn index(&mut self, id: &str, s: Species) -> i32 {
        match self.trees.iter().position(|t| t == id) {
            Some(t) => t as i32,
            None => {
                self.trees.push(id.to_owned());
                self.species.push(s);
                self.trees.len() as i32 - 1
            }
        }
    }
}

const EMPTY: &[Value] = &[];

fn array<'a>(o: &'a Obj, key: &str) -> &'a [Value] {
    o.get(key).and_then(Value::as_array).map_or(EMPTY, Vec::as_slice)
}

fn text<'a>(o: &'a Obj, key: &str) -> Result<&'a str, String> {
    o.get(key).and_then(Value::as_str).ok_or_else(|| format!("no {key}"))
}

fn int(o: &Obj, key: &str) -> Result<Option<i32>, String> {
    match o.get(key) {
        None => Ok(None),
        Some(v) => v.as_i64().map(|i| Some(i as i32)).ok_or_else(|| format!("bad {key}")),
    }
}

/// `Float.parseFloat` of the number's text.
fn float(v: &Value) -> Result<f32, String> {
    match v {
        Value::Number(n) => n.to_string().parse::<f32>().map_err(|e| format!("{n}: {e}")),
        _ => Err(format!("not a number: {v}")),
    }
}

/// Three chances by age class, floats widened to doubles (`TreeStandFeature.chances`).
fn chances(a: &[Value]) -> Result<[f64; 3], String> {
    if a.len() != 3 {
        return Err("three chances".into());
    }
    Ok([float(&a[0])? as f64, float(&a[1])? as f64, float(&a[2])? as f64])
}

fn species(o: &Obj) -> Result<Species, String> {
    let id = text(o, "species")?;
    Species::ALL.iter().copied().find(|s| s.id() == id).ok_or_else(|| format!("Unknown species: {id}"))
}

/// The habitat condition of a rule (`HabitatCondition`: lower-case enum names, the biomes by id).
fn matcher(r: &Obj) -> Result<HabitatMatch, String> {
    let biomes = array(r, "biomes")
        .iter()
        .map(|v| v.as_str().and_then(HabitatBiome::by_id).ok_or_else(|| format!("Unknown habitat biome: {v}")))
        .collect::<Result<Vec<_>, _>>()?;
    let zones = names(array(r, "zones"), Zone::ALL, Zone::name)?;
    let site_types = names(array(r, "site_types"), ForestSiteType::ALL, ForestSiteType::name)?;
    let associations = names(array(r, "associations"), Association::ALL, Association::name)?;
    let soils = names(array(r, "soils"), Soil::ALL, Soil::name)?;
    Ok(HabitatMatch::of(&biomes, &zones, &site_types, &associations, &soils))
}

fn names<E: Copy>(a: &[Value], all: &[E], name: fn(E) -> &'static str) -> Result<Vec<E>, String> {
    a.iter()
        .map(|v| {
            let id = v.as_str().unwrap_or_default();
            all.iter().copied().find(|&e| name(e).to_lowercase() == id).ok_or_else(|| format!("Unknown value: {v}"))
        })
        .collect()
}
