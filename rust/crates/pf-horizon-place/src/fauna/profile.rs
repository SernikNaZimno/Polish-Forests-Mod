//! What the fauna knows about a species (Java `entity/base/AnimalProfile` and the `PROFILE` of each species), the
//! entity types of `ModEntities` and the attributes of `X.createAttributes()`.
//!
//! The four species in the order of the spawners ([`Species::ALL`], Java `ModEntities.fauna()`): the roe deer, the wild
//! boar, the red squirrel and the Eurasian jay; the common frog is a variant of the vanilla frog ([`super::frog`]).

use super::random::FaunaRandom;
use super::SubSeason;
use super::SubSeason::*;
use pf_core::habitat::HabitatBiome;
use pf_core::habitat::HabitatBiome::*;

/// Distance (blocks) from a forest within which an open column is the forest edge (`AnimalProfile.EDGE_REACH`).
pub const EDGE_REACH: i32 = 8;
/// Blocks in a hectare (`AnimalProfile.BLOCKS_PER_HECTARE`; the animals are 1:1 in both scales, KFA-3).
pub const BLOCKS_PER_HECTARE: f64 = 10_000.0;
/// Ticks of a day.
pub const DAY: i64 = 24_000;

/// An inclusive range of whole numbers (`AnimalProfile.Range`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Range {
    pub min: i32,
    pub max: i32,
}

impl Range {
    pub const fn new(min: i32, max: i32) -> Range {
        Range { min, max }
    }

    /// `sample(random::nextInt)`: always one draw of `nextInt(max - min + 1)`, also for a range of one value.
    pub fn sample(self, r: &mut dyn FaunaRandom) -> i32 {
        self.min + r.next_int(self.max - self.min + 1)
    }

    pub fn contains(self, n: i32) -> bool {
        n >= self.min && n <= self.max
    }

    pub fn mean(self) -> f64 {
        (self.min + self.max) as f64 / 2.0
    }
}

/// What a species does in a bout of its daily routine (`AnimalProfile.Activity`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub enum Activity {
    FEED,
    REST,
    MOVE,
}

/// A part of the daily schedule from `from_tick` (time of day, 0 = 6:00) to the next one: the shares of the bouts of
/// feeding, resting and moving that start in it (`AnimalProfile.Period`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Period {
    pub from_tick: i32,
    pub feed: f32,
    pub rest: f32,
    pub move_: f32,
}

impl Period {
    pub const fn new(from_tick: i32, feed: f32, rest: f32, move_: f32) -> Period {
        Period { from_tick, feed, rest, move_ }
    }

    /// The share of an activity (0-1, float as Java).
    pub fn share(&self, a: Activity) -> f32 {
        let sum = self.feed + self.rest + self.move_;
        match a {
            Activity::FEED => self.feed / sum,
            Activity::REST => self.rest / sum,
            Activity::MOVE => self.move_ / sum,
        }
    }

    /// The activity of a draw `r` in [0, 1).
    pub fn pick(&self, r: f32) -> Activity {
        let x = r * (self.feed + self.rest + self.move_);
        if x < self.feed {
            Activity::FEED
        } else if x < self.feed + self.rest {
            Activity::REST
        } else {
            Activity::MOVE
        }
    }

    /// The activity with the largest share (feed wins ties, then rest).
    pub fn main(&self) -> Activity {
        if self.feed >= self.rest && self.feed >= self.move_ {
            Activity::FEED
        } else if self.rest >= self.move_ {
            Activity::REST
        } else {
            Activity::MOVE
        }
    }
}

/// The profile of a species (`AnimalProfile`); see the Java record for the meaning of each field.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnimalProfile {
    /// The id of the entity type without the namespace (`roe_deer`).
    pub species: &'static str,
    pub width: f32,
    pub height: f32,
    pub summer_group: Range,
    pub winter_group: Range,
    pub winter_group_seasons: &'static [SubSeason],
    pub schedule: &'static [Period],
    pub winter_coat: &'static [SubSeason],
    pub young_seasons: &'static [SubSeason],
    pub young_chance: f32,
    /// Weight 0-1 of each habitat biome (missing = 0).
    pub habitats: &'static [(HabitatBiome, f32)],
    pub edge_weight: f32,
    /// Animals per hectare of forest.
    pub real_density: f32,
    pub generation_factor: f32,
    pub spawner_factor: f32,
    pub max_near_player: i32,
    pub flee_min: i32,
    pub flee_max: i32,
    pub home_range: i32,
    pub solo_share: f32,
    pub max_young: i32,
}

