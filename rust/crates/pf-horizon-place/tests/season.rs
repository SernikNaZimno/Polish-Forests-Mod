//! The season and ambience rules: the golden data of the Java rules (`pf-core/tests/golden/season.txt`, dumped by
//! `rust/golden/regen.sh season` from the mod's own classes) line by line, then the calendar boundaries, colors at a few
//! days, the herb phases, the ambience choices and the per-player schedule over a small test world.

use pf_core::habitat::{HabitatBiome, Species};
use pf_horizon_place::random::mix_stafford13;
use pf_horizon_place::season::ambience::{
    self, AmbienceWorld, EventOutcome, ForestKind, ForestVoice, JayOutcome, Listener, ModSound, Phase, PlayerView,
};
use pf_horizon_place::season::calendar::{self, FallbackCalendar, SeasonState, SubSeason};
use pf_horizon_place::season::fruit::{self, FruitLook};
use pf_horizon_place::season::ground::{self, GroundPlant, HerbModel, Look};
use pf_horizon_place::season::leaves::{self, LeafLook, VanillaLeaves};
use pf_horizon_place::season::{self, colors, foliage, AmbienceContext, GameRandom, XoroshiroSource};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::OnceLock;

/// The golden lines by tag: (arguments, results).
fn golden() -> &'static BTreeMap<String, Vec<(Vec<String>, Vec<String>)>> {
    static G: OnceLock<BTreeMap<String, Vec<(Vec<String>, Vec<String>)>>> = OnceLock::new();
    G.get_or_init(|| {
        let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../pf-core/tests/golden/season.txt");
        let text = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
        let mut out: BTreeMap<String, Vec<(Vec<String>, Vec<String>)>> = BTreeMap::new();
        for line in text.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()) {
            let (args, res) = line.split_once(':').unwrap_or_else(|| panic!("no ':' in {line}"));
            let mut a = args.split_whitespace().map(str::to_owned);
            let tag = a.next().unwrap();
            out.entry(tag).or_default().push((a.collect(), res.split_whitespace().map(str::to_owned).collect()));
        }
        out
    })
}

fn lines(tag: &str) -> &'static [(Vec<String>, Vec<String>)] {
    let v = golden().get(tag).unwrap_or_else(|| panic!("no golden lines {tag}"));
    assert!(!v.is_empty());
    v
}

fn i(s: &str) -> i64 {
    s.parse().unwrap_or_else(|e| panic!("{s}: {e}"))
}

fn d(s: &str) -> f64 {
    s.parse().unwrap_or_else(|e| panic!("{s}: {e}"))
}

fn same(a: f64, b: f64) -> bool {
    a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan())
}

fn species(o: &str) -> Species {
    Species::of(i(o) as usize)
}

fn sub(o: &str) -> SubSeason {
    SubSeason::ALL[i(o) as usize]
}

fn habitat(o: &str) -> Option<HabitatBiome> {
    let o = i(o);
    (o >= 0).then(|| HabitatBiome::of(o as usize))
}

/// Counts the mismatches of a golden tag, printing the first few, and fails when there is any.
fn check(tag: &str, mut f: impl FnMut(&[String], &[String]) -> Option<String>) -> usize {
    let mut bad = Vec::new();
    let all = lines(tag);
    for (a, r) in all {
        if let Some(m) = f(a, r) {
            bad.push(format!("{tag} {} : {} -> {m}", a.join(" "), r.join(" ")));
        }
    }
    for b in bad.iter().take(10) {
        eprintln!("{b}");
    }
    assert!(bad.is_empty(), "{tag}: {} of {} lines differ", bad.len(), all.len());
    all.len()
}

fn eq<T: PartialEq + std::fmt::Debug>(got: T, want: T) -> Option<String> {
    (got != want).then(|| format!("got {got:?}, want {want:?}"))
}

fn calendars() -> [FallbackCalendar; 4] {
    [calendar::BUILT_IN, FallbackCalendar::from_march(12), FallbackCalendar::new(1, SubSeason::MID_WINTER),
        FallbackCalendar::new(7, SubSeason::EARLY_AUTUMN)]
}

