//! The common frog (Java `entity/spawn/FrogSpawner`, `FrogSoundMixin`, the frog variant `polishforests:common_frog`).
//!
//! The common frog is a variant of the vanilla frog, chosen with priority 2 for every frog that appears in a biome of
//! `#polishforests:spawns_common_frog` ([`variant_for`]); it croaks with its own call ([`croak_sound`]) and otherwise
//! keeps vanilla's frog behaviour (its AI, tongue, tadpoles, the other sounds). The frog spawner adds frogs where the
//! biome lists have none: on land columns of the wet and fertile forests within [`WATER_REACH`] blocks of water
//! ([`weight`]), from March to October ([`active`]: they hibernate from November to February), [`DENSITY_PER_HA`]
//! per hectare of the weighted wet area within [`AREA_RADIUS`] blocks of a player, at most [`MAX_NEAR`] near one. Its
//! frogs carry the entity tag [`TAG`]: outside vanilla's mob counts, removed beyond [`DESPAWN`] blocks from every
//! player ([`frogs_to_remove`]) and dropped with an unloading chunk while anyone is on the server
//! ([`drops_on_unload`]).

use super::random::FaunaRandom;
use super::spawn::{place_box, stochastic_round};
use super::world::{surface, FaunaWorld};
use super::{SubSeason, Vec3};
use pf_core::habitat::HabitatBiome;
use pf_core::habitat::HabitatBiome::*;

pub const TAG: &str = "polishforests.forest_frog";
/// The frog variant of the mod (`data/polishforests/frog_variant/common_frog.json`).
pub const COMMON_FROG: &str = "polishforests:common_frog";
/// The sound of its croak (`ModSounds.COMMON_FROG_CROAK`).
pub const CROAK_SOUND: &str = "polishforests:entity.common_frog.croak";
pub const INTERVAL: i64 = 400;
pub const AREA_RADIUS: i32 = 48;
pub const AREA_STEP: i32 = 8;
pub const COUNT_RADIUS: f64 = 64.0;
pub const SPAWN_MIN: i32 = 16;
pub const SPAWN_MAX: i32 = 48;
pub const MAX_NEAR: i32 = 6;
pub const WATER_REACH: i32 = 6;
pub const DESPAWN: f64 = 128.0;
pub const DENSITY_PER_HA: f64 = 20.0;
/// Draws of a lattice column for one group.
pub const TRIES: i32 = 10;
/// The vanilla frog's hitbox.
pub const FROG_WIDTH: f32 = 0.5;
pub const FROG_HEIGHT: f32 = 0.5;

/// The biomes of `#polishforests:spawns_common_frog`: the forests of the mod and the wet zones.
pub const SPAWNS_COMMON_FROG: &[HabitatBiome] = &[
    DRY_PINE_FOREST,
    FRESH_PINE_FOREST,
    COASTAL_PINE_FOREST,
    MOIST_PINE_FOREST,
    BOG_WOODLAND,
    MIXED_PINE_FOREST,
    MIXED_FOREST,
    OAK_HORNBEAM_FOREST,
    LOWLAND_BEECH_FOREST,
    ALDER_CARR,
    ASH_ALDER_FOREST,
    WILLOW_POPLAR_FOREST,
    ELM_ASH_FOREST,
    UPLAND_FIR_FOREST,
    MONTANE_BEECH_FOREST,
    MONTANE_SPRUCE_FOREST,
    GRAY_ALDER_FOREST,
    DWARF_PINE_SCRUB,
    RAISED_BOG,
    FEN,
    REEDBED,
    WILLOW_SCRUB,
    WET_MEADOW,
    RIVER,
    STREAM,
    LAKE,
    DYSTROPHIC_LAKE,
    MOUNTAIN_TARN,
];

/// The frog variant of a frog appearing in a biome: the common frog in the biomes of [`SPAWNS_COMMON_FROG`] (priority 2
/// over vanilla's 0 and 1), else `None`: vanilla's own selection (temperate, warm, cold).
pub fn variant_for(biome: Option<HabitatBiome>) -> Option<&'static str> {
    biome.filter(|b| SPAWNS_COMMON_FROG.contains(b)).map(|_| COMMON_FROG)
}

