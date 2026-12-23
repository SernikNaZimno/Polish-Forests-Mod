//! The diagnostic chat commands of a "Poland" world (Java `pl.polishforests.command.PolishForestsCommands`), the pure
//! part: the usages Horizon registers, the parser of a command line, and the answers as message trees of the mod's
//! translation keys (never formatted English).
//!
//! - `/polishforests find <target>`: the nearest landscape type, landform, water, coast form, Tatra part or detail, or
//!   anthill ([`Target`]);
//! - `find biome <id>`, `find zone <id>` (step S9) and `find stand <type>` (step DR1): the nearest biome or zone of the
//!   habitat classifier, or managed stand of a composition type ([`habitat_targets`]);
//! - `elevation <from> <to>`: the nearest dry terrain with an elevation in the range (m a.s.l.);
//! - `highest [radius_km]`: the highest point of the area;
//! - `list`: the targets, biomes and zones;
//! - `here`: the terrain at the player's position and its habitat ([`here`]).
//!
//! `find`, `elevation` and `highest` need operator level 2 (step HG1, V1-d4); `list` and `here` are open to everyone.
//! The world type "Default + Polish Forests" has its own branches ([`vanilla`], Java `VanillaTargets`, R8b-2), and a
//! vanilla world that holds the mod's biome region those with its own differences ([`region`]); `fauna` is
//! `super::fauna::report`.
//!
//! A search runs in two halves, as Java `runSearch`: [`start`] answers at once ("Searching for …" or a failure) and
//! returns the [`Search`], whose [`Search::run`] may run on another thread; it checks a cancellation flag and the
//! time limit [`SEARCH_LIMIT_MS`] (Java `Deadline`) and returns the report. [`run`] does both in one call.

pub mod grid_search;
pub mod habitat_targets;
pub mod here;
pub mod parallel;
pub mod region;
pub mod targets;
pub mod text;
pub mod transect;
pub mod vanilla;

use super::world::PolandWorld;
use pf_core::habitat::{HabitatBiome, Mode, Zone};
use pf_core::jmath;
use pf_core::stand::anthill_plan::Anthill;
use pf_core::tree::StandComposition;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
pub use targets::{Kind, Target};

/// `ChatFormatting.GOLD`.
pub const GOLD: u32 = 0xFFAA00;
/// `ChatFormatting.GREEN`.
pub const GREEN: u32 = 0x55FF55;

/// Step S9: longest search of `find`, `find biome`, `find zone`, `find stand` and `elevation` before it gives up (ms).
pub const SEARCH_LIMIT_MS: u64 = 60_000;

/// A chat message: a tree of translation keys of the mod (`assets/polishforests/lang/en_us.json`), literals and
/// teleport links.
#[derive(Clone, Debug, PartialEq)]
pub enum Msg {
    /// `Component.translatable(key, args)`.
    Translate { key: String, args: Vec<Msg> },
    /// `Component.literal(text)` (also the numbers and lower-case enum names Java passes as plain arguments).
    Literal(String),
    /// The message in an RGB color (its children inherit it unless they set their own).
    Colored(Box<Msg>, u32),
    /// The message in italics.
    Italic(Box<Msg>),
    /// A clickable entry of `list`: clicking puts `command` in the chat box, hovering shows `hover`.
    Suggest { text: Box<Msg>, command: String, hover: Box<Msg> },
    /// The coordinates of a result as a clickable teleport link (Java `chat.coordinates` with `/tp @s x y z`); `y` is
    /// the height of the generated surface when known.
    Teleport { x: i32, y: Option<i32>, z: i32 },
    /// The messages one after another.
    Concat(Vec<Msg>),
}

impl Msg {
    pub fn tr(key: impl Into<String>, args: Vec<Msg>) -> Msg {
        Msg::Translate { key: key.into(), args }
    }

    pub fn key(key: impl Into<String>) -> Msg {
        Msg::Translate { key: key.into(), args: Vec::new() }
    }

