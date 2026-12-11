//! The diagnostic commands of a "Poland" world (gameplay scale, Tatras on, a fixed seed): the grammar of the usages,
//! the parser, the translation keys of every answer, the structure of `list` and `here`, and searches whose results
//! are checked by property (the found column really is the target).

use pf_core::habitat::{Habitat, HabitatBiome, Zone};
use pf_horizon_place::commands::{
    self, habitat_targets, here, targets, Command, Job, Msg, Outcome, Reply, Search, Target, VANILLA_KEYS,
};
use pf_horizon_place::settings::PolandSettings;
use pf_horizon_place::world::PolandWorld;
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::OnceLock;

const SEED: i64 = 20_261_209;

fn world() -> &'static PolandWorld {
    static WORLD: OnceLock<PolandWorld> = OnceLock::new();
    WORLD.get_or_init(|| PolandWorld::new(SEED, PolandSettings::PRESET_GAMEPLAY))
}

fn lang() -> &'static serde_json::Map<String, serde_json::Value> {
    static LANG: OnceLock<serde_json::Map<String, serde_json::Value>> = OnceLock::new();
    LANG.get_or_init(|| {
        let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../src/main/generated/assets/polishforests/lang/en_us.json");
        let text = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
        serde_json::from_str::<serde_json::Value>(&text).unwrap().as_object().unwrap().clone()
    })
}

/// Every key of the replies is the mod's (in en_us.json) or one of Brigadier's vanilla parse errors.
fn assert_keys(replies: &[Reply]) {
    let mods: BTreeSet<String> = commands::keys().into_iter().collect();
    for r in replies {
        for k in r.msg.keys() {
            assert!(lang().contains_key(k), "{k} is not in en_us.json ({:?})", r.msg);
            assert!(mods.contains(k), "{k} is missing from commands::keys()");
        }
    }
}

fn key_of(m: &Msg) -> &str {
    match m {
        Msg::Translate { key, .. } => key,
        Msg::Colored(m, _) | Msg::Italic(m) => key_of(m),
        Msg::Concat(v) => key_of(&v[0]),
        _ => "",
    }
}

fn args_of(m: &Msg) -> &[Msg] {
    match m {
        Msg::Translate { args, .. } => args,
        _ => &[],
    }
}

fn run(line: &str, at: [f64; 3]) -> Vec<Reply> {
    let cmd = commands::parse(line).unwrap_or_else(|e| panic!("{line}: {e:?}"));
    let replies = commands::run(world(), &cmd, at, &AtomicBool::new(false));
    assert_keys(&replies);
    replies
}

/// The found position of a search's last reply: (x, z) of its teleport link.
fn teleport(replies: &[Reply]) -> Option<(i32, Option<i32>, i32)> {
    let last = replies.last()?;
    if last.failure || key_of(&last.msg) != "polishforests.command.found" {
        return None;
    }
    args_of(&last.msg).iter().find_map(|a| match a {
        Msg::Teleport { x, y, z } => Some((*x, *y, *z)),
        _ => None,
    })
}

fn search(job: Job) -> Outcome {
    let s = Search { job, origin: [0.5, 80.0, 0.5], name: Msg::lit("t"), radius: 0.0 };
    let stop = AtomicBool::new(false);
    s.execute(world(), &commands::Deadline::new(std::time::Duration::from_secs(120), &stop))
}

// ------------------------------------------------------------------ grammar

/// `polishforests find biome <biome:word>`: literals, then `<name:kind>`, optional `[name:kind]` only at the end.
fn usage_ok(u: &str) -> bool {
    const KINDS: [&str; 8] = ["word", "text", "integer", "number", "boolean", "player", "item", "block_pos"];
    let mut optional = false;
    for (i, t) in u.split(' ').enumerate() {
        if optional {
            return false;
        }
        let arg = |inner: &str| {
            inner.split_once(':').is_some_and(|(n, k)| {
                !n.is_empty() && n.chars().all(|c| c.is_ascii_lowercase() || c == '_') && KINDS.contains(&k)
            })
        };
        if let Some(inner) = t.strip_prefix('<').and_then(|t| t.strip_suffix('>')) {
            if i == 0 || !arg(inner) {
                return false;
            }
        } else if let Some(inner) = t.strip_prefix('[').and_then(|t| t.strip_suffix(']')) {
            if i == 0 || !arg(inner) {
                return false;
            }
            optional = true;
        } else if t.is_empty() || !t.chars().all(|c| c.is_ascii_lowercase() || c == '_') {
            return false;
        }
    }
    true
}