impl AnimalProfile {
    /// The checks of the Java record's constructor (an error names the first one that fails).
    pub fn validate(&self) -> Result<(), String> {
        if self.summer_group.min < 1 || self.winter_group.min < 1 {
            return Err("A group has at least one animal".into());
        }
        if self.summer_group.max < self.summer_group.min || self.winter_group.max < self.winter_group.min {
            return Err("Bad group range".into());
        }
        for &(b, w) in self.habitats {
            if !(0.0..=1.0).contains(&w) {
                return Err(format!("Weight of {} outside 0-1: {w}", b.name()));
            }
        }
        for p in self.schedule {
            let sum = p.feed + p.rest + p.move_;
            if p.from_tick < 0 || p.from_tick as i64 >= DAY || p.feed < 0.0 || p.rest < 0.0 || p.move_ < 0.0 || sum <= 0.0 {
                return Err(format!("Bad period from {}", p.from_tick));
            }
        }
        if self.schedule.windows(2).any(|w| w[1].from_tick <= w[0].from_tick) {
            return Err(format!("The schedule of {} is not in order", self.species));
        }
        if self.edge_weight < 0.0
            || self.edge_weight > 1.0
            || self.flee_min > self.flee_max
            || self.young_chance < 0.0
            || self.young_chance > 1.0
            || self.home_range <= 0
        {
            return Err(format!("Bad edge weight, flee distances, young chance or home range of {}", self.species));
        }
        if self.solo_share < 0.0 || self.solo_share >= 1.0 || self.max_young < 1 {
            return Err(format!("Bad solo share or young per mother of {}", self.species));
        }
        Ok(())
    }

    /// Weight of a habitat biome (0 when the species does not live there, or for a biome not of the mod).
    pub fn weight(&self, biome: Option<HabitatBiome>) -> f32 {
        biome.and_then(|b| self.habitats.iter().find(|(h, _)| *h == b).map(|&(_, w)| w)).unwrap_or(0.0)
    }

    /// The density of the spawn at generation (animals per block of forest of weight 1); the product is in floats as
    /// in Java.
    pub fn generation_density_per_block(&self) -> f64 {
        (self.real_density * self.generation_factor) as f64 / BLOCKS_PER_HECTARE
    }

    /// The target density of the fauna spawner (animals per block of forest of weight 1).
    pub fn spawner_density_per_block(&self) -> f64 {
        (self.real_density * self.spawner_factor) as f64 / BLOCKS_PER_HECTARE
    }

    pub fn winter_coat(&self, s: SubSeason) -> bool {
        self.winter_coat.contains(&s)
    }

    /// The mean number of animals of a group placed by the spawners: lone animals count one, the rest the mean of the
    /// range.
    pub fn mean_group_size(&self, group: Range) -> f64 {
        if self.solo_share <= 0.0 {
            group.mean()
        } else {
            self.solo_share as f64 + (1.0f32 - self.solo_share) as f64 * group.mean()
        }
    }

    pub fn winter_groups(&self, s: SubSeason) -> bool {
        self.winter_group_seasons.contains(&s)
    }

    /// The group size range of a sub-season.
    pub fn group(&self, s: SubSeason) -> Range {
        if self.winter_groups(s) { self.winter_group } else { self.summer_group }
    }

    /// Whether a summer group may be a mother with young in a sub-season.
    pub fn young(&self, s: SubSeason) -> bool {
        self.young_seasons.contains(&s) && !self.winter_groups(s)
    }

    /// The index of the period of the schedule at a time of day (ticks, any value: taken modulo a day).
    pub fn period_index(&self, day_time: i64) -> usize {
        period_index(self.schedule, day_time)
    }

    pub fn period(&self, day_time: i64) -> &'static Period {
        &self.schedule[self.period_index(day_time)]
    }

    /// The main activity at a time of day.
    pub fn activity(&self, day_time: i64) -> Activity {
        if self.schedule.is_empty() { Activity::MOVE } else { self.period(day_time).main() }
    }

    pub fn share(&self, a: Activity, day_time: i64) -> f32 {
        self.period(day_time).share(a)
    }
}