    pub fn lit(text: impl Into<String>) -> Msg {
        Msg::Literal(text.into())
    }

    pub fn colored(self, rgb: u32) -> Msg {
        Msg::Colored(Box::new(self), rgb)
    }

    /// Every translation key of the tree, depth first.
    pub fn keys(&self) -> Vec<&str> {
        let mut out = Vec::new();
        self.collect_keys(&mut out);
        out
    }

    fn collect_keys<'a>(&'a self, out: &mut Vec<&'a str>) {
        match self {
            Msg::Translate { key, args } => {
                out.push(key);
                args.iter().for_each(|a| a.collect_keys(out));
            }
            Msg::Colored(m, _) | Msg::Italic(m) => m.collect_keys(out),
            Msg::Suggest { text, hover, .. } => {
                text.collect_keys(out);
                hover.collect_keys(out);
            }
            Msg::Concat(v) => v.iter().for_each(|m| m.collect_keys(out)),
            Msg::Literal(_) | Msg::Teleport { .. } => {}
        }
    }
}

/// One line sent to the player: `sendSuccess` or `sendFailure` (red).
#[derive(Clone, Debug, PartialEq)]
pub struct Reply {
    pub failure: bool,
    pub msg: Msg,
}

impl Reply {
    pub fn ok(msg: Msg) -> Reply {
        Reply { failure: false, msg }
    }

    pub fn fail(msg: Msg) -> Reply {
        Reply { failure: true, msg }
    }
}

// ------------------------------------------------------------------ grammar

/// A parsed command. The names of targets, biomes, zones and stand types stay as typed: the command reports an unknown
/// one when it runs, as Java does.
#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    List,
    Here,
    Find { target: String },
    FindBiome { biome: String },
    FindZone { zone: String },
    FindStand { stand: String },
    Elevation { from: i32, to: i32 },
    Highest { radius_km: Option<i32> },
}

/// `Commands.LEVEL_GAMEMASTERS`.
pub const LEVEL_GAMEMASTERS: u8 = 2;

/// The usages Horizon registers, with their operator level (step HG1: `find`, `elevation` and `highest` need level 2,
/// `list` and `here` are open to everyone). The literal `find biome|zone|stand` come before `find <target>`, as
/// Brigadier prefers a literal to an argument.
pub fn usages() -> Vec<(String, u8)> {
    [
        ("polishforests find biome <biome:word>", LEVEL_GAMEMASTERS),
        ("polishforests find zone <zone:word>", LEVEL_GAMEMASTERS),
        ("polishforests find stand <stand:word>", LEVEL_GAMEMASTERS),
        ("polishforests find <target:word>", LEVEL_GAMEMASTERS),
        ("polishforests elevation <from:integer> <to:integer>", LEVEL_GAMEMASTERS),
        ("polishforests highest [radius_km:integer]", LEVEL_GAMEMASTERS),
        ("polishforests list", 0),
        ("polishforests here", 0),
    ]
    .into_iter()
    .map(|(u, l)| (u.to_owned(), l))
    .collect()
}

/// The operator level a parsed command needs.
pub fn level(cmd: &Command) -> u8 {
    match cmd {
        Command::List | Command::Here => 0,
        _ => LEVEL_GAMEMASTERS,
    }
}

/// The suggestions of the word arguments (Java `suggests`): the target ids, biome ids, zone ids (all but `none`) and
/// composition types (all but `basic`).
pub fn suggestions(argument: &str) -> Vec<String> {
    match argument {
        "target" => Target::ALL.iter().map(|t| t.id()).collect(),
        "biome" => HabitatBiome::ALL.iter().map(|b| b.id().to_owned()).collect(),
        "zone" => zone_ids(),
        "stand" => stand_ids(),
        _ => Vec::new(),
    }
}

