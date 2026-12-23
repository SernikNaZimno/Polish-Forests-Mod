//! `/polishforests fauna [radius]` (Java `command/FaunaCommand`; steps FA1, FA2, HG1): the animals within a horizontal
//! radius (default [`DEFAULT_RADIUS`], at most [`MAX_RADIUS`] blocks; 64 blocks up and down) by species, those of the
//! mod first with their states, their looks and their group sizes, then the vanilla animals (the creature, ambient,
//! axolotl and water creature categories) by count. Game masters only. The command's result is the number of animals.
//!
//! The game side lists the mobs around the source as [`EntitySnapshot`]s; [`census`] counts them and [`report`]
//! formats the lines as [`Msg`] trees with the mod's translation keys (`assets/polishforests/lang/en_us.json`).

use super::super::commands::{Msg, Reply, GOLD, GREEN, LEVEL_GAMEMASTERS};
use super::profile::MobCategory;
use super::{AnimalId, State, Vec3};

pub const DEFAULT_RADIUS: i32 = 64;
pub const MAX_RADIUS: i32 = 256;
/// Half the height (blocks) of the box the census looks in.
pub const VERTICAL: f64 = 64.0;
/// `ChatFormatting.DARK_GREEN` and `GRAY`.
pub const DARK_GREEN: u32 = 0x00AA00;
pub const GRAY: u32 = 0xAAAAAA;
/// The game rule named when the fauna does not spawn.
pub const RULE_ID: &str = "polishforests:forest_fauna";

/// The usages of the node with their operator level (Brigadier: `fauna` and `fauna <radius>` in 1..=256).
pub fn usage() -> Vec<(String, u8)> {
    vec![
        ("polishforests fauna".to_owned(), LEVEL_GAMEMASTERS),
        ("polishforests fauna <radius:integer>".to_owned(), LEVEL_GAMEMASTERS),
    ]
}

/// The radius of a command line (`polishforests fauna [radius]`, a leading slash allowed): [`DEFAULT_RADIUS`] without
/// one, else the integer in 1..=[`MAX_RADIUS`]; errors are Brigadier's (vanilla keys of
/// [`super::super::commands::VANILLA_KEYS`]).
pub fn parse_radius(line: &str) -> Result<i32, Msg> {
    let line = line.trim();
    let line = line.strip_prefix('/').unwrap_or(line);
    let t: Vec<&str> = line.split_whitespace().collect();
    if t.len() < 2 || t[0] != "polishforests" || t[1] != "fauna" {
        return Err(Msg::key("command.unknown.command"));
    }
    match t.len() {
        2 => Ok(DEFAULT_RADIUS),
        3 => {
            let token = t[2];
            if !token.chars().all(|c| c.is_ascii_digit() || c == '-' || c == '.') {
                return Err(Msg::key("parsing.int.expected"));
            }
            let v: i32 = token.parse().map_err(|_| Msg::tr("parsing.int.invalid", vec![Msg::lit(token)]))?;
            if v < 1 {
                return Err(Msg::tr("argument.integer.low", vec![Msg::lit("1"), Msg::lit(v.to_string())]));
            }
            if v > MAX_RADIUS {
                return Err(Msg::tr("argument.integer.big", vec![Msg::lit(MAX_RADIUS.to_string()), Msg::lit(v.to_string())]));
            }
            Ok(v)
        }
        _ => Err(Msg::key("command.unknown.argument")),
    }
}

/// The animal facts of a mob of the mod.
#[derive(Clone, Debug, PartialEq)]
pub struct ModAnimal {
    pub state: State,
    /// `herdId`: its group leader's id, or its own.
    pub herd_id: AnimalId,
    /// `looks()`: the look keys (`polishforests.fauna.look.<key>`).
    pub looks: Vec<String>,
}

/// A mob in the box around the source, in the level's entity order.
#[derive(Clone, Debug, PartialEq)]
pub struct EntitySnapshot {
    /// `entity.<namespace>.<path>`: the description key of its type (the type's identity in the census).
    pub type_key: String,
    pub category: MobCategory,
    pub pos: Vec3,
    pub alive: bool,
    /// `Some` for an animal of the mod (`PolishAnimal`).
    pub animal: Option<ModAnimal>,
}