/// The index of the period of a schedule at a time of day (the last period wraps over midnight to the first).
pub fn period_index(schedule: &[Period], day_time: i64) -> usize {
    let t = day_time.rem_euclid(DAY) as i32;
    let mut index = schedule.len().saturating_sub(1);
    for (i, p) in schedule.iter().enumerate() {
        if p.from_tick <= t {
            index = i;
        }
    }
    index
}

// ------------------------------------------------------------------ the species

/// A species of the mod (`ModEntities`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Species {
    RoeDeer,
    WildBoar,
    RedSquirrel,
    EurasianJay,
}

/// `MobCategory` of an entity type.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub enum MobCategory {
    MONSTER,
    CREATURE,
    AMBIENT,
    AXOLOTLS,
    UNDERGROUND_WATER_CREATURE,
    WATER_CREATURE,
    WATER_AMBIENT,
    MISC,
}

/// The entity type of a species (`ModEntities.registerContent`): id, category, hitbox, tracking, spawn egg. None has a
/// loot table (C8: `noLootTable`), so none drops anything.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EntitySpec {
    /// `polishforests:<path>`.
    pub path: &'static str,
    pub category: MobCategory,
    pub width: f32,
    pub height: f32,
    pub eye_height: f32,
    pub client_tracking_range: i32,
    /// `updateInterval` (ticks between position updates), `None` for the default.
    pub update_interval: Option<i32>,
    /// The spawn egg item and the item it follows in the creative spawn egg tab.
    pub spawn_egg: &'static str,
    pub egg_after: &'static str,
    /// The fields the species adds to the saved entity data, in the order it writes them (the registry snapshot);
    /// every animal also saves `Wanderer` (`PolishAnimal.TAG_WANDERER`).
    pub saved_fields: &'static [&'static str],
    /// The bounding box of a young one is scaled by vanilla's baby scale (`AgeableMob`).
    pub baby_scale: f32,
}

/// The attributes of `X.createAttributes()` (on top of `Animal.createAnimalAttributes()`): the same for the young and
/// the grown animals (vanilla's young only scale).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Attributes {
    pub max_health: f64,
    pub movement_speed: f64,
    pub follow_range: f64,
    /// `SAFE_FALL_DISTANCE` (blocks), `None` for vanilla's default.
    pub safe_fall_distance: Option<f64>,
    /// `STEP_HEIGHT` (blocks), `None` for vanilla's default.
    pub step_height: Option<f64>,
    /// `FLYING_SPEED` (blocks per tick), `None` without.
    pub flying_speed: Option<f64>,
    /// No fall damage at all (the jay overrides `causeFallDamage`).
    pub no_fall_damage: bool,
}

impl Species {
    /// The order of the spawners (FA3: the boar after the roe deer, FA5 the squirrel, FA6 the jay last, so the draws of
    /// the earlier species stay as they were).
    pub const ALL: [Species; 4] = [Species::RoeDeer, Species::WildBoar, Species::RedSquirrel, Species::EurasianJay];