/// Brigadier's vanilla keys of the parse errors (Minecraft's own lang file, not the mod's).
pub const VANILLA_KEYS: &[&str] = &[
    "command.unknown.command",
    "command.unknown.argument",
    "parsing.int.expected",
    "parsing.int.invalid",
    "argument.integer.low",
    "argument.integer.big",
];

/// Parses a command line without its slash (a leading slash is skipped). Errors are Brigadier's (vanilla keys,
/// [`VANILLA_KEYS`]): an unknown or incomplete command, a trailing argument, a bad or out-of-range integer (`from` and
/// `to` in -100..=3000, `radius_km` in 1..=200).
pub fn parse(line: &str) -> Result<Command, Msg> {
    let line = line.trim();
    let line = line.strip_prefix('/').unwrap_or(line);
    let t: Vec<&str> = line.split_whitespace().collect();
    let unknown = || Msg::key("command.unknown.command");
    let extra = || Msg::key("command.unknown.argument");
    if t.first() != Some(&"polishforests") {
        return Err(unknown());
    }
    let exact = |n: usize, cmd: Command| -> Result<Command, Msg> {
        match t.len().cmp(&n) {
            std::cmp::Ordering::Less => Err(unknown()),
            std::cmp::Ordering::Greater => Err(extra()),
            std::cmp::Ordering::Equal => Ok(cmd),
        }
    };
    let word = |i: usize| -> Result<String, Msg> {
        let w = t.get(i).ok_or_else(unknown)?;
        if w.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | '+')) {
            Ok((*w).to_owned())
        } else {
            Err(extra())
        }
    };
    match t.get(1).copied() {
        Some("list") => exact(2, Command::List),
        Some("here") => exact(2, Command::Here),
        Some("find") => match t.get(2).copied() {
            Some("biome") => exact(4, Command::FindBiome { biome: word(3)? }),
            Some("zone") => exact(4, Command::FindZone { zone: word(3)? }),
            Some("stand") => exact(4, Command::FindStand { stand: word(3)? }),
            Some(_) => exact(3, Command::Find { target: word(2)? }),
            None => Err(unknown()),
        },
        Some("elevation") => {
            let from = integer(t.get(2).copied(), -100, 3_000)?;
            let to = integer(t.get(3).copied(), -100, 3_000)?;
            exact(4, Command::Elevation { from, to })
        }
        Some("highest") => {
            if t.len() == 2 {
                return Ok(Command::Highest { radius_km: None });
            }
            let r = integer(t.get(2).copied(), 1, 200)?;
            exact(3, Command::Highest { radius_km: Some(r) })
        }
        _ => Err(unknown()),
    }
}

/// `IntegerArgumentType.integer(min, max)`.
fn integer(token: Option<&str>, min: i32, max: i32) -> Result<i32, Msg> {
    let token = token.ok_or_else(|| Msg::key("command.unknown.command"))?;
    if !token.chars().all(|c| c.is_ascii_digit() || c == '-' || c == '.') {
        return Err(Msg::key("parsing.int.expected"));
    }
    let v: i32 = token.parse().map_err(|_| Msg::tr("parsing.int.invalid", vec![Msg::lit(token)]))?;
    if v < min {
        return Err(Msg::tr("argument.integer.low", vec![Msg::lit(min.to_string()), Msg::lit(v.to_string())]));
    }
    if v > max {
        return Err(Msg::tr("argument.integer.big", vec![Msg::lit(max.to_string()), Msg::lit(v.to_string())]));
    }
    Ok(v)
}

// ------------------------------------------------------------------ names

/// Ids of the zones a player can search for (every zone except NONE).
pub fn zone_ids() -> Vec<String> {
    Zone::ALL.iter().filter(|&&z| z != Zone::NONE).map(|z| z.id()).collect()
}

/// Step DR1: the composition types of `find stand` (every type but the basic one).
pub fn stand_ids() -> Vec<String> {
    StandComposition::ALL.iter().filter(|&&c| c != StandComposition::BASIC).map(|c| c.id().to_owned()).collect()
}