#[test]
fn golden_calendar() {
    let cals = calendars();
    check("daytime", |a, r| eq(cals[i(&a[0]) as usize].day_time_of(sub(&a[1]), i(&a[2]) as i32), i(&r[0])));
    check("cal", |a, r| {
        let c = &cals[i(&a[0]) as usize];
        assert_eq!((c.days_per_sub_season() as i64, c.start().ordinal() as i64), (i(&a[1]), i(&a[2])));
        let t = i(&a[3]);
        let p = c.progress_at(t);
        if !same(p, d(&r[1])) {
            return Some(format!("progress {p}"));
        }
        eq((c.sub_season_at(t).ordinal() as i64, c.step_at(t) as i64), (i(&r[0]), i(&r[2])))
    });
    check("step", |a, r| {
        let s = i(&a[0]) as i32;
        let sub = calendar::sub_season_of_step(s);
        eq((sub.ordinal() as i64, calendar::first_step(sub) as i64), (i(&r[0]), i(&r[1])))
    });
    check("stepat", |a, r| eq(calendar::step_at(d(&a[0])) as i64, i(&r[0])));
}

#[test]
fn golden_foliage() {
    let n = check("species", |a, r| {
        let s = species(&a[0]);
        let got = [foliage::leaf_fall(s), foliage::bud_burst(s), foliage::bare(s), foliage::autumn_start(s)];
        if got.iter().zip(&r[2..]).any(|(g, w)| !same(*g, d(w))) {
            return Some(format!("{got:?}"));
        }
        eq((foliage::conifer(s) as i64, foliage::marcescent(s) as i64), (i(&r[0]), i(&r[1])))
    });
    assert_eq!(n, foliage::species().len());
    let listed: Vec<usize> = lines("species").iter().map(|(a, _)| i(&a[0]) as usize).collect();
    assert_eq!(listed, foliage::species().iter().map(|s| s.ordinal()).collect::<Vec<_>>());
    check("leaf", |a, r| {
        let (s, step, phase, dry, raw) = (species(&a[0]), i(&a[1]) as i32, i(&a[2]) as i32, i(&a[3]) == 1, i(&a[4]) as u32);
        let color = foliage::color(s, step, phase, dry, raw).map_or(-1, |c| c as i64);
        let fall = leaves::chance(s, step, phase, dry).to_bits() as i32 as i64;
        eq((color, foliage::leafless(s, step, phase, dry) as i64, fall), (i(&r[0]), i(&r[1]), i(&r[2])))
    });
    check("at", |a, r| {
        eq(foliage::color_at(species(&a[0]), d(&a[1]), i(&a[2]) == 1, i(&a[3]) as u32).map(|c| c as i64), Some(i(&r[0])))
    });
    check("twigs", |a, r| eq(foliage::twigs(species(&a[0]), i(&a[1]) as u32).map(|c| c as i64), Some(i(&r[0]))));
    check("summer", |a, r| eq(foliage::summer(species(&a[0]), i(&a[1]) as u32).map(|c| c as i64), Some(i(&r[0]))));
    check("cwinter", |a, r| {
        let v = foliage::coniferous_winter(d(&a[0]));
        (!same(v, d(&r[0]))).then(|| format!("{v}"))
    });
    check("lerp", |a, r| eq(foliage::lerp(i(&a[0]) as u32, i(&a[1]) as u32, d(&a[2])) as i64, i(&r[0])));
    check("darken", |a, r| eq(foliage::darken(i(&a[0]) as u32, d(&a[1])) as i64, i(&r[0])));
}

#[test]
fn golden_fruit_and_vanilla_leaves() {
    let look = |l: FruitLook| l as i64;
    check("bear", |a, r| eq(fruit::bearing(i(&a[0]) as i32, i(&a[1]) as i32, i(&a[2]) as i32) as i64, i(&r[0])));
    check("rowan", |a, r| eq(look(fruit::look_at(d(&a[0]))), i(&r[0])));
    check("fruit", |a, r| {
        let v: Vec<i32> = a[1..].iter().map(|s| i(s) as i32).collect();
        eq(look(fruit::look(species(&a[0]), v[0], v[1], v[2], v[3], v[4])), i(&r[0]))
    });
    check("vnoise", |a, r| {
        let v = leaves::vanilla_noise(i(&a[0]) as i32, i(&a[1]) as i32);
        (!same(v, d(&r[0]))).then(|| format!("{v}"))
    });
    check("vphase", |a, r| eq(leaves::vanilla_phase(i(&a[0]) as i32, i(&a[1]) as i32) as i64, i(&r[0])));
}