    pub fn profile(self) -> &'static AnimalProfile {
        match self {
            Species::RoeDeer => &ROE_DEER,
            Species::WildBoar => &WILD_BOAR,
            Species::RedSquirrel => &RED_SQUIRREL,
            Species::EurasianJay => &EURASIAN_JAY,
        }
    }

    /// The entity type id without the namespace.
    pub fn id(self) -> &'static str {
        self.profile().species
    }

    /// The species of an entity type id (`polishforests:<id>` or the bare id).
    pub fn by_id(id: &str) -> Option<Species> {
        let id = id.strip_prefix("polishforests:").unwrap_or(id);
        Species::ALL.into_iter().find(|s| s.id() == id)
    }

    pub fn entity(self) -> EntitySpec {
        match self {
            Species::RoeDeer => EntitySpec {
                path: "roe_deer",
                category: MobCategory::CREATURE,
                width: 0.7,
                height: 1.1,
                eye_height: 1.0,
                client_tracking_range: 10,
                update_interval: None,
                spawn_egg: "polishforests:roe_deer_spawn_egg",
                egg_after: "minecraft:ravager_spawn_egg",
                saved_fields: &["Buck", "WinterCoat"],
                baby_scale: 0.5,
            },
            Species::WildBoar => EntitySpec {
                path: "wild_boar",
                category: MobCategory::CREATURE,
                width: 0.9,
                height: 0.95,
                eye_height: 0.7,
                client_tracking_range: 10,
                update_interval: None,
                spawn_egg: "polishforests:wild_boar_spawn_egg",
                egg_after: "polishforests:roe_deer_spawn_egg",
                saved_fields: &["Male", "Seniority"],
                baby_scale: 0.5,
            },
            Species::RedSquirrel => EntitySpec {
                path: "red_squirrel",
                category: MobCategory::AMBIENT,
                width: 0.4,
                height: 0.45,
                eye_height: 0.35,
                client_tracking_range: 8,
                update_interval: Some(2),
                spawn_egg: "polishforests:red_squirrel_spawn_egg",
                egg_after: "polishforests:wild_boar_spawn_egg",
                saved_fields: &["Dark"],
                baby_scale: 0.5,
            },
            Species::EurasianJay => EntitySpec {
                path: "eurasian_jay",
                category: MobCategory::AMBIENT,
                width: 0.4,
                height: 0.3,
                eye_height: 0.25,
                client_tracking_range: 8,
                update_interval: Some(2),
                spawn_egg: "polishforests:eurasian_jay_spawn_egg",
                egg_after: "polishforests:red_squirrel_spawn_egg",
                saved_fields: &[],
                baby_scale: 0.5,
            },
        }
    }

    pub fn attributes(self) -> Attributes {
        match self {
            // Roe deer: about 25 kg, a light and fast runner; follow range = its largest flight distance.
            Species::RoeDeer => Attributes {
                max_health: 10.0,
                movement_speed: 0.25,
                follow_range: ROE_DEER.flee_max as f64,
                safe_fall_distance: None,
                step_height: None,
                flying_speed: None,
                no_fall_damage: false,
            },
            // Wild boar: 50-150 kg, strong and fast; no attack damage (C6).
            Species::WildBoar => Attributes {
                max_health: 20.0,
                movement_speed: 0.25,
                follow_range: WILD_BOAR.flee_max as f64,
                safe_fall_distance: None,
                step_height: None,
                flying_speed: None,
                no_fall_damage: false,
            },
            // Red squirrel: 250-350 g; falls of up to 40 blocks harmless, step height 1 (onto a lying log).
            Species::RedSquirrel => Attributes {
                max_health: 4.0,
                movement_speed: 0.3,
                follow_range: 16.0,
                safe_fall_distance: Some(super::squirrel::HARMLESS_FALL),
                step_height: Some(super::squirrel::STEP),
                flying_speed: None,
                no_fall_damage: false,
            },
            // Eurasian jay: 140-190 g; hops on the ground, flies under the crowns.
            Species::EurasianJay => Attributes {
                max_health: 5.0,
                movement_speed: 0.22,
                follow_range: 24.0,
                safe_fall_distance: None,
                step_height: None,
                flying_speed: Some(super::jay::CRUISE_SPEED),
                no_fall_damage: true,
            },
        }
    }

    /// Hitbox (width, height) of a grown animal or a young one (vanilla's baby scale).
    pub fn size(self, baby: bool) -> (f32, f32) {
        let e = self.entity();
        let f = if baby { e.baby_scale } else { 1.0 };
        (e.width * f, e.height * f)
    }

    /// Whether the species keeps off the leaves (`staysOffLeaves`: the ground animals; the squirrel and the jay may
    /// stand on them).
    pub fn stays_off_leaves(self) -> bool {
        matches!(self, Species::RoeDeer | Species::WildBoar)
    }
}

// ------------------------------------------------------------------ the profiles