/// `biome.polishforests.<id>`.
pub fn biome_name(b: HabitatBiome) -> Msg {
    Msg::key(format!("biome.polishforests.{}", b.id()))
}

/// `HabitatInfo.zone`: `polishforests.zone.<id>`.
pub fn zone_name(id: &str) -> Msg {
    Msg::key(format!("polishforests.zone.{id}"))
}

/// `polishforests.composition.<id>`.
pub fn composition_name(c: StandComposition) -> Msg {
    Msg::key(format!("polishforests.composition.{}", c.id()))
}

fn mode_name(mode: Mode) -> Msg {
    Msg::key(if mode == Mode::PRESENT_DAY { "polishforests.options.landscape.today" } else { "polishforests.options.landscape.natural" })
}

/// Every translation key of the mod this module can emit (for the lang check).
pub fn keys() -> Vec<String> {
    let mut out: Vec<String> = [
        "elevation_range",
        "found",
        "found_planned",
        "found_unconfirmed",
        "here",
        "here_belt",
        "here_detail",
        "here_habitat",
        "here_no_trees",
        "here_placeholder",
        "here_stand",
        "here_tatra",
        "highest_found",
        "highest_name",
        "no_tatra",
        "not_found",
        "not_in_mode",
        "not_in_scale",
        "search_failed",
        "search_timeout",
        "searching",
        "unknown_biome",
        "unknown_stand",
        "unknown_target",
        "unknown_zone",
        "not_poland",
        "vanilla_absent",
        "vanilla_here",
        "vanilla_here_climate",
        "vanilla_no_stands",
        "vanilla_no_target",
        "vanilla_no_zones",
    ]
    .iter()
    .map(|k| format!("polishforests.command.{k}"))
    .collect();
    out.extend(["polishforests.options.landscape.today", "polishforests.options.landscape.natural"].map(String::from));
    out.extend(Kind::ALL.iter().map(|k| format!("polishforests.kind.{}", k.id())));
    out.extend(["polishforests.kind.biome", "polishforests.kind.zone"].map(String::from));
    out.extend(Target::ALL.iter().map(|t| format!("polishforests.target.{}", t.id())));
    out.extend(HabitatBiome::ALL.iter().map(|b| format!("biome.polishforests.{}", b.id())));
    // Every zone, NONE too (the habitat line of `here`).
    out.extend(Zone::ALL.iter().map(|z| format!("polishforests.zone.{}", z.id())));
    out.extend(StandComposition::ALL.iter().map(|c| format!("polishforests.composition.{}", c.id())));
    out.extend(here::keys());
    out.extend(vanilla::keys());
    out
}

// ------------------------------------------------------------------ execution

/// The immediate answer of a command and the search it starts, if any.
#[derive(Debug)]
pub struct Started {
    pub replies: Vec<Reply>,
    pub search: Option<Search>,
}

/// What a search looks for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Job {
    Target(Target),
    Biome(HabitatBiome),
    Zone(Zone),
    Stand(StandComposition),
    Elevation { lo: i32, hi: i32 },
    Highest { radius: f64 },
    /// Step FA8 (`runAnthillSearch`): the nearest mounds of the plan.
    Anthill,
}

/// A search started by [`start`]: what it looks for, from where, its name in the messages and its radius (m, for the
/// "not found" message). Owns its data, so it can be sent to another thread.
#[derive(Clone, Debug, PartialEq)]
pub struct Search {
    pub job: Job,
    pub origin: [f64; 3],
    pub name: Msg,
    pub radius: f64,
}