#[test]
fn golden_ground() {
    let n = check("ground", |a, r| {
        let g = GroundPlant::ALL[i(&a[0]) as usize];
        let (step, x, z) = (i(&a[1]) as i32, i(&a[2]) as i32, i(&a[3]) as i32);
        eq((ground::look(g, step, x, z) as i64, ground::withdrawn(g, step, x, z) as i64), (i(&r[0]), i(&r[1])))
    });
    assert_eq!(n, GroundPlant::ALL.len() * 38 * 4);
    let args = |a: &[String]| (i(&a[0]) as i32, i(&a[1]) as i32, i(&a[2]) as i32, i(&a[3]) as u32);
    check("lily", |a, r| {
        let (s, x, z, raw) = args(a);
        eq((ground::lily_of_the_valley(s, x, z) as i64, ground::lily_color(s, x, z, raw) as i64), (i(&r[0]), i(&r[1])))
    });
    check("bilberry", |a, r| {
        let (s, x, z, raw) = args(a);
        eq(ground::bilberry_color(s, x, z, raw) as i64, i(&r[0]))
    });
    check("bracken", |a, r| {
        let (s, x, z, raw) = args(a);
        eq(ground::bracken_color(s, x, z, raw) as i64, i(&r[0]))
    });
    check("shift", |a, r| {
        let v = ground::shift(i(&a[0]) as i32, i(&a[1]) as i32);
        (!same(v, d(&r[0]))).then(|| format!("{v}"))
    });
    check("berry", |a, r| {
        let (x, y, z, serial) = (i(&a[0]) as i32, i(&a[1]) as i32, i(&a[2]) as i32, i(&a[3]));
        eq((ground::fertile(x, y, z) as i64, ground::ripe_after_catch_up(x, y, z, serial) as i64), (i(&r[0]), i(&r[1])))
    });
    check("fruiting", |a, r| eq(ground::fruiting(sub(&a[0])) as i64, i(&r[0])));
}

/// The test random source of the Java dump (`SeasonDump.TestRandom.seeded`).
fn test_random(seed: i64) -> XoroshiroSource {
    XoroshiroSource::new(mix_stafford13(seed ^ ambience::SALT), mix_stafford13(seed.wrapping_mul(31) ^ ambience::SALT))
}

#[test]
fn golden_ambience() {
    check("aphase", |a, r| eq(ambience::phase(i(&a[0])) as i64, i(&r[0])));
    check("kind", |a, r| {
        let h = habitat(&a[0]);
        eq((ambience::kind(h).map_or(-1, |k| k as i64), ambience::wet(h) as i64), (i(&r[0]), i(&r[1])))
    });
    check("silence", |a, r| eq(ambience::silence(sub(&a[0])).to_bits() as i64, i(&r[0])));
    check("chorus", |a, r| eq(ambience::chorus(Phase::ALL[i(&a[0]) as usize], sub(&a[1])) as i64, i(&r[0])));
    let n = check("weight", |a, r| {
        let v = ForestVoice::ALL[i(&a[0]) as usize];
        let w = v.weight(Phase::ALL[i(&a[1]) as usize], ForestKind::ALL[i(&a[2]) as usize], i(&a[3]) == 1, sub(&a[4]));
        eq(w.to_bits() as i64, i(&r[0]))
    });
    assert_eq!(n, 12 * 4 * 3 * 2 * 12);
    let mut voiced = 0;
    check("choose", |a, r| {
        let (h, s, p) = (habitat(&a[0]), sub(&a[1]), Phase::ALL[i(&a[2]) as usize]);
        let mut t = test_random(i(&a[3]));
        let first = ambience::choose(h, s, p, &mut t);
        let second = ambience::choose(h, s, p, &mut t);
        let interval = ambience::interval(p, &mut t);
        voiced += first.is_some() as usize;
        let o = |v: Option<ForestVoice>| v.map_or(-1, |v| v as i64);
        eq((o(first), o(second), interval as i64), (i(&r[0]), i(&r[1]), i(&r[2])))
    });
    assert!(voiced > 1000, "too few voiced draws: {voiced}");
}