/// `RoeDeer.PROFILE`: real density 0.085 per ha of forest, generation ×30, spawner ×45; groups 1-3, winter groups
/// (rudle) 2-6 XI-III; young V-VIII (chance 0.6, two per doe); flight 20-40 blocks; home range 48.
pub const ROE_DEER: AnimalProfile = AnimalProfile {
    species: "roe_deer",
    width: 0.7,
    height: 1.1,
    summer_group: Range::new(1, 3),
    winter_group: Range::new(2, 6),
    winter_group_seasons: &[LATE_AUTUMN, EARLY_WINTER, MID_WINTER, LATE_WINTER, EARLY_SPRING],
    schedule: &[
        Period::new(0, 0.70, 0.10, 0.20),      // 6:00 dawn and early morning: feeding
        Period::new(2_500, 0.15, 0.70, 0.15),  // 8:30 late morning: resting in a thicket
        Period::new(5_000, 0.35, 0.50, 0.15),  // 11:00 midday: a shorter feeding bout among the rest
        Period::new(7_000, 0.15, 0.70, 0.15),  // 13:00 afternoon: resting
        Period::new(11_000, 0.70, 0.10, 0.20), // 17:00 dusk and evening: feeding
        Period::new(14_500, 0.20, 0.65, 0.15), // 20:30 night: mostly resting, some feeding
        Period::new(22_000, 0.70, 0.10, 0.20), // 4:00 dawn: feeding
    ],
    winter_coat: &[MID_AUTUMN, LATE_AUTUMN, EARLY_WINTER, MID_WINTER, LATE_WINTER, EARLY_SPRING, MID_SPRING],
    young_seasons: &[LATE_SPRING, EARLY_SUMMER, MID_SUMMER, LATE_SUMMER],
    young_chance: 0.6,
    // Every forest 1, then the browser's preferences (RoeDeer.habitats).
    habitats: &[
        (DRY_PINE_FOREST, 0.6),
        (FRESH_PINE_FOREST, 0.8),
        (COASTAL_PINE_FOREST, 0.6),
        (MOIST_PINE_FOREST, 0.8),
        (BOG_WOODLAND, 0.3),
        (MIXED_PINE_FOREST, 0.9),
        (MIXED_FOREST, 1.0),
        (OAK_HORNBEAM_FOREST, 1.0),
        (LOWLAND_BEECH_FOREST, 0.6),
        (ALDER_CARR, 0.4),
        (ASH_ALDER_FOREST, 0.9),
        (WILLOW_POPLAR_FOREST, 0.9),
        (ELM_ASH_FOREST, 0.9),
        (UPLAND_FIR_FOREST, 0.5),
        (MONTANE_BEECH_FOREST, 0.5),
        (MONTANE_SPRUCE_FOREST, 0.35),
        (GRAY_ALDER_FOREST, 0.7),
        (DWARF_PINE_SCRUB, 0.15),
    ],
    edge_weight: 0.6,
    real_density: 0.085,
    generation_factor: 30.0,
    spawner_factor: 45.0,
    max_near_player: 8,
    flee_min: 20,
    flee_max: 40,
    home_range: 48,
    solo_share: 0.0,
    max_young: 2,
};

/// `WildBoar.PROFILE`: real density 0.03 per ha, generation ×34, spawner ×50; sounders of 3-8 all year, a quarter of the
/// spawned groups a lone male; young III-VII (chance 0.7, up to four per sow); flight 12-30 blocks; home range 64.
pub const WILD_BOAR: AnimalProfile = AnimalProfile {
    species: "wild_boar",
    width: 0.9,
    height: 0.95,
    summer_group: Range::new(3, 8),
    winter_group: Range::new(3, 8),
    winter_group_seasons: &[],
    schedule: &[
        Period::new(0, 0.30, 0.40, 0.30),      // 6:00 dawn: the last feeding, the way to the bed
        Period::new(2_000, 0.05, 0.90, 0.05),  // 8:00 day: resting in a thicket bed
        Period::new(11_500, 0.55, 0.10, 0.35), // 17:30 dusk: up, out to feed
        Period::new(14_000, 0.65, 0.10, 0.25), // 20:00 night: feeding and rooting
        Period::new(21_000, 0.55, 0.15, 0.30), // 3:00 before dawn: feeding, moving
    ],
    winter_coat: &[],
    young_seasons: &[EARLY_SPRING, MID_SPRING, LATE_SPRING, EARLY_SUMMER, MID_SUMMER],
    young_chance: 0.7,
    habitats: &[
        (OAK_HORNBEAM_FOREST, 1.0),
        (LOWLAND_BEECH_FOREST, 1.0),
        (MONTANE_BEECH_FOREST, 0.8),
        (UPLAND_FIR_FOREST, 0.6),
        (MIXED_FOREST, 0.9),
        (MIXED_PINE_FOREST, 0.7),
        (ALDER_CARR, 0.8),
        (ASH_ALDER_FOREST, 0.9),
        (ELM_ASH_FOREST, 0.9),
        (WILLOW_POPLAR_FOREST, 0.8),
        (GRAY_ALDER_FOREST, 0.5),
        (FRESH_PINE_FOREST, 0.3),
        (MOIST_PINE_FOREST, 0.4),
        (DRY_PINE_FOREST, 0.1),
        (COASTAL_PINE_FOREST, 0.15),
        (BOG_WOODLAND, 0.2),
        (MONTANE_SPRUCE_FOREST, 0.15),
    ],
    edge_weight: 0.4,
    real_density: 0.03,
    generation_factor: 34.0,
    spawner_factor: 50.0,
    max_near_player: 10,
    flee_min: 12,
    flee_max: 30,
    home_range: 64,
    solo_share: 0.25,
    max_young: 4,
};