/// The result of a search, before it is reported.
#[derive(Clone, Debug, PartialEq)]
pub enum Outcome {
    /// Found at (x, z); `elevation` is the height of the highest point (m a.s.l.); `unconfirmed` when the search was
    /// cut short after the hit (a nearer place may exist).
    Found { at: [f64; 2], elevation: Option<f64>, unconfirmed: bool },
    NotFound,
    /// Cancelled or over the time limit without a hit.
    TimedOut,
    /// Step FA8: the [`targets::ANTHILL_CHECKED`] nearest mounds of the plan, nearest first. The game side checks
    /// whether each one stands in a loaded chunk (Java `AnthillFeature.standing`); [`Search::report`] reports the
    /// nearest at its planned place (`found_planned`).
    Anthills(Vec<Anthill>),
}

/// The cancellation check of one search (Java `Deadline`): true after [`SEARCH_LIMIT_MS`] or once `stopped` is set; it
/// remembers whether it ever returned true.
pub struct Deadline<'a> {
    deadline: Instant,
    stopped: &'a AtomicBool,
    fired: AtomicBool,
}

impl<'a> Deadline<'a> {
    pub fn new(limit: Duration, stopped: &'a AtomicBool) -> Deadline<'a> {
        Deadline { deadline: Instant::now() + limit, stopped, fired: AtomicBool::new(false) }
    }

    pub fn check(&self) -> bool {
        if !self.fired.load(Ordering::Relaxed) && (Instant::now() > self.deadline || self.stopped.load(Ordering::Relaxed)) {
            self.fired.store(true, Ordering::Relaxed);
        }
        self.fired.load(Ordering::Relaxed)
    }

    /// Whether the search was cancelled.
    pub fn fired(&self) -> bool {
        self.fired.load(Ordering::Relaxed)
    }
}

/// Runs a command to the end: [`start`], then the search, if any, on this thread.
pub fn run(world: &PolandWorld, cmd: &Command, player: [f64; 3], cancelled: &AtomicBool) -> Vec<Reply> {
    let mut s = start(world, cmd, player);
    if let Some(search) = s.search.take() {
        s.replies.extend(search.run(world, cancelled));
    }
    s.replies
}

/// The immediate half of a command (Java `list`, `here`, `find`, `findBiome`, `findZone`, `findStand`,
/// `findElevation`, `highest` up to `runSearch`).
pub fn start(world: &PolandWorld, cmd: &Command, player: [f64; 3]) -> Started {
    let done = |replies: Vec<Reply>| Started { replies, search: None };
    let searching = |job: Job, name: Msg, radius: f64| Started {
        replies: vec![Reply::ok(Msg::tr("polishforests.command.searching", vec![name.clone()]))],
        search: Some(Search { job, origin: player, name, radius }),
    };
    let model = world.model();
    let mode = world.classifier().mode();
    match cmd {
        Command::List => done(list()),
        Command::Here => done(here::here(world, player)),
        Command::Find { target } => {
            let arg = target.to_uppercase();
            let Some(target) = Target::from_name(&arg) else {
                return done(vec![Reply::fail(Msg::tr("polishforests.command.unknown_target", vec![Msg::lit(arg.to_lowercase())]))]);
            };
            if target.kind() == Kind::Anthill {
                return searching(Job::Anthill, target.display_name(), targets::ANTHILL_RADIUS);
            }
            let mut replies = vec![Reply::ok(Msg::tr("polishforests.command.searching", vec![target.display_name()]))];
            if matches!(target.kind(), Kind::Tatra | Kind::Site) && !model.has_tatra() {
                replies.push(Reply::fail(Msg::key("polishforests.command.no_tatra")));
                return done(replies);
            }
            // Step TT6: the huts are built only in the present-day mode.
            if let Some(site) = target.site()
                && !pf_core::tatra::exists(site, mode == Mode::PRESENT_DAY)
            {
                replies.push(Reply::fail(Msg::tr("polishforests.command.not_in_mode", vec![target.display_name(), mode_name(mode)])));
                return done(replies);
            }
            let radius = if target.coastal() {
                targets::coastal_radius(model)
            } else if matches!(target.kind(), Kind::Tatra | Kind::Site) {
                targets::tatra_radius(model)
            } else {
                targets::phases(model, target.fine()).last().unwrap()[1]
            };
            let name = target.display_name();
            Started { replies, search: Some(Search { job: Job::Target(target), origin: player, name, radius }) }
        }
        Command::FindBiome { biome } => {
            let arg = biome.to_lowercase();
            let Some(biome) = HabitatBiome::by_id(&arg) else {
                return done(vec![Reply::fail(Msg::tr("polishforests.command.unknown_biome", vec![Msg::lit(arg)]))]);
            };
            let name = biome_name(biome);
            if !habitat_targets::occurs_biome(biome, mode) {
                return done(vec![Reply::fail(Msg::tr("polishforests.command.not_in_mode", vec![name, mode_name(mode)]))]);
            }
            if habitat_targets::tatra_only_biome(biome) && !model.has_tatra() {
                return done(vec![Reply::fail(Msg::key("polishforests.command.no_tatra"))]);
            }
            searching(Job::Biome(biome), name, habitat_targets::radius_biome(world, biome))
        }
        Command::FindZone { zone } => {
            let arg = zone.to_lowercase();
            let Some(zone) = Zone::ALL.iter().copied().find(|&z| z != Zone::NONE && z.id() == arg) else {
                return done(vec![Reply::fail(Msg::tr("polishforests.command.unknown_zone", vec![Msg::lit(arg)]))]);
            };
            let name = zone_name(&zone.id());
            if !habitat_targets::occurs_zone(zone, mode) {
                return done(vec![Reply::fail(Msg::tr("polishforests.command.not_in_mode", vec![name, mode_name(mode)]))]);
            }
            if !habitat_targets::occurs_zone_in_scale(zone, model.scale()) {
                return done(vec![Reply::fail(Msg::tr("polishforests.command.not_in_scale", vec![name]))]);
            }
            if habitat_targets::tatra_only_zone(zone) && !model.has_tatra() {
                return done(vec![Reply::fail(Msg::key("polishforests.command.no_tatra"))]);
            }
            searching(Job::Zone(zone), name, habitat_targets::radius_zone(world, zone))
        }
        Command::FindStand { stand } => {
            let arg = stand.to_lowercase();
            let Some(kind) = StandComposition::by_id(&arg).filter(|&c| c != StandComposition::BASIC) else {
                return done(vec![Reply::fail(Msg::tr("polishforests.command.unknown_stand", vec![Msg::lit(arg)]))]);
            };
            let name = composition_name(kind);
            if kind.present_day_only() && mode != Mode::PRESENT_DAY {
                return done(vec![Reply::fail(Msg::tr("polishforests.command.not_in_mode", vec![name, mode_name(mode)]))]);
            }
            searching(Job::Stand(kind), name, habitat_targets::radius_stand(world))
        }
        Command::Elevation { from, to } => {
            let (lo, hi) = ((*from).min(*to), (*from).max(*to));
            let name = Msg::tr("polishforests.command.elevation_range", vec![Msg::lit(lo.to_string()), Msg::lit(hi.to_string())]);
            searching(Job::Elevation { lo, hi }, name, targets::phases(model, false).last().unwrap()[1])
        }
        Command::Highest { radius_km } => {
            let radius = match radius_km {
                Some(km) if *km > 0 => *km as f64 * 1000.0,
                _ => {
                    if model.scale().is_realistic() {
                        20_000.0
                    } else {
                        3_000.0
                    }
                }
            };
            let name = Msg::tr("polishforests.command.highest_name", vec![Msg::lit(text::fixed(radius / 1000.0, 0))]);
            searching(Job::Highest { radius }, name, radius)
        }
    }
}

impl Search {
    /// Runs the search with the time limit [`SEARCH_LIMIT_MS`] and the stop flag, and reports it.
    pub fn run(&self, world: &PolandWorld, stopped: &AtomicBool) -> Vec<Reply> {
        let outcome = self.execute(world, &Deadline::new(Duration::from_millis(SEARCH_LIMIT_MS), stopped));
        self.report(world, &outcome)
    }