#[test]
fn calendar_starts_in_may_and_turns_at_the_sub_season_boundaries() {
    let c = calendar::BUILT_IN;
    let day = calendar::TICKS_PER_DAY;
    let sub = 12 * day;
    assert_eq!(c.sub_season_at(0), SubSeason::LATE_SPRING);
    assert_eq!(c.step_at(0), 6);
    assert_eq!(c.sub_season_at(sub - 1), SubSeason::LATE_SPRING);
    assert_eq!(c.sub_season_at(sub), SubSeason::EARLY_SUMMER);
    assert_eq!(c.sub_season_at(10 * sub), SubSeason::EARLY_SPRING);
    assert_eq!(c.progress_at(10 * sub), 0.0);
    assert_eq!(c.sub_season_at(-1), SubSeason::MID_SPRING);
    assert_eq!(c.sub_season_at(12 * sub), SubSeason::LATE_SPRING, "the year wraps after 144 days");
    assert_eq!(c.day_time_of(SubSeason::LATE_SPRING, 0), 0);
    assert_eq!(c.day_time_of(SubSeason::EARLY_SPRING, 0), 10 * sub);
    for s in SubSeason::ALL {
        let t = c.day_time_of(s, 0);
        assert_eq!(c.sub_season_at(t), s);
        assert_eq!(c.step_at(t), calendar::first_step(s));
        assert_eq!(c.step_at(t + 4 * day), calendar::first_step(s) + 1);
        assert_eq!(c.step_at(t + 8 * day), calendar::first_step(s) + 2);
    }
    assert_eq!(SubSeason::LATE_SPRING.month(), 5);
    assert_eq!(SubSeason::MID_WINTER.month(), 1);
    assert_eq!(SubSeason::of_month(2), SubSeason::LATE_WINTER);
    assert_eq!(calendar::step_at(1.0), 35);
    assert_eq!(calendar::step_at(-0.5), 0);
    assert_eq!(c.name(), "built-in (12 days/sub-season)");
    // Serene Seasons: progress within the sub-season, clamped and kept below 1.
    assert_eq!(calendar::serene_year_progress(SubSeason::MID_SUMMER, 0.5), 4.5 / 12.0);
    assert!(calendar::serene_year_progress(SubSeason::LATE_WINTER, 3.0) < 1.0);
    let ss = SeasonState::serene(SubSeason::LATE_WINTER, 1.0, false);
    assert_eq!(ss.step(), 35);
    assert_eq!(ss.curve_step(), 13, "the foliage keeps the summer when Serene Seasons does not change it");
    assert!(calendar::ants_active(SubSeason::MID_SPRING) && calendar::ants_active(SubSeason::MID_AUTUMN));
    assert!(!calendar::ants_active(SubSeason::EARLY_SPRING) && !calendar::ants_active(SubSeason::LATE_AUTUMN));
}

#[test]
fn colors_at_a_few_days() {
    let oak_hornbeam = HabitatBiome::OAK_HORNBEAM_FOREST;
    let raw = colors::foliage_color(oak_hornbeam);
    let c = colors::biome_colors(oak_hornbeam);
    assert_eq!(c.grass, oak_hornbeam.grass_color() as u32);
    assert_eq!(c.water, oak_hornbeam.water_color() as u32);
    // The season changes neither grass nor water.
    assert_eq!(season::grass_color(oak_hornbeam), c.grass);
    assert_eq!(season::water_color(oak_hornbeam), c.water);
    // A new world (May): the birch in its summer cast, not bare; midwinter: bare twigs; mid-October: yellow.
    let may = season::built_in_season(0);
    let winter = season::built_in_season(calendar::BUILT_IN.day_time_of(SubSeason::MID_WINTER, 6));
    let october = season::built_in_season(calendar::BUILT_IN.day_time_of(SubSeason::MID_AUTUMN, 4));
    assert_eq!(season::leaf_look(Species::BIRCH, &may, 1, false, [0, 70, 0]), LeafLook::Leaves);
    assert_eq!(season::leaf_look(Species::BIRCH, &winter, 1, false, [0, 70, 0]), LeafLook::Twigs);
    assert_eq!(season::leaf_look(Species::OAK, &winter, 1, true, [0, 70, 0]), LeafLook::Leaves, "marcescent leaves stay");
    assert_eq!(season::leaf_look(Species::SPRUCE, &winter, 1, false, [0, 70, 0]), LeafLook::Leaves);
    let summer = season::leaf_color(Species::BIRCH, &season::built_in_season(calendar::BUILT_IN.day_time_of(SubSeason::MID_SUMMER, 6)), 1, false, raw)
        .unwrap();
    assert_eq!(summer >> 24, 0xFF);
    assert_eq!(summer & 0xFFFFFF, foliage::lerp(raw, 0xB8C049, 0.5), "the summer cast at weight 0.5");
    let yellow = season::leaf_color(Species::BIRCH, &october, 1, false, raw).unwrap() & 0xFFFFFF;
    let (red, green, blue) = ((yellow >> 16) & 255, (yellow >> 8) & 255, yellow & 255);
    assert!(red > blue + 60 && green > blue + 60, "birch yellow in October: {yellow:06X}");
    // Conifers ignore the biome color and the phase.
    assert_eq!(colors::leaf_tint(Species::SPRUCE, 13, 0, false, raw), colors::leaf_tint(Species::SPRUCE, 13, 3, false, 0x123456));
    assert_eq!(colors::leaf_tint(Species::SPRUCE, 13, 0, false, raw), Some(0xFF00_0000 | 0x619961));
    assert_eq!(colors::leaf_tint(Species::HAZEL, 13, 0, false, raw), None);
    // The twigs: the same all year, the default foliage without a level.
    assert_eq!(colors::twig_tint(Species::BIRCH, None), Some(0xFF00_0000 | foliage::lerp(foliage::DEFAULT_FOLIAGE, 0xD3B0B3, 0.9)));
    // The bilberry and the bracken over the raw grass; the flower beds have no seasonal tint.
    assert!(colors::ground_tint(GroundPlant::BILBERRY, 22, 5, 5, Some(c.grass)).is_some());
    assert!(colors::ground_tint(GroundPlant::BRACKEN, 22, 5, 5, Some(c.grass)).is_some());
    assert_eq!(colors::ground_tint(GroundPlant::WOOD_ANEMONE, 22, 5, 5, Some(c.grass)), None);
    assert_eq!(colors::lily_tint(13, 0, 0, None) & 0xFFFFFF, ground::lily_color(13, 0, 0, colors::DEFAULT_GRASS));
    assert_eq!(colors::VANILLA_BIRCH, 0xFF80A755);
}