#[test]
fn usages_follow_the_grammar_and_parse() {
    let usages = commands::usages();
    assert_eq!(usages.len(), 8);
    for (u, level) in &usages {
        assert!(usage_ok(u), "{u}");
        let open = u.ends_with(" list") || u.ends_with(" here");
        assert_eq!(*level, if open { 0 } else { 2 }, "{u}");
        // An instance of the usage parses, with the same level.
        let line: Vec<String> = u
            .split(' ')
            .filter(|t| !t.starts_with('['))
            .map(|t| match t {
                "<from:integer>" => "100".into(),
                "<to:integer>" => "300".into(),
                t if t.starts_with('<') => "river".into(),
                t => t.to_owned(),
            })
            .collect();
        let cmd = commands::parse(&line.join(" ")).unwrap_or_else(|e| panic!("{u}: {e:?}"));
        assert_eq!(commands::level(&cmd), *level, "{u}");
    }
    assert!(!usage_ok("polishforests [a:integer] b"));
    assert!(!usage_ok("polishforests <a:float>"));
}

#[test]
fn parses_the_commands() {
    use Command::*;
    let p = |s: &str| commands::parse(s);
    assert_eq!(p("polishforests list"), Ok(List));
    assert_eq!(p("/polishforests here"), Ok(Here));
    assert_eq!(p("polishforests find river"), Ok(Find { target: "river".into() }));
    assert_eq!(p("polishforests find biome fresh_pine_forest"), Ok(FindBiome { biome: "fresh_pine_forest".into() }));
    assert_eq!(p("polishforests find zone strandline"), Ok(FindZone { zone: "strandline".into() }));
    assert_eq!(p("polishforests find stand birch"), Ok(FindStand { stand: "birch".into() }));
    assert_eq!(p("polishforests elevation 300 -20"), Ok(Elevation { from: 300, to: -20 }));
    assert_eq!(p("polishforests highest"), Ok(Highest { radius_km: None }));
    assert_eq!(p("polishforests  highest  12 "), Ok(Highest { radius_km: Some(12) }));
    let err = |s: &str| p(s).map(|_| ()).unwrap_err().keys()[0].to_owned();
    assert_eq!(err("polishforests"), "command.unknown.command");
    assert_eq!(err("polishforests find"), "command.unknown.command");
    assert_eq!(err("polishforests find biome"), "command.unknown.command");
    assert_eq!(err("polishforests find river lake"), "command.unknown.argument");
    assert_eq!(err("polishforests list now"), "command.unknown.argument");
    assert_eq!(err("polishforests elevation 1"), "command.unknown.command");
    assert_eq!(err("polishforests elevation x 1"), "parsing.int.expected");
    assert_eq!(err("polishforests elevation -101 1"), "argument.integer.low");
    assert_eq!(err("polishforests highest 201"), "argument.integer.big");
    assert_eq!(err("polishforests highest 0"), "argument.integer.low");
    assert_eq!(err("worldedit list"), "command.unknown.command");
    for k in ["command.unknown.command", "command.unknown.argument", "parsing.int.expected", "argument.integer.low"] {
        assert!(VANILLA_KEYS.contains(&k));
    }
}

#[test]
fn suggestions_list_the_ids() {
    assert_eq!(commands::suggestions("target").len(), Target::ALL.len());
    assert!(commands::suggestions("zone").iter().all(|z| z != "none"));
    assert_eq!(commands::suggestions("stand"), ["birch", "pine_planted", "spruce_planted"]);
    assert!(commands::suggestions("biome").contains(&"mixed_forest".to_owned()));
}

// ------------------------------------------------------------------ keys