/// `FrogSoundMixin`: the ambient sound of a frog of the variant, `None` for vanilla's.
pub fn croak_sound(variant: &str) -> Option<&'static str> {
    (variant == COMMON_FROG).then_some(CROAK_SOUND)
}

/// `FrogSpawner.habitatWeight`: the weight of a habitat for the frogs of the spawner (0 = none).
pub fn habitat_weight(b: Option<HabitatBiome>) -> f32 {
    match b {
        Some(ALDER_CARR | ASH_ALDER_FOREST) => 1.0,
        Some(WILLOW_POPLAR_FOREST | ELM_ASH_FOREST) => 0.8,
        Some(GRAY_ALDER_FOREST) => 0.6,
        Some(OAK_HORNBEAM_FOREST | BOG_WOODLAND) => 0.5,
        Some(MOIST_PINE_FOREST | MIXED_FOREST) => 0.3,
        Some(LOWLAND_BEECH_FOREST) => 0.2,
        _ => 0.0,
    }
}

/// Whether frogs are about in a sub-season (March to October).
pub fn active(sub: SubSeason) -> bool {
    sub.ordinal() <= SubSeason::MID_AUTUMN.ordinal()
}

/// Water at the surface of a column: the block under the top of `MOTION_BLOCKING_NO_LEAVES` holds a fluid.
fn water(w: &dyn FaunaWorld, x: i32, z: i32) -> bool {
    w.block(x, w.ground_y(x, z) - 1, z).has_fluid()
}

/// `FrogSpawner.nearWater`: water at the surface 2, 4 or 6 blocks away in the 8 directions (loaded chunks only).
pub fn near_water(w: &dyn FaunaWorld, x: i32, z: i32) -> bool {
    let mut r = 2;
    while r <= WATER_REACH {
        for dx in -1..=1 {
            for dz in -1..=1 {
                if (dx != 0 || dz != 0) && w.loaded(x + dx * r, z + dz * r) && water(w, x + dx * r, z + dz * r) {
                    return true;
                }
            }
        }
        r += 2;
    }
    false
}

/// `FrogSpawner.weight`: the habitat weight on a dry land column within [`WATER_REACH`] blocks of water, else 0.
pub fn weight(w: &dyn FaunaWorld, x: i32, z: i32) -> f32 {
    let v = habitat_weight(surface(w, x, z));
    if v > 0.0 && !water(w, x, z) && near_water(w, x, z) { v } else { 0.0 }
}

/// A column of the sample lattice with its weight above 0.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WetColumn {
    pub x: i32,
    pub z: i32,
    pub weight: f32,
}

/// `FrogSpawner.wetColumns`: the columns of weight above 0 on a lattice of [`AREA_STEP`] within [`AREA_RADIUS`] of a
/// column (loaded chunks only).
pub fn wet_columns(w: &dyn FaunaWorld, cx: i32, cz: i32) -> Vec<WetColumn> {
    let mut out = Vec::new();
    let mut dx = -AREA_RADIUS;
    while dx <= AREA_RADIUS {
        let mut dz = -AREA_RADIUS;
        while dz <= AREA_RADIUS {
            let (x, z) = (cx + dx, cz + dz);
            if dx * dx + dz * dz <= AREA_RADIUS * AREA_RADIUS && w.loaded(x, z) {
                let v = weight(w, x, z);
                if v > 0.0 {
                    out.push(WetColumn { x, z, weight: v });
                }
            }
            dz += AREA_STEP;
        }
        dx += AREA_STEP;
    }
    out
}

/// The weighted wet forest area of the lattice columns (square blocks).
pub fn area(wet: &[WetColumn]) -> f64 {
    wet.iter().map(|c| c.weight as f64).sum::<f64>() * (AREA_STEP * AREA_STEP) as f64
}

/// The target number of frogs near a player: [`DENSITY_PER_HA`] per hectare of the wet area, at most [`MAX_NEAR`].
pub fn target(wet: &[WetColumn]) -> f64 {
    (MAX_NEAR as f64).min(DENSITY_PER_HA / 10_000.0 * area(wet))
}