/// What the mind of an animal adds to its body for the census ([`super::live::FaunaLive::mind_facts`]): whether its
/// flight runs, whether it walks a path, the mob id of the leader of its group (`None`: it leads itself), what
/// the mind of a jay knows (`None` for a jay without a mind: it then flies when it is off the ground), and what the
/// mind of a squirrel knows (`None` for a squirrel without a mind: the kind of its leg is then the one of its tag).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct MindFacts {
    pub fleeing: bool,
    pub walking: bool,
    pub herd: Option<u32>,
    pub jay: Option<JayFacts>,
    pub squirrel: Option<SquirrelFacts>,
}

/// The state of a squirrel's mind for the census (`RedSquirrel.state`): the kind of the leg of its tree mode
/// (`TreeMotion.kind`; `GROUND` on the ground).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SquirrelFacts {
    pub kind: super::squirrel::MotionKind,
}

/// The state of a jay's mind for the census (`EurasianJay.state`): a route flown (`JayFlight.active`), an acorn in
/// its bill, a perch under it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct JayFacts {
    pub flying: bool,
    pub carrying: bool,
    pub perched: bool,
}

/// The snapshot of a mob that carries one of the mod's animals (its custom name is the animal's tag,
/// [`super::body`]): the census counts it as `entity.polishforests.<species>` with its state (`PolishAnimal.state()`:
/// moving when its horizontal speed² is above 1e-4 or it walks a path, fleeing when its flight runs; a jay on a route
/// flies, one with an acorn caches, one on a perch is perched; a squirrel in its tree mode climbs, moves or flees on
/// a run or a leap, and clinging it is in the tree unless it eats, rests or watches; else the state of the tag's
/// action), its looks in the sub-season `sub` and its group (`herdId`: its leader's id, or its own). `None` for any
/// other name.
pub fn animal_snapshot(
    id: u32,
    name: &str,
    pos: Vec3,
    velocity: Vec3,
    on_ground: bool,
    baby: bool,
    mind: MindFacts,
    sub: super::SubSeason,
) -> Option<EntitySnapshot> {
    use super::profile::Species;
    let tag = super::body::Tag::parse(name)?;
    let fleeing = mind.fleeing;
    let moving = velocity.x * velocity.x + velocity.z * velocity.z > 1.0e-4 || mind.walking;
    let state = match tag.species {
        Species::EurasianJay => {
            let facts = mind.jay.unwrap_or(JayFacts { flying: !on_ground, ..Default::default() });
            let flight = if facts.flying { super::jay::FlightKind::FLY } else { super::jay::FlightKind::GROUND };
            super::jay::state(flight, fleeing, facts.carrying, facts.perched, moving, tag.look.action)
        }
        Species::RedSquirrel => {
            let kind = mind.squirrel.map_or(tag.look.motion, |s| s.kind);
            super::squirrel::state(kind, moving, fleeing, tag.look.action)
        }
        _ => State::of(moving, fleeing, tag.look.action),
    };
    Some(EntitySnapshot {
        type_key: format!("entity.polishforests.{}", tag.species.id()),
        category: MobCategory::CREATURE,
        pos,
        alive: true,
        animal: Some(ModAnimal {
            state,
            herd_id: AnimalId(0, i64::from(mind.herd.unwrap_or(id))),
            looks: super::body::looks(tag.species, tag.traits, baby, sub),
        }),
    })
}

/// The animals of one species (`FaunaCommand.Line`).
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub type_key: String,
    pub is_mod: bool,
    pub count: u32,
    /// By state, in the order of [`State::ALL`].
    pub states: Vec<(State, u32)>,
    /// By look key, sorted.
    pub looks: Vec<(String, u32)>,
    /// By group id, in order of appearance.
    pub groups: Vec<(AnimalId, u32)>,
}