#[test]
fn herbs_and_berries_follow_the_season() {
    // The wood anemone flowers in spring (all four jitters), is gone in summer and winter.
    for x in 0..8 {
        assert_eq!(ground::look(GroundPlant::WOOD_ANEMONE, 4, x, 0), Look::FULL);
        assert_eq!(ground::look(GroundPlant::WOOD_ANEMONE, 15, x, 0), Look::NONE);
        assert!(ground::shape_empty(GroundPlant::WOOD_ANEMONE, 30, x, 0));
        assert!(!ground::shape_empty(GroundPlant::BILBERRY, 30, x, 0));
        // The tall nettle shows the nettle's phases.
        assert_eq!(ground::look(GroundPlant::TALL_NETTLE, 14, x, 3), ground::look(GroundPlant::NETTLE, 14, x, 3));
    }
    assert_eq!(GroundPlant::of("polishforests:tall_yellow_iris"), Some(GroundPlant::TALL_YELLOW_IRIS));
    assert_eq!(GroundPlant::BOG_BILBERRY.id(), "bog_bilberry");
    assert_eq!(ground::herb_model(GroundPlant::NEEDLE_LITTER, 30, 0, 0, 0), HerbModel::Base);
    assert_eq!(ground::lily_model(30, false, 0, 0), HerbModel::Base);
    assert_eq!(ground::lily_model(30, true, 0, 0), HerbModel::Nothing);
    assert!(ground::lily_shape_empty(30, true, 0, 0) && !ground::lily_shape_empty(30, false, 0, 0));
    // The bilberry's random tick: ripening in July and August only on fertile plants, dropping afterwards.
    let fertile = (0..100).find(|&x| ground::fertile(x, 64, 0)).unwrap();
    let barren = (0..100).find(|&x| !ground::fertile(x, 64, 0)).unwrap();
    let mut r = XoroshiroSource::new(1, 2);
    let ripened = (0..600).filter(|_| fruit::berry_random_tick(SubSeason::MID_SUMMER, false, fertile, 64, 0, &mut r) == Some(true)).count();
    assert!((25..=80).contains(&ripened), "about one tick in {}: {ripened}", fruit::RIPEN);
    assert!((0..600).all(|_| fruit::berry_random_tick(SubSeason::MID_SUMMER, false, barren, 64, 0, &mut r).is_none()));
    let dropped = (0..400).filter(|_| fruit::berry_random_tick(SubSeason::EARLY_AUTUMN, true, fertile, 64, 0, &mut r) == Some(false)).count();
    assert!((70..=130).contains(&dropped), "about one tick in {}: {dropped}", fruit::DROP);
    assert!(fruit::berry_bonemeal_valid(SubSeason::LATE_SUMMER, false) && !fruit::berry_bonemeal_valid(SubSeason::LATE_SPRING, false));
    assert!(fruit::catch_up_needed(None, SubSeason::MID_SUMMER) && !fruit::catch_up_needed(Some(4), SubSeason::MID_SUMMER));
    assert!(!fruit::catch_up_berries(SubSeason::EARLY_AUTUMN, 0, fertile, 64, 0));
    assert!(!fruit::catch_up_berries(SubSeason::MID_SUMMER, 0, barren, 64, 0));
    assert!(fruit::seasonal_property("berries") && !fruit::seasonal_property("mossy"));
}