/// Whether the frog spawner runs in this tick (`floorMod(gameTime + 131, 400) == 0`; only in the world types of the
/// mod).
pub fn tick_due(game_time: i64) -> bool {
    (game_time + 131).rem_euclid(INTERVAL) == 0
}

/// A frog of the spawner as the removal sees it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrogSnapshot {
    pub pos: Vec3,
    /// Carries [`TAG`].
    pub tagged: bool,
    pub named: bool,
    /// `mayBeLeashed` (also a leash still pending after load).
    pub leashed: bool,
}

/// `FrogSpawner.farFromAll`: there is at least one player and every one is farther than [`DESPAWN`] blocks.
pub fn far_from_all(players: &[Vec3], frog: Vec3) -> bool {
    !players.is_empty() && players.iter().all(|p| p.distance_sqr(frog) > DESPAWN * DESPAWN)
}

/// `FrogSpawner.removeFar`: the indices of the frogs of the spawner (tagged, not named or leashed) farther than
/// [`DESPAWN`] blocks from every player of the level, spectators included; none with no player in the level.
pub fn frogs_to_remove(frogs: &[FrogSnapshot], players: &[Vec3]) -> Vec<usize> {
    frogs
        .iter()
        .enumerate()
        .filter(|(_, f)| f.tagged && !f.named && !f.leashed && far_from_all(players, f.pos))
        .map(|(i, _)| i)
        .collect()
}

/// `FrogSpawner.dropsOnUnload`: a frog of the spawner in an unloading chunk is dropped instead of saved, unless kept
/// (named, leashed, riding, ridden or persistent), while at least one player is on the server.
pub fn drops_on_unload(spawner_frog: bool, kept: bool, players_online: usize) -> bool {
    spawner_frog && !kept && players_online > 0
}

/// The entity side of the frog spawner.
pub trait FrogEnv {
    fn entity_ticking(&self, x: i32, y: i32, z: i32) -> bool;
    /// The loaded frogs carrying [`TAG`].
    fn tagged_frogs(&self) -> usize;
    /// `frogsNear`: the frogs of any variant within [`COUNT_RADIUS`] blocks (horizontal; 48 up and down).
    fn frogs_near(&self, at: Vec3) -> usize;
}

/// A frog to spawn (`EntityTypes.FROG`, `NATURAL`, tagged with [`TAG`]); its variant comes from the biome.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrogSpawn {
    pub at: Vec3,
    pub yaw: f32,
}

/// The spawning half of `FrogSpawner.tick`, after [`frogs_to_remove`] and its checks (the world type, `forest_fauna`
/// and `spawn_mobs`, [`active`]): `players` are the players that are not spectators, `r` the level's random.
pub fn spawn_round(w: &dyn FaunaWorld, env: &dyn FrogEnv, players: &[Vec3], r: &mut dyn FaunaRandom) -> Vec<FrogSpawn> {
    let mut out = Vec::new();
    let mut loaded = env.tagged_frogs();
    for &player in players {
        if loaded >= MAX_NEAR as usize * players.len() {
            break;
        }
        let wet = wet_columns(w, player.x.floor() as i32, player.z.floor() as i32);
        let t = target(&wet);
        let planned = out.iter().filter(|f: &&FrogSpawn| {
            let (dx, dz) = (f.at.x - player.x, f.at.z - player.z);
            (f.at.y - player.y).abs() <= 48.0 && dx * dx + dz * dz <= COUNT_RADIUS * COUNT_RADIUS
        });
        let want = stochastic_round(t, r) - (env.frogs_near(player) + planned.count()) as i32;
        if want <= 0 {
            continue;
        }
        let size = want.min(1 + r.next_int(3));
        let group = spawn_near(w, env, player, players, &wet, size, r);
        loaded += group.len();
        out.extend(group);
    }
    out
}