impl Line {
    fn new(type_key: &str, is_mod: bool) -> Line {
        Line { type_key: type_key.to_owned(), is_mod, count: 0, states: Vec::new(), looks: Vec::new(), groups: Vec::new() }
    }

    /// The sizes of the groups in the radius, largest first.
    pub fn group_sizes(&self) -> Vec<u32> {
        let mut sizes: Vec<u32> = self.groups.iter().map(|g| g.1).collect();
        sizes.sort_by(|a, b| b.cmp(a));
        sizes
    }
}

/// The animals around a point by species (`FaunaCommand.Census`).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Census {
    pub lines: Vec<Line>,
    pub total: u32,
}

fn animal_category(c: MobCategory) -> bool {
    matches!(
        c,
        MobCategory::CREATURE
            | MobCategory::AMBIENT
            | MobCategory::AXOLOTLS
            | MobCategory::WATER_CREATURE
            | MobCategory::WATER_AMBIENT
            | MobCategory::UNDERGROUND_WATER_CREATURE
    )
}

fn bump<K: PartialEq + Clone>(v: &mut Vec<(K, u32)>, k: &K) {
    match v.iter_mut().find(|e| e.0 == *k) {
        Some(e) => e.1 += 1,
        None => v.push((k.clone(), 1)),
    }
}

/// `FaunaCommand.census`: the alive mobs within the horizontal radius (and [`VERTICAL`] blocks up and down) of `at`;
/// the mod's animals first, then the vanilla animals of the animal categories, each species in order of appearance.
pub fn census(mobs: &[EntitySnapshot], at: Vec3, radius: i32) -> Census {
    let r = radius as f64;
    let r2 = r * r;
    let inside = |e: &&EntitySnapshot| {
        let (dx, dz) = (e.pos.x - at.x, e.pos.z - at.z);
        e.alive && dx.abs() <= r && dz.abs() <= r && (e.pos.y - at.y).abs() <= VERTICAL && dx * dx + dz * dz <= r2
    };
    let mut c = Census::default();
    let line = |c: &mut Census, key: &str, is_mod: bool| -> usize {
        match c.lines.iter().position(|l| l.type_key == key) {
            Some(i) => i,
            None => {
                c.lines.push(Line::new(key, is_mod));
                c.lines.len() - 1
            }
        }
    };
    for e in mobs.iter().filter(inside) {
        let Some(a) = &e.animal else { continue };
        let i = line(&mut c, &e.type_key, true);
        let l = &mut c.lines[i];
        l.count += 1;
        bump(&mut l.states, &a.state);
        bump(&mut l.groups, &a.herd_id);
        for look in &a.looks {
            bump(&mut l.looks, look);
        }
        c.total += 1;
    }
    for e in mobs.iter().filter(inside) {
        if e.animal.is_some() || !animal_category(e.category) {
            continue;
        }
        let i = line(&mut c, &e.type_key, false);
        c.lines[i].count += 1;
        c.total += 1;
    }
    for l in &mut c.lines {
        l.states.sort_by_key(|s| State::ALL.iter().position(|x| *x == s.0));
        l.looks.sort_by(|a, b| a.0.cmp(&b.0));
    }
    c
}