#[test]
fn leaf_fall_and_vanilla_leaves() {
    // Autumn rises above vanilla, none in summer, marcescent dry leaves in winter.
    assert_eq!(leaves::chance(Species::OAK, 13, 1, false), 0.0);
    let peak = (0..36).map(|s| leaves::chance(Species::OAK, s, 1, false)).fold(0.0f32, f32::max);
    assert_eq!(peak, leaves::AUTUMN_PEAK);
    assert_eq!(leaves::chance(Species::OAK, 31, 1, true), leaves::MARCESCENT_WINTER);
    assert_eq!(leaves::chance(Species::OAK, 31, 1, false), 0.0);
    assert_eq!(leaves::chance(Species::SCOTS_PINE, 19, 0, false), leaves::PINE_AUTUMN);
    assert_eq!(leaves::chance(Species::SPRUCE, 19, 0, false), leaves::NEEDLES);
    // Vanilla leaves: unchanged outside the Polska world and before the first step; scaled by their vanilla chance.
    assert_eq!(VanillaLeaves::of("minecraft:cherry_leaves"), Some(VanillaLeaves::Other));
    assert_eq!(VanillaLeaves::of("minecraft:oak_log"), None);
    assert_eq!(leaves::vanilla_leaf_fall(VanillaLeaves::Oak, 0.01, 22, false, 0, 0), 0.01);
    assert_eq!(leaves::vanilla_leaf_fall(VanillaLeaves::Oak, 0.01, -1, true, 0, 0), 0.01);
    let p = leaves::vanilla_phase(100, 100);
    assert_eq!(
        leaves::vanilla_leaf_fall(VanillaLeaves::Other, 0.1, 22, true, 100, 100),
        leaves::chance(Species::HORNBEAM, 22, p, false) * (0.1 / leaves::VANILLA)
    );
    assert!(leaves::vanilla_leafless(VanillaLeaves::Birch, 31, true, 0, 0));
    assert!(!leaves::vanilla_leafless(VanillaLeaves::Spruce, 31, true, 0, 0));
    assert!(!leaves::vanilla_leafless(VanillaLeaves::Birch, 31, false, 0, 0));
    assert!(leaves::vanilla_cut_out_in_fast_mode(VanillaLeaves::Jungle, 31, true));
    assert!(!leaves::vanilla_cut_out_in_fast_mode(VanillaLeaves::Jungle, 13, true));
    // Phases form patches: equal shares of the four phases over a large area.
    let mut n = [0; 4];
    for x in (-2000..2000).step_by(37) {
        for z in (-2000..2000).step_by(41) {
            n[leaves::vanilla_phase(x, z) as usize] += 1;
        }
    }
    let total: i32 = n.iter().sum();
    assert!(n.iter().all(|&k| k * 6 > total), "phase shares {n:?}");
    // The rowan's fruit: some bearing leaves ripe in September, none in winter.
    let sept = calendar::first_step(SubSeason::EARLY_AUTUMN) + 1;
    let ripe = (0..400).filter(|&x| fruit::look(Species::ROWAN, sept, 1, x, 70, 0) == FruitLook::RIPE).count();
    assert!((40..=150).contains(&ripe), "{ripe}");
    assert!((0..400).all(|x| fruit::look(Species::ROWAN, 31, 1, x, 70, 0) == FruitLook::NONE));
    assert!((0..400).all(|x| fruit::look(Species::BIRCH, sept, 1, x, 70, 0) == FruitLook::NONE));
}