/// `FrogSpawner.spawnNear`: a group at a wet lattice column within [`SPAWN_MAX`] blocks of the player (not within
/// [`SPAWN_MIN`] of any player), drawn by weight, at most [`TRIES`] draws.
fn spawn_near(
    w: &dyn FaunaWorld,
    env: &dyn FrogEnv,
    player: Vec3,
    players: &[Vec3],
    wet: &[WetColumn],
    size: i32,
    r: &mut dyn FaunaRandom,
) -> Vec<FrogSpawn> {
    let mut places = Vec::new();
    let mut total = 0.0f64;
    for c in wet {
        let dx = player.x - c.x as f64 - 0.5;
        let dz = player.z - c.z as f64 - 0.5;
        if dx * dx + dz * dz <= (SPAWN_MAX * SPAWN_MAX) as f64 && !near_any(players, c.x, c.z) {
            places.push(*c);
            total += c.weight as f64;
        }
    }
    let mut i = 0;
    while i < TRIES && total > 0.0 {
        i += 1;
        let mut pick = r.next_double() * total;
        let mut c = *places.last().expect("a place");
        for q in &places {
            pick -= q.weight as f64;
            if pick < 0.0 {
                c = *q;
                break;
            }
        }
        if !env.entity_ticking(c.x, player.y.floor() as i32, c.z) {
            continue;
        }
        let mut group = Vec::new();
        for k in 0..size {
            let fx = if k == 0 { c.x } else { c.x + r.next_int(5) - 2 };
            let fz = if k == 0 { c.z } else { c.z + r.next_int(5) - 2 };
            let Some(at) = place_box(w, FROG_WIDTH, FROG_HEIGHT, fx, fz, true) else { continue };
            group.push(FrogSpawn { at, yaw: r.next_float() * 360.0 });
        }
        if !group.is_empty() {
            return group;
        }
    }
    Vec::new()
}

fn near_any(players: &[Vec3], x: i32, z: i32) -> bool {
    players.iter().any(|p| {
        let dx = p.x - x as f64 - 0.5;
        let dz = p.z - z as f64 - 0.5;
        dx * dx + dz * dz < (SPAWN_MIN * SPAWN_MIN) as f64
    })
}

// ------------------------------------------------------------------ the frogs of a running game (Horizon)

/// The name a common frog carries in Horizon. The game has the three frog variants of vanilla built in and reads no
/// `frog_variant` of a mod, so the variant is told by the mob's name, as the mod's animals are (`body::is_ours`: never
/// shown, kept in the save, sent to every client).
pub const MARK: &str = "polishforests:common_frog|";
/// The name of a common frog of the frog spawner (Java: the entity tag [`TAG`]).
pub const SPAWNER_MARK: &str = "polishforests:common_frog|s";
/// The atlas sprite of the variant's texture (`asset_id` of `frog_variant/common_frog.json`).
pub const TEXTURE: &str = "polishforests:entity/frog/common_frog";
/// `Mob.getAmbientSoundInterval` of the frog (the default).
pub const AMBIENT_INTERVAL: i32 = 80;

/// Whether a mob's name is a common frog's (`FrogSpawner.isCommonFrog`).
pub fn is_common(name: Option<&str>) -> bool {
    name.is_some_and(|n| n.starts_with(MARK))
}

/// Whether a mob's name is that of a frog of the frog spawner.
pub fn of_spawner(name: Option<&str>) -> bool {
    name == Some(SPAWNER_MARK)
}

/// `Mob.baseTick`'s ambient sound clock of a common frog, kept beside the game's own (which is held down, so that the
/// frog never makes vanilla's call): `own` is the frog's clock, `vanilla` the game's as it stands after a tick of the
/// frog ([`ticked`]), `roll` the frog's `nextInt(1000)`. A blow sets the game's clock back by the interval
/// (`playHurtSound`), and the own clock follows. True when the frog croaks now.
pub fn croak_due(own: &mut i32, vanilla: i32, roll: i32) -> bool {
    if vanilla < HELD_CLOCK {
        *own = vanilla;
    }
    let t = *own;
    *own += 1;
    if roll < t {
        *own = -AMBIENT_INTERVAL;
        return true;
    }
    false
}

/// The value the game's ambient clock of a common frog is set to after each tick: it counts one up before it is
/// compared, and nothing fires below 1.
pub const HELD_CLOCK: i32 = -1;