#[test]
fn every_key_is_in_the_lang_file() {
    let keys = commands::keys();
    assert!(keys.len() > 200, "{}", keys.len());
    let missing: Vec<&String> = keys.iter().filter(|k| !lang().contains_key(k.as_str())).collect();
    assert!(missing.is_empty(), "not in en_us.json: {missing:?}");
    // The Polish lang file has them too.
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../src/main/generated/assets/polishforests/lang/pl_pl.json");
    let pl: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap();
    let missing: Vec<&String> = keys.iter().filter(|k| pl.get(k.as_str()).is_none()).collect();
    assert!(missing.is_empty(), "not in pl_pl.json: {missing:?}");
}

#[test]
fn failures_name_the_problem() {
    let at = [0.5, 80.0, 0.5];
    let last = |line: &str| run(line, at).pop().unwrap();
    let r = last("polishforests find volcano");
    assert!(r.failure);
    assert_eq!(key_of(&r.msg), "polishforests.command.unknown_target");
    assert_eq!(args_of(&r.msg), [Msg::lit("volcano")]);
    assert_eq!(key_of(&last("polishforests find biome jungle").msg), "polishforests.command.unknown_biome");
    assert_eq!(key_of(&last("polishforests find zone none").msg), "polishforests.command.unknown_zone");
    assert_eq!(key_of(&last("polishforests find stand basic").msg), "polishforests.command.unknown_stand");
    // The preset is in the natural mode: no meadows, no planted stands, no huts; no montane tall herbs at this scale.
    assert_eq!(key_of(&last("polishforests find biome hay_meadow").msg), "polishforests.command.not_in_mode");
    assert_eq!(key_of(&last("polishforests find stand pine_planted").msg), "polishforests.command.not_in_mode");
    assert_eq!(key_of(&last("polishforests find zone tree_row").msg), "polishforests.command.not_in_mode");
    assert_eq!(key_of(&last("polishforests find zone montane_tall_herbs").msg), "polishforests.command.not_in_scale");
    let hut = run("polishforests find shepherd_hut", at);
    assert_eq!(hut.len(), 2);
    assert_eq!(key_of(&hut[0].msg), "polishforests.command.searching");
    assert_eq!(key_of(&hut[1].msg), "polishforests.command.not_in_mode");
}

// ------------------------------------------------------------------ list and here

#[test]
fn list_has_a_line_per_kind_and_the_biomes_and_zones() {
    let replies = commands::list();
    assert_keys(&replies);
    assert_eq!(replies.len(), targets::Kind::ALL.len() + 2);
    let expected: Vec<String> = targets::Kind::ALL
        .iter()
        .map(|k| format!("polishforests.kind.{}", k.id()))
        .chain(["polishforests.kind.biome".into(), "polishforests.kind.zone".into()])
        .collect();
    let got: Vec<&str> = replies.iter().map(|r| key_of(&r.msg)).collect();
    assert_eq!(got, expected);
    let suggestions: usize = replies
        .iter()
        .map(|r| match &r.msg {
            Msg::Colored(inner, commands::GOLD) => match &**inner {
                Msg::Concat(parts) => parts.iter().filter(|p| matches!(p, Msg::Suggest { .. })).count(),
                _ => 0,
            },
            _ => panic!("a list line is gold"),
        })
        .sum();
    assert_eq!(suggestions, Target::ALL.len() + HabitatBiome::ALL.len() + Zone::ALL.len() - 1);
}

fn assert_here_shape(replies: &[Reply]) {
    assert!(replies.iter().all(|r| !r.failure));
    assert_eq!(key_of(&replies[0].msg), "polishforests.command.here");
    assert_eq!(args_of(&replies[0].msg).len(), 5);
    let last = &replies[replies.len() - 1].msg;
    assert_eq!(key_of(last), "polishforests.command.here_habitat");
    assert_eq!(args_of(last).len(), 10);
    let order = [
        "polishforests.command.here",
        "polishforests.command.here_tatra",
        "polishforests.command.here_detail",
        "polishforests.command.here_belt",
        "polishforests.command.here_stand",
        "polishforests.command.here_habitat",
    ];
    let mut at = 0;
    for r in replies {
        let i = order.iter().position(|k| *k == key_of(&r.msg)).expect("a here line");
        assert!(i >= at, "out of order: {replies:?}");
        at = i + 1;
    }
}