/// `FaunaCommand.run`: the lines of the report (`spawning`: [`super::spawn::spawning`] of the level).
pub fn report(c: &Census, radius: i32, spawning: bool) -> Vec<Reply> {
    let mut out = Vec::new();
    if c.total == 0 {
        out.push(Reply::ok(Msg::tr("polishforests.command.fauna_none", vec![Msg::lit(radius.to_string())])));
    } else {
        out.push(Reply::ok(
            Msg::tr("polishforests.command.fauna", vec![Msg::lit(radius.to_string()), Msg::lit(c.total.to_string())]).colored(GOLD),
        ));
        for l in &c.lines {
            let mut text = vec![Msg::lit(l.count.to_string())];
            if !l.states.is_empty() {
                text.push(Msg::lit(" ("));
                for (i, (s, n)) in l.states.iter().enumerate() {
                    if i > 0 {
                        text.push(Msg::lit(", "));
                    }
                    text.push(Msg::key(format!("polishforests.fauna.state.{}", s.id())));
                    text.push(Msg::lit(format!(" {n}")));
                }
                text.push(Msg::lit(")"));
            }
            let row = Msg::tr("polishforests.command.fauna_species", vec![Msg::key(l.type_key.clone()), Msg::Concat(text)]);
            out.push(Reply::ok(if l.is_mod { row.colored(GREEN) } else { row }));
            if l.is_mod {
                let mut looks = Vec::new();
                for (i, (k, n)) in l.looks.iter().enumerate() {
                    if i > 0 {
                        looks.push(Msg::lit(", "));
                    }
                    looks.push(Msg::key(format!("polishforests.fauna.look.{k}")));
                    looks.push(Msg::lit(format!(" {n}")));
                }
                let sizes = l.group_sizes();
                let joined = sizes.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(", ");
                let groups = Msg::tr(
                    "polishforests.command.fauna_groups",
                    vec![Msg::lit(sizes.len().to_string()), Msg::lit(joined), Msg::Concat(looks)],
                );
                out.push(Reply::ok(groups.colored(DARK_GREEN)));
            }
        }
    }
    if !spawning {
        out.push(Reply::ok(Msg::tr("polishforests.command.fauna_off", vec![Msg::lit(RULE_ID)]).colored(GRAY)));
    }
    out
}