/// `RedSquirrel.PROFILE`: real density 0.25 per ha, generation and spawner ×30; alone, no young; the summer day as
/// the profile's schedule (the short winter day in [`super::rhythm::schedule`]); flight 4-12 blocks; home range 40.
pub const RED_SQUIRREL: AnimalProfile = AnimalProfile {
    species: "red_squirrel",
    width: 0.4,
    height: 0.45,
    summer_group: Range::new(1, 1),
    winter_group: Range::new(1, 1),
    winter_group_seasons: &[],
    schedule: super::rhythm::SQUIRREL_SUMMER,
    winter_coat: &[MID_AUTUMN, LATE_AUTUMN, EARLY_WINTER, MID_WINTER, LATE_WINTER, EARLY_SPRING],
    young_seasons: &[],
    young_chance: 0.0,
    habitats: &[
        (MIXED_PINE_FOREST, 1.0),
        (MIXED_FOREST, 1.0),
        (MONTANE_SPRUCE_FOREST, 1.0),
        (FRESH_PINE_FOREST, 0.9),
        (UPLAND_FIR_FOREST, 0.8),
        (OAK_HORNBEAM_FOREST, 0.8),
        (LOWLAND_BEECH_FOREST, 0.7),
        (MONTANE_BEECH_FOREST, 0.7),
        (MOIST_PINE_FOREST, 0.7),
        (DRY_PINE_FOREST, 0.5),
        (COASTAL_PINE_FOREST, 0.5),
        (ELM_ASH_FOREST, 0.5),
        (ASH_ALDER_FOREST, 0.4),
        (BOG_WOODLAND, 0.3),
        (ALDER_CARR, 0.3),
        (WILLOW_POPLAR_FOREST, 0.3),
        (GRAY_ALDER_FOREST, 0.3),
    ],
    edge_weight: 0.0,
    real_density: 0.25,
    generation_factor: 30.0,
    spawner_factor: 30.0,
    max_near_player: 10,
    flee_min: 4,
    flee_max: 12,
    home_range: 40,
    solo_share: 0.0,
    max_young: 1,
};

/// `EurasianJay.PROFILE`: real density 0.3 per ha, generation and spawner ×30; a pair, 40% alone; no young; flight
/// 6-16 blocks; home range 48.
pub const EURASIAN_JAY: AnimalProfile = AnimalProfile {
    species: "eurasian_jay",
    width: 0.4,
    height: 0.3,
    summer_group: Range::new(2, 2),
    winter_group: Range::new(2, 2),
    winter_group_seasons: &[],
    schedule: super::rhythm::JAY_DAY,
    winter_coat: &[],
    young_seasons: &[],
    young_chance: 0.0,
    habitats: &[
        (OAK_HORNBEAM_FOREST, 1.0),
        (MIXED_FOREST, 0.9),
        (MIXED_PINE_FOREST, 0.9),
        (LOWLAND_BEECH_FOREST, 0.8),
        (ELM_ASH_FOREST, 0.8),
        (MONTANE_BEECH_FOREST, 0.7),
        (ASH_ALDER_FOREST, 0.6),
        (UPLAND_FIR_FOREST, 0.5),
        (WILLOW_POPLAR_FOREST, 0.5),
        (ALDER_CARR, 0.3),
        (GRAY_ALDER_FOREST, 0.3),
        (FRESH_PINE_FOREST, 0.3),
        (MOIST_PINE_FOREST, 0.3),
        (MONTANE_SPRUCE_FOREST, 0.2),
    ],
    edge_weight: 0.0,
    real_density: 0.3,
    generation_factor: 30.0,
    spawner_factor: 30.0,
    max_near_player: 10,
    flee_min: 6,
    flee_max: 16,
    home_range: 48,
    solo_share: 0.4,
    max_young: 1,
};