#[test]
fn here_describes_the_column() {
    let w = world();
    for at in [[0.5, 70.0, 0.5], [1234.5, 90.0, -987.5], [-20_000.5, 100.0, 15_000.5]] {
        let replies = run("polishforests here", at);
        assert_here_shape(&replies);
        let s = w.sample(at[0].floor() as i32, at[2].floor() as i32);
        let first = args_of(&replies[0].msg);
        let d = w.model().describe(at[0], at[2]);
        assert_eq!(first[0], Msg::lit(d.sample.kind.name().to_ascii_lowercase()));
        let code = w.code(&s, at[0].floor() as i32, at[2].floor() as i32);
        let habitat = args_of(&replies.last().unwrap().msg);
        assert_eq!(habitat[0], commands::biome_name(Habitat::biome(code)).colored(commands::GREEN));
    }
}

#[test]
fn here_in_a_forest_shows_the_stand() {
    let Outcome::Found { at, .. } = search(Job::Biome(HabitatBiome::FRESH_PINE_FOREST)) else { panic!("no pine forest") };
    let replies = run("polishforests here", [at[0], 90.0, at[1]]);
    assert_here_shape(&replies);
    assert!(replies.iter().any(|r| key_of(&r.msg) == "polishforests.command.here_stand"), "{replies:?}");
    let info = here::HabitatInfo::of(world(), at[0].floor() as i32, 90, at[1].floor() as i32);
    assert!(!info.trees.is_empty(), "a pine forest has trees");
}

#[test]
fn here_in_the_tatras_shows_the_part_and_the_belt() {
    let Outcome::Found { at, .. } = search(Job::Target(Target::HIGH_TATRA)) else { panic!("no High Tatras") };
    assert!(targets::matches(world(), Target::HIGH_TATRA, at[0], at[1]));
    let replies = run("polishforests here", [at[0], 200.0, at[1]]);
    assert_here_shape(&replies);
    let keys: Vec<&str> = replies.iter().map(|r| key_of(&r.msg)).collect();
    assert!(keys.contains(&"polishforests.command.here_tatra"), "{keys:?}");
    assert!(keys.contains(&"polishforests.command.here_belt"), "{keys:?}");
}

// ------------------------------------------------------------------ searches

#[test]
fn find_reports_a_matching_column() {
    let w = world();
    for (line, target) in
        [("river", Target::RIVER), ("lake", Target::LAKE), ("beskids", Target::BESKIDS), ("stream", Target::STREAM)]
    {
        let replies = run(&format!("polishforests find {line}"), [0.5, 80.0, 0.5]);
        assert_eq!(key_of(&replies[0].msg), "polishforests.command.searching");
        assert_eq!(args_of(&replies[0].msg), [target.display_name()]);
        let Outcome::Found { at, unconfirmed: false, .. } = search(Job::Target(target)) else { panic!("{line} not found") };
        assert!(targets::matches(w, target, at[0], at[1]), "{line} at {at:?}");
        let (x, y, z) = teleport(&replies).unwrap_or_else(|| panic!("{line}: {replies:?}"));
        assert_eq!((x, z), (at[0].floor() as i32, at[1].floor() as i32));
        assert_eq!(y, Some(commands::surface_y(w, x, z)));
    }
}

#[test]
fn find_biome_and_zone_report_their_habitat() {
    let w = world();
    for biome in [HabitatBiome::FRESH_PINE_FOREST, HabitatBiome::ALDER_CARR, HabitatBiome::RIVER] {
        let replies = run(&format!("polishforests find biome {}", biome.id()), [0.5, 80.0, 0.5]);
        let (x, _, z) = teleport(&replies).unwrap_or_else(|| panic!("{biome:?}: {replies:?}"));
        let Outcome::Found { at, .. } = search(Job::Biome(biome)) else { panic!() };
        assert_eq!((x, z), (at[0].floor() as i32, at[1].floor() as i32));
        assert_eq!(Habitat::biome(targets::code(w, at[0], at[1])), biome);
    }
    let Outcome::Found { at, .. } = search(Job::Zone(Zone::CHANNEL)) else { panic!("no channel") };
    assert_eq!(Habitat::zone(targets::code(w, at[0], at[1])), Zone::CHANNEL);
    assert!(habitat_targets::radius_zone(w, Zone::CHANNEL) > 0.0);
}