/// Every translation key of the mod the report can use (the state and look keys included).
pub fn keys() -> Vec<String> {
    let mut k: Vec<String> = ["fauna", "fauna_none", "fauna_species", "fauna_groups", "fauna_off"]
        .iter()
        .map(|s| format!("polishforests.command.{s}"))
        .collect();
    k.extend(State::ALL.iter().map(|s| format!("polishforests.fauna.state.{}", s.id())));
    for look in [
        "young",
        "winter_coat",
        "summer_coat",
        "antlers_none",
        "antlers_velvet",
        "antlers_hard",
        "antlers_cast",
        "boar_male",
        "sow",
        "dark_morph",
        "red_morph",
    ] {
        k.push(format!("polishforests.fauna.look.{look}"));
    }
    k.extend(super::profile::Species::ALL.iter().map(|s| format!("entity.polishforests.{}", s.id())));
    k
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::body::{self, Tag, Traits};
    use super::super::profile::Species;
    use super::super::squirrel::MotionKind;
    use super::super::{Action, SubSeason};

    #[test]
    fn a_body_of_the_mod_counts_as_its_species() {
        let sub = SubSeason::MID_SUMMER;
        let traits = Traits { male: true, ..Default::default() };
        let name = Tag { species: Species::WildBoar, traits, look: body::look(Species::WildBoar, traits, false, sub, Action::ROOT, false) }.name();
        let at = Vec3::new(3.0, 64.0, 0.0);
        let calm = MindFacts::default();
        let boar = animal_snapshot(9, &name, at, Vec3::ZERO, true, false, calm, sub).expect("ours");
        assert_eq!(boar.type_key, "entity.polishforests.wild_boar");
        let a = boar.animal.as_ref().unwrap();
        assert_eq!((a.state, a.looks.clone()), (State::ROOTING, vec!["boar_male".to_owned()]));
        assert_eq!(a.herd_id, AnimalId(0, 9));
        let running = animal_snapshot(9, &name, at, Vec3::new(0.2, 0.0, 0.0), true, false, MindFacts { fleeing: true, ..calm }, sub).unwrap();
        assert_eq!(running.animal.unwrap().state, State::FLEEING);
        // A member of a group that walks a path: moving, counted with its leader.
        let member = animal_snapshot(9, &name, at, Vec3::ZERO, true, false, MindFacts { walking: true, herd: Some(4), ..calm }, sub).unwrap();
        let member = member.animal.unwrap();
        assert_eq!((member.state, member.herd_id), (State::MOVING, AnimalId(0, 4)));
        assert!(animal_snapshot(1, "Bob", at, Vec3::ZERO, true, false, calm, sub).is_none());
        let jay = Tag { species: Species::EurasianJay, traits: Traits::default(), look: body::look(Species::EurasianJay, Traits::default(), false, sub, Action::NONE, false) };
        let flying = animal_snapshot(2, &jay.name(), at, Vec3::ZERO, false, false, calm, sub).unwrap();
        assert_eq!(flying.animal.unwrap().state, State::FLYING);
        // With its mind: a jay that drops after a flight does not fly, one on a route does (and flees), one on a
        // perch is perched, one that hides an acorn caches.
        let of = |on_ground: bool, fleeing: bool, action: Action, facts: JayFacts| {
            let name = Tag { look: body::look(Species::EurasianJay, Traits::default(), false, sub, action, false), ..jay.clone() }.name();
            animal_snapshot(2, &name, at, Vec3::ZERO, on_ground, false, MindFacts { fleeing, jay: Some(facts), ..calm }, sub).unwrap().animal.unwrap().state
        };
        let none = JayFacts::default();
        assert_eq!(of(false, false, Action::NONE, none), State::IDLE);
        assert_eq!(of(false, false, Action::NONE, JayFacts { flying: true, ..none }), State::FLYING);
        assert_eq!(of(false, true, Action::NONE, JayFacts { flying: true, ..none }), State::FLEEING);
        assert_eq!(of(true, false, Action::NONE, JayFacts { perched: true, ..none }), State::PERCHED);
        assert_eq!(of(true, false, Action::EAT, JayFacts { carrying: true, ..none }), State::CACHING);
        // A squirrel: on the ground as the others; in its tree mode by the kind of its leg (its mind's, or without a
        // mind the one of its tag).
        let squirrel = |action: Action, tag_kind: MotionKind, facts: MindFacts| {
            let mut look = body::look(Species::RedSquirrel, Traits::default(), false, sub, action, false);
            look.motion = tag_kind;
            let name = Tag { species: Species::RedSquirrel, traits: Traits::default(), look }.name();
            animal_snapshot(3, &name, at, Vec3::ZERO, false, false, facts, sub).unwrap().animal.unwrap().state
        };
        let kind = |kind: MotionKind| MindFacts { squirrel: Some(SquirrelFacts { kind }), ..calm };
        assert_eq!(squirrel(Action::EAT, MotionKind::GROUND, calm), State::GRAZING);
        assert_eq!(squirrel(Action::NONE, MotionKind::GROUND, kind(MotionKind::CLIMB)), State::CLIMBING);
        assert_eq!(squirrel(Action::NONE, MotionKind::GROUND, kind(MotionKind::DESCEND)), State::CLIMBING);
        assert_eq!(squirrel(Action::NONE, MotionKind::GROUND, kind(MotionKind::CLING)), State::IN_TREE);
        assert_eq!(squirrel(Action::EAT, MotionKind::GROUND, kind(MotionKind::CLING)), State::GRAZING);
        assert_eq!(squirrel(Action::REST, MotionKind::GROUND, kind(MotionKind::CLING)), State::RESTING);
        assert_eq!(squirrel(Action::ALERT, MotionKind::GROUND, kind(MotionKind::CLING)), State::ALERT);
        assert_eq!(squirrel(Action::NONE, MotionKind::GROUND, kind(MotionKind::LEAP)), State::MOVING);
        assert_eq!(squirrel(Action::NONE, MotionKind::GROUND, MindFacts { fleeing: true, ..kind(MotionKind::RUN) }), State::FLEEING);
        assert_eq!(squirrel(Action::NONE, MotionKind::CLING, calm), State::IN_TREE);
        assert_eq!(squirrel(Action::NONE, MotionKind::CLIMB, kind(MotionKind::GROUND)), State::IDLE);
        let census = census(&[boar], Vec3::new(0.0, 64.0, 0.0), 16);
        assert_eq!((census.total, census.lines[0].is_mod), (1, true));
        assert!(body::looks(Species::RedSquirrel, Traits::default(), true, SubSeason::MID_WINTER).starts_with(&["young".to_owned(), "red_morph".to_owned()]));
    }
}