/// Whether the frog has ticked since its clock was held (the game counted it up, or a blow set it back): a frog
/// outside the entity ticking range keeps still and silent.
pub fn ticked(vanilla: i32) -> bool {
    vanilla != HELD_CLOCK
}

/// A loaded frog as the frog spawner sees it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrogBody {
    pub id: u32,
    pub pos: Vec3,
    /// Named [`SPAWNER_MARK`].
    pub spawner: bool,
    /// `mayBeLeashed` (also a leash still pending after load).
    pub leashed: bool,
}

/// A player of the level as the frog spawner sees it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrogPlayer {
    pub pos: Vec3,
    pub spectator: bool,
}

/// What a round of the frog spawner asks of the game.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FrogCommand {
    /// `discard()` of a frog of the spawner far from every player.
    Remove { id: u32 },
    Spawn(FrogSpawn),
}

/// The frog spawner of one world (`FrogSpawner.tick` with the level's random).
pub struct FrogLive {
    random: super::random::JavaRandom,
    forest_fauna: bool,
}

impl FrogLive {
    pub fn new(seed: i64) -> FrogLive {
        FrogLive { random: super::random::JavaRandom::new(seed ^ 0x6672_6F67_7370_6177), forest_fauna: true }
    }

    /// The config switches (`config/polishforests-common.toml`).
    pub fn set_options(&mut self, text: &str) {
        self.forest_fauna = super::super::customize::forest_fauna(text);
    }

    /// `FrogSpawner.tick` in a world of the mod at a game time of [`tick_due`]: the far frogs of the spawner go, then
    /// groups come near the players. `w` answers with the habitats of the world, `ticking` is
    /// `isPositionEntityTicking`, `frogs` are the loaded frogs of every variant.
    pub fn round(
        &mut self,
        w: &dyn FaunaWorld,
        ticking: &dyn Fn(i32, i32, i32) -> bool,
        players: &[FrogPlayer],
        frogs: &[FrogBody],
        sub: SubSeason,
        spawn_mobs: bool,
    ) -> Vec<FrogCommand> {
        if players.is_empty() {
            // Nobody in the level: nothing to measure against, so nothing is removed.
            return Vec::new();
        }
        let all: Vec<Vec3> = players.iter().map(|p| p.pos).collect();
        let snapshots: Vec<FrogSnapshot> =
            frogs.iter().map(|f| FrogSnapshot { pos: f.pos, tagged: f.spawner, named: false, leashed: f.leashed }).collect();
        let gone = frogs_to_remove(&snapshots, &all);
        let mut out: Vec<FrogCommand> = gone.iter().map(|&i| FrogCommand::Remove { id: frogs[i].id }).collect();
        let active_players: Vec<Vec3> = players.iter().filter(|p| !p.spectator).map(|p| p.pos).collect();
        if active_players.is_empty() || !super::spawn::spawning(self.forest_fauna, spawn_mobs) || !active(sub) {
            return out;
        }
        let left: Vec<FrogBody> = frogs.iter().enumerate().filter(|(i, _)| !gone.contains(i)).map(|(_, f)| *f).collect();
        let env = Loaded { ticking, frogs: &left };
        out.extend(spawn_round(w, &env, &active_players, &mut self.random).into_iter().map(FrogCommand::Spawn));
        out
    }
}

/// The loaded frogs as [`spawn_round`] counts them.
struct Loaded<'a> {
    ticking: &'a dyn Fn(i32, i32, i32) -> bool,
    frogs: &'a [FrogBody],
}

impl FrogEnv for Loaded<'_> {
    fn entity_ticking(&self, x: i32, y: i32, z: i32) -> bool {
        (self.ticking)(x, y, z)
    }
    fn tagged_frogs(&self) -> usize {
        self.frogs.iter().filter(|f| f.spawner).count()
    }
    fn frogs_near(&self, at: Vec3) -> usize {
        self.frogs
            .iter()
            .filter(|f| {
                let (dx, dz) = (f.pos.x - at.x, f.pos.z - at.z);
                (f.pos.y - at.y).abs() <= 48.0 && dx * dx + dz * dz <= COUNT_RADIUS * COUNT_RADIUS
            })
            .count()
    }
}