#[test]
fn find_stand_reports_a_birch_stand() {
    let replies = run("polishforests find stand birch", [0.5, 80.0, 0.5]);
    assert!(teleport(&replies).is_some(), "{replies:?}");
}

#[test]
fn highest_climbs_to_a_local_maximum() {
    let w = world();
    let replies = run("polishforests highest 1", [0.5, 80.0, 0.5]);
    assert_eq!(key_of(&replies[0].msg), "polishforests.command.searching");
    assert_eq!(key_of(&args_of(&replies[0].msg)[0]), "polishforests.command.highest_name");
    assert_eq!(args_of(&args_of(&replies[0].msg)[0]), [Msg::lit("1")]);
    let last = &replies[1].msg;
    assert_eq!(key_of(last), "polishforests.command.found");
    let [x, z, h] = targets::highest_point(w.model(), 0.5, 0.5, 1_000.0);
    assert!(h >= w.model().land_elevation(0.5, 0.5));
    for (dx, dz) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
        assert!(w.model().land_elevation(x + dx, z + dz) <= h, "not a local maximum at {x}, {z}");
    }
    assert_eq!(args_of(&args_of(last)[0]), [Msg::lit(commands::text::fixed(h, 0))]);
}

#[test]
fn a_cancelled_search_times_out() {
    let stop = AtomicBool::new(true);
    let s = Search { job: Job::Target(Target::SEA), origin: [0.5, 80.0, 0.5], name: Target::SEA.display_name(), radius: 1.0 };
    let replies = s.run(world(), &stop);
    assert_keys(&replies);
    assert_eq!(key_of(&replies[0].msg), "polishforests.command.search_timeout");
}

#[test]
fn find_anthill_reports_the_planned_mound() {
    let replies = run("polishforests find anthill", [0.5, 80.0, 0.5]);
    let last = replies.last().unwrap();
    let key = key_of(&last.msg);
    assert!(key == "polishforests.command.found_planned" || key == "polishforests.command.not_found", "{replies:?}");
}

#[test]
fn coastal_tatra_and_site_targets_match() {
    let w = world();
    for target in [Target::BEACH, Target::CIRQUE, Target::TARN, Target::CAVE_MOUTH, Target::SNOW_PATCH] {
        let Outcome::Found { at, .. } = search(Job::Target(target)) else { panic!("{target:?} not found") };
        assert!(targets::matches(w, target, at[0], at[1]), "{target:?} at {at:?}");
        if target == Target::CAVE_MOUTH {
            // `here` at the anchor names the detail, 0 blocks away.
            let replies = run("polishforests here", [at[0] + 0.5, 150.0, at[1] + 0.5]);
            assert_here_shape(&replies);
            let detail = replies.iter().find(|r| key_of(&r.msg) == "polishforests.command.here_detail").expect("a detail");
            assert_eq!(args_of(&detail.msg)[0], Target::CAVE_MOUTH.display_name());
            assert_eq!(args_of(&detail.msg)[1], Msg::lit("1"));
        }
    }
}

#[test]
fn elevation_and_mountain_biomes_are_found_high_up() {
    let w = world();
    let Outcome::Found { at, .. } = search(Job::Elevation { lo: 1_900, hi: 3_000 }) else { panic!("no terrain above 1900 m") };
    let s = w.model().sample(at[0], at[1]);
    assert!(!s.has_water() && (1_900.0..=3_000.0).contains(&s.surface), "{} m", s.surface);
    for biome in [HabitatBiome::DWARF_PINE_SCRUB, HabitatBiome::MONTANE_SPRUCE_FOREST] {
        let Outcome::Found { at, .. } = search(Job::Biome(biome)) else { panic!("{biome:?} not found") };
        assert_eq!(Habitat::biome(targets::code(w, at[0], at[1])), biome);
    }
}