    /// The search itself (Java: the function given to `runSearch`, and the `Deadline` read after it).
    pub fn execute(&self, world: &PolandWorld, deadline: &Deadline) -> Outcome {
        let cancelled = || deadline.check();
        let [ox, _, oz] = self.origin;
        let mut elevation = None;
        let found = match self.job {
            Job::Target(t) => targets::locate(world, t, ox, oz, &cancelled),
            Job::Biome(b) => habitat_targets::locate_biome(world, b, ox, oz, &cancelled),
            Job::Zone(z) => habitat_targets::locate_zone(world, z, ox, oz, &cancelled),
            Job::Stand(c) => habitat_targets::locate_stand(world, c, ox, oz, &cancelled),
            Job::Elevation { lo, hi } => targets::locate_elevation(world.model(), lo, hi, ox, oz, &cancelled),
            Job::Highest { radius } => {
                // Java `highestPoint` takes no cancellation check.
                let [x, z, h] = targets::highest_point(world.model(), ox, oz, radius);
                elevation = Some(h);
                Some([x, z])
            }
            Job::Anthill => {
                return match targets::anthills(world, ox, oz, targets::ANTHILL_RADIUS, targets::ANTHILL_CHECKED, &cancelled) {
                    Some(list) => Outcome::Anthills(list),
                    None => Outcome::TimedOut,
                };
            }
        };
        match found {
            None if deadline.fired() => Outcome::TimedOut,
            None => Outcome::NotFound,
            Some(at) => Outcome::Found { at, elevation, unconfirmed: deadline.fired() },
        }
    }