#[test]
fn ambience_choices() {
    let mut r = XoroshiroSource::new(7, 11);
    let ctx = |h, s, t| AmbienceContext { habitat: h, sub_season: s, clock_time: t };
    // No forest, no voice; and no draw is made.
    let before = r.clone();
    assert_eq!(season::ambience_pick(&ctx(Some(HabitatBiome::HAY_MEADOW), SubSeason::LATE_SPRING, 1000), &mut r), None);
    assert_eq!(season::ambience_pick(&ctx(None, SubSeason::LATE_SPRING, 1000), &mut r), None);
    assert_eq!(r, before);
    // Night: only the owl (and the frog in a wet forest in March and April).
    let mut night = BTreeMap::new();
    for _ in 0..2000 {
        if let Some(v) = season::ambience_pick(&ctx(Some(HabitatBiome::ALDER_CARR), SubSeason::MID_SPRING, 18_000), &mut r) {
            *night.entry(format!("{v:?}")).or_insert(0) += 1;
        }
    }
    assert_eq!(night.keys().cloned().collect::<Vec<_>>(), ["COMMON_FROG", "TAWNY_OWL"]);
    // Winter dawn in a pine forest: only the year-round voices, many silent events.
    let mut silent = 0;
    for _ in 0..2000 {
        match season::ambience_pick(&ctx(Some(HabitatBiome::FRESH_PINE_FOREST), SubSeason::MID_WINTER, 0), &mut r) {
            None => silent += 1,
            Some(v) => assert!(v.months() == ambience::months(1, 12) || v == ForestVoice::WOODPECKER_DRUM, "{v:?} in January"),
        }
    }
    assert!((1050..=1350).contains(&silent), "{silent}");
    // The dawn chorus of April to June.
    assert!(ambience::chorus(Phase::DAWN, SubSeason::LATE_SPRING) && !ambience::chorus(Phase::DAY, SubSeason::LATE_SPRING));
    // Intervals by part of the day.
    for _ in 0..500 {
        assert!((200..=360).contains(&ambience::interval(Phase::DAWN, &mut r)));
        assert!((480..=800).contains(&ambience::interval(Phase::NIGHT, &mut r)));
    }
    // Volumes and sounds.
    assert_eq!(ambience::voice_volume(ForestVoice::CUCKOO, 30.0), 6.0);
    assert_eq!(ambience::voice_volume(ForestVoice::GOLDCREST, 40.0), 3.0);
    assert_eq!(ambience::screech_volume(10.0), 3.5);
    assert_eq!(ForestVoice::COMMON_FROG.sound().id(), "polishforests:entity.common_frog.croak");
    assert_eq!(ModSound::by_path("ambient.forest.jay"), Some(ModSound::JAY));
    assert_eq!(ModSound::WILD_BOAR_SNORT.subtitle().0, "subtitles.polishforests.entity.wild_boar.snort");
    assert_eq!(ambience::scaled(300, 0), 300);
    assert_eq!(ambience::scaled(3, 10), 1);
}

/// A flat forest: every column has a trunk of `trunk` logs from y 64 (top log at 63 + trunk) in a loaded area.
struct Forest {
    trunk: i32,
    habitat: Option<HabitatBiome>,
    jay_entity: bool,
    answers: usize,
}

impl AmbienceWorld for Forest {
    fn has_chunk(&self, chunk_x: i32, chunk_z: i32) -> bool {
        chunk_x.abs() < 20 && chunk_z.abs() < 20
    }
    fn height_no_leaves(&self, _x: i32, _z: i32) -> i32 {
        64 + self.trunk
    }
    fn is_log(&self, _x: i32, y: i32, _z: i32) -> bool {
        (64..64 + self.trunk).contains(&y)
    }
    fn habitat(&self, _x: i32, _y: i32, _z: i32) -> Option<HabitatBiome> {
        self.habitat
    }
    fn jay_near(&self, _x: f64, _y: f64, _z: f64) -> bool {
        self.jay_entity
    }
    fn jay_answers(&mut self, _x: f64, _y: f64, _z: f64, _now: i64) -> bool {
        self.answers += 1;
        self.jay_entity
    }
}