    /// The report of an outcome (Java: the `whenComplete` of `runSearch`, `highest` and `runAnthillSearch`).
    pub fn report(&self, world: &PolandWorld, outcome: &Outcome) -> Vec<Reply> {
        report(&self.name, self.radius, self.origin, outcome, &|x, z| Some(surface_y(world, x, z)))
    }
}

/// The report of an outcome of a search for `name` within `radius` blocks of `origin` (Java: the `whenComplete` of
/// `runSearch`, `highest` and `runAnthillSearch`); `surface` gives the height of the generated surface of a column for
/// the teleport link, when known.
pub fn report(name: &Msg, radius: f64, origin: [f64; 3], outcome: &Outcome, surface: &dyn Fn(i32, i32) -> Option<i32>) -> Vec<Reply> {
    let seconds = Msg::lit((SEARCH_LIMIT_MS / 1000).to_string());
    let not_found =
        |radius: f64| Reply::fail(Msg::tr("polishforests.command.not_found", vec![name.clone(), Msg::lit(text::fixed(radius / 1000.0, 0))]));
    let found = |at: [f64; 2], key: &str, name: Msg, extra: Vec<Msg>| {
        let y = surface(at[0].floor() as i32, at[1].floor() as i32);
        found_at(origin, at, y, key, name, extra)
    };
    let reply = match outcome {
        Outcome::TimedOut => Reply::fail(Msg::tr("polishforests.command.search_timeout", vec![name.clone(), seconds])),
        Outcome::NotFound => not_found(radius),
        Outcome::Found { at, elevation: Some(h), .. } => {
            let title = Msg::tr("polishforests.command.highest_found", vec![Msg::lit(text::fixed(*h, 0))]);
            found(*at, "polishforests.command.found", title, Vec::new())
        }
        Outcome::Found { at, elevation: None, unconfirmed: true } => {
            found(*at, "polishforests.command.found_unconfirmed", name.clone(), vec![seconds])
        }
        Outcome::Found { at, elevation: None, unconfirmed: false } => found(*at, "polishforests.command.found", name.clone(), Vec::new()),
        Outcome::Anthills(list) => match list.first() {
            Some(a) => found([a.center_x(), a.center_z()], "polishforests.command.found_planned", name.clone(), Vec::new()),
            None => not_found(targets::ANTHILL_RADIUS),
        },
    };
    vec![reply]
}

/// Java `report`: the found message `key` with the name, the distance (m), the teleport link and `extra`. `y` is the
/// height of a place found in the world (a standing anthill); without it the height of the generated surface at the
/// block (Java `getBaseHeight(WORLD_SURFACE_WG)`, here without the caves: [`surface_y`]).
pub fn found_reply(
    world: &PolandWorld,
    origin: [f64; 3],
    found: [f64; 2],
    y: Option<i32>,
    key: &str,
    name: Msg,
    extra: Vec<Msg>,
) -> Reply {
    let y = y.unwrap_or_else(|| surface_y(world, found[0].floor() as i32, found[1].floor() as i32));
    found_at(origin, found, Some(y), key, name, extra)
}

/// The found message `key` with the name, the distance (m) from `origin`, the teleport link to the block of `found`
/// (at height `y` when known) and `extra`.
pub fn found_at(origin: [f64; 3], found: [f64; 2], y: Option<i32>, key: &str, name: Msg, extra: Vec<Msg>) -> Reply {
    let x = found[0].floor() as i32;
    let z = found[1].floor() as i32;
    let distance = jmath::round(jmath::hypot(found[0] - origin[0], found[1] - origin[2])) as i32;
    let mut args = vec![name, Msg::lit(distance.to_string()), Msg::Teleport { x, y, z }];
    args.extend(extra);
    Reply::ok(Msg::tr(key, args))
}

/// The first free block above the generated surface of column (x, z), water included (Java
/// `PolandChunkGenerator.getBaseHeight` for `WORLD_SURFACE_WG`, without the cave ground of the cave mode).
pub fn surface_y(world: &PolandWorld, x: i32, z: i32) -> i32 {
    let s = world.sample(x, z);
    let v = world.vertical();
    let (min_y, max_y) = (v.min_y(), v.max_y());
    let mut top = jmath::clamp_i(v.top_block_y(s.surface), min_y + 1, max_y);
    if s.has_water() {
        top = top.max(v.top_block_y(s.water_level as f64).min(max_y));
    }
    top + 1
}

// ------------------------------------------------------------------ list

/// `list`: a line per target kind, then the biomes and the zones, each id clickable (suggesting its `find` command,
/// hovering its name).
pub fn list() -> Vec<Reply> {
    let line = |kind_key: String, entries: Vec<(String, String, Msg)>| {
        let mut parts = vec![Msg::key(kind_key), Msg::lit(": ")];
        for (i, (id, command, hover)) in entries.into_iter().enumerate() {
            if i > 0 {
                parts.push(Msg::lit(", "));
            }
            parts.push(Msg::Suggest { text: Box::new(Msg::lit(id).colored(GREEN)), command, hover: Box::new(hover) });
        }
        Reply::ok(Msg::Concat(parts).colored(GOLD))
    };
    let mut out = Vec::new();
    for &kind in Kind::ALL {
        let entries = Target::ALL
            .iter()
            .filter(|t| t.kind() == kind)
            .map(|t| (t.id(), format!("/polishforests find {}", t.id()), t.display_name()))
            .collect();
        out.push(line(format!("polishforests.kind.{}", kind.id()), entries));
    }
    let biomes = HabitatBiome::ALL
        .iter()
        .map(|&b| (b.id().to_owned(), format!("/polishforests find biome {}", b.id()), biome_name(b)))
        .collect();
    out.push(line("polishforests.kind.biome".into(), biomes));
    let zones = zone_ids().into_iter().map(|z| (z.clone(), format!("/polishforests find zone {z}"), zone_name(&z))).collect();
    out.push(line("polishforests.kind.zone".into(), zones));
    out
}