#[test]
fn listener_schedule() {
    let player = PlayerView { x: 0.5, y: 70.0, z: 0.5, eye_y: 71.62, running_threat: false, surface_habitat: Some(HabitatBiome::OAK_HORNBEAM_FOREST) };
    let mut world = Forest { trunk: 10, habitat: Some(HabitatBiome::OAK_HORNBEAM_FOREST), jay_entity: false, answers: 0 };
    let mut l = Listener::new(20_261_211, 0x1234, -0x5678, 1000, 1);
    assert!((1200..1800).contains(&l.next));
    assert_eq!(l.clone(), Listener::new(20_261_211, 0x1234, -0x5678, 1000, 1), "the schedule is a function of seed and UUID");
    let (mut played, mut chorus, mut events) = (0, 0, 0);
    let mut last_event = None;
    // Five days at dawn of May (clock 0 … 1999 repeating): events every 200-360 ticks, a chorus voice after most.
    for now in 1000..1000 + 5 * 24_000 {
        let clock = now % 2000;
        let t = l.tick(&mut world, &player, now, clock, SubSeason::LATE_SPRING, 1);
        if let Some(e) = t.event {
            events += 1;
            if let Some(prev) = last_event {
                assert!((200..=360).contains(&(now - prev)), "interval {}", now - prev);
            }
            last_event = Some(now);
            if let EventOutcome::Played(p) = e {
                played += 1;
                assert!(!p.chorus);
                assert_eq!(p.y, 64.0 + 10.0 - 1.0 + 2.0, "above the top log");
                let d = ((p.x - 0.5).powi(2) + (p.z - 0.5).powi(2)).sqrt();
                assert!((20.0..=70.0).contains(&d), "{d}");
                assert!((0.94..1.06).contains(&p.pitch));
                assert!(p.volume >= p.voice.range() as f32 / 16.0);
                assert_ne!(p.voice, ForestVoice::TAWNY_OWL);
            }
        }
        if let Some(EventOutcome::Played(p)) = t.chorus {
            assert!(p.chorus);
            chorus += 1;
        }
        assert!(t.jay.is_none(), "a walking player startles no jay");
    }
    assert!(events > 300 && played == events, "{played} of {events}");
    assert!(chorus * 10 > played * 8, "chorus {chorus} after {played}");
    // Trunks too short: no tree; a meadow: no forest.
    let mut short = Forest { trunk: 5, ..world };
    let t = Listener::new(1, 2, 3, 0, 1).tick(&mut short, &player, 10_000, 6000, SubSeason::MID_SUMMER, 1);
    assert_eq!(t.event, Some(EventOutcome::NoTree));
    let mut meadow = Forest { trunk: 10, habitat: Some(HabitatBiome::HAY_MEADOW), jay_entity: false, answers: 0 };
    let t = Listener::new(1, 2, 3, 0, 1).tick(&mut meadow, &player, 10_000, 6000, SubSeason::MID_SUMMER, 1);
    assert_eq!(t.event, Some(EventOutcome::NotForest));
    // A running player startles jays (not at night), at most once per 200-400 ticks; a jay entity answers instead.
    let runner = PlayerView { running_threat: true, ..player };
    for jay_entity in [false, true] {
        let mut w = Forest { trunk: 10, habitat: Some(HabitatBiome::OAK_HORNBEAM_FOREST), jay_entity, answers: 0 };
        let mut l = Listener::new(5, 6, 7, 0, 1);
        let mut jays = Vec::new();
        for now in 0..24_000 {
            let t = l.tick(&mut w, &runner, now, 6000, SubSeason::MID_SUMMER, 1);
            if let Some(j) = t.jay {
                assert_eq!(now % 10, 5);
                match j {
                    JayOutcome::Screech { volume, .. } => assert!(!jay_entity && volume >= 3.5),
                    JayOutcome::Answered => assert!(jay_entity),
                    JayOutcome::NoTree => panic!("trunks everywhere"),
                }
                jays.push(now);
            }
        }
        assert!(jays.len() > 40, "{}", jays.len());
        assert!(jays.windows(2).all(|w| w[1] - w[0] >= 200));
        assert_eq!(w.answers, jays.len());
        let at_night = (0..2400).filter_map(|now| l.tick(&mut w, &runner, 24_000 + now, 18_000, SubSeason::MID_SUMMER, 1).jay).count();
        assert_eq!(at_night, 0);
    }
}

#[test]
fn xoroshiro_source_draws() {
    let mut r = XoroshiroSource::new(3, 4);
    for bound in [1, 2, 3, 7, 41, 161, 1 << 20, i32::MAX] {
        for _ in 0..200 {
            let v = r.next_int(bound);
            assert!((0..bound).contains(&v));
        }
    }
    for _ in 0..1000 {
        let f = r.next_float();
        let d = r.next_double();
        assert!((0.0..1.0).contains(&f) && (0.0..1.0).contains(&d));
    }
}
