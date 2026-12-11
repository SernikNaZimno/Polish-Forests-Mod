//! Where and when the animals of the mod appear (Java `entity/spawn/FaunaSpawner`, `FaunaRules`, and the despawn of
//! `PolishAnimal`). Two ways, both from the habitat of the column and the density of the species' profile, both off
//! when the game rule `polishforests:forest_fauna` or vanilla's `spawn_mobs` is off ([`spawning`]):
//!
//! 1. **At generation** ([`spawn_at_generation`]): after vanilla's own spawn of a chunk's last generation stage,
//!    groups whose expected number is the generation density times the weighted columns of the chunk, up to
//!    [`GENERATION_TRIES`] columns drawn per group, from the generation random of the seed and the chunk
//!    ([`generation_random`], salt [`GENERATION_SALT`]). These animals belong to their chunk and never despawn.
//! 2. **The fauna spawner** ([`spawner_round`], every [`INTERVAL`] ticks): around each player (not spectators) the
//!    target is the spawner density times the weighted forest area within [`AREA_RADIUS`] blocks, capped by the
//!    profile's own limit; when fewer animals of the species are within [`COUNT_RADIUS`] blocks, one group appears
//!    [`SPAWN_MIN`]-[`SPAWN_MAX`] blocks away (never closer than [`SPAWN_MIN`] to any player), on an entity-ticking
//!    chunk. These are wanderers: they despawn beyond [`DESPAWN_DISTANCE`] blocks ([`remove_when_far_away`]), and a
//!    limit of the level (`maxNearPlayer` times the players) stops their number from growing with exploration.
//!
//! The place of an animal ([`check`]): the top of `MOTION_BLOCKING_NO_LEAVES`, the ground in
//! `#polishforests:forest_animals_spawnable_on` (a snow layer or another thin block on it allowed), no fluid, raw
//! light at least [`MIN_LIGHT`], room for the hitbox. The animals of the mod are outside vanilla's mob counts
//! (`requiresCustomPersistence`), so vanilla's animals spawn as before.

use super::habitat::{column_weights, weight};
use super::profile::{AnimalProfile, Range, Species};
use super::random::{shuffle, FaunaRandom, JavaRandom, XoroshiroSource};
use super::world::{Aabb, Block, BlockKind, FaunaWorld};
use super::{SubSeason, Vec3};
use super::super::habitats::ChunkHabitats;
use super::super::random::mix_stafford13;
use pf_core::fdlibm;
use pf_core::jmath::floor_int;

/// Ticks between two rounds of the spawner.
pub const INTERVAL: i64 = 300;
/// Radius of the forest area of the target (blocks).
pub const AREA_RADIUS: i32 = 64;
/// Spacing of the lattice of the forest area (blocks).
pub const AREA_STEP: i32 = 8;
/// Radius within which the animals of a species near a player are counted (blocks; 64 up and down).
pub const COUNT_RADIUS: f64 = 80.0;
/// Distance range of a new group from the player (blocks).
pub const SPAWN_MIN: i32 = 24;
pub const SPAWN_MAX: i32 = 64;
/// Least raw brightness (daylight) of the place.
pub const MIN_LIGHT: i32 = 5;
/// Largest height of a block at the feet the animal stands on (a carpet, a snow layer).
pub const THIN_BLOCK: f64 = 0.9;
/// Spread of the members of a group around the first animal (blocks).
pub const GROUP_SPREAD: i32 = 4;
/// Salt of the draw of the spawn at generation.
pub const GENERATION_SALT: i64 = 0x5A4E_FA01_6E4E_5A17;
/// Places drawn by the spawner around a player for one group.
pub const TRIES: i32 = 8;
/// Columns drawn for one group at generation before it is given up.
pub const GENERATION_TRIES: i32 = 4;
/// Distance (blocks) beyond which a wanderer despawns (and closer than which no animal of the mod does).
pub const DESPAWN_DISTANCE: f64 = 128.0;

// ------------------------------------------------------------------ the game rules (FaunaRules)

/// The category of a game rule in the game's menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuleCategory {
    Spawning,
    Mobs,
}

/// A boolean game rule of the mod (saved in the world by its id).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GameRule {
    pub id: &'static str,
    pub default: bool,
    pub category: RuleCategory,
}

/// `polishforests:forest_fauna`: whether the animals of the mod (and the frogs of the frog spawner) appear. Animals
/// already in the world stay.
pub const FOREST_FAUNA: GameRule = GameRule { id: "polishforests:forest_fauna", default: true, category: RuleCategory::Spawning };
/// `polishforests:boar_rooting`: whether the wild boar roots up the ground and leaves mud at a wallow.
pub const BOAR_ROOTING: GameRule = GameRule { id: "polishforests:boar_rooting", default: true, category: RuleCategory::Mobs };

/// `FaunaRules.spawning`: new animals of the mod may appear (the own rule and vanilla's `spawn_mobs`).
pub fn spawning(forest_fauna: bool, spawn_mobs: bool) -> bool {
    forest_fauna && spawn_mobs
}

/// `FaunaRules.rooting`: the animals of the mod may change blocks (the own rule and vanilla's `mob_griefing`).
pub fn rooting(boar_rooting: bool, mob_griefing: bool) -> bool {
    boar_rooting && mob_griefing
}

// ------------------------------------------------------------------ the place

/// Why a place was refused (`FaunaSpawner.Reason`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum Reason {
    PLACED,
    NO_CHUNK,
    NEAR_PLAYER,
    HABITAT,
    GROUND,
    WATER,
    DARK,
    BLOCKED,
}

/// The verdict on a column: the reason ([`Reason::PLACED`] when valid), the feet height and the ground block.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Verdict {
    pub reason: Reason,
    pub feet: f64,
    pub ground: Option<Block>,
}

impl Verdict {
    fn of(reason: Reason, ground: Option<Block>) -> Verdict {
        Verdict { reason, feet: 0.0, ground }
    }
}

/// A block at the top of the column the animal stands on rather than in: a snow layer or a thin block with
/// collision.
fn thin_top(b: &Block) -> bool {
    b.kind == BlockKind::SnowLayer || b.collision_top.is_some_and(|t| t <= THIN_BLOCK)
}

fn ground_ok(b: &Block, frog: bool) -> bool {
    b.spawnable_on || frog && b.frogs_spawnable_on
}

/// `FaunaSpawner.check`: the verdict on a column for a hitbox of `width` × `height`; `frog` also allows the ground of
/// `#minecraft:frogs_spawnable_on` (the frog spawner).
pub fn check(w: &dyn FaunaWorld, width: f32, height: f32, x: i32, z: i32, frog: bool) -> Verdict {
    if !w.loaded(x, z) {
        return Verdict::of(Reason::NO_CHUNK, None);
    }
    let mut y = w.ground_y(x, z);
    let mut ground = w.block(x, y - 1, z);
    // A thin block with collision is the top of the heightmap: the animal stands on it, the block under it is the
    // ground.
    if !ground_ok(&ground, frog) && thin_top(&ground) {
        y -= 1;
        ground = w.block(x, y - 1, z);
    }
    if !ground_ok(&ground, frog) {
        return Verdict::of(if ground.has_fluid() { Reason::WATER } else { Reason::GROUND }, Some(ground));
    }
    let at = w.block(x, y, z);
    if ground.has_fluid() || at.has_fluid() {
        return Verdict::of(Reason::WATER, Some(ground));
    }
    let mut feet = y as f64;
    if let Some(top) = at.collision_top {
        if top > THIN_BLOCK {
            return Verdict::of(Reason::BLOCKED, Some(ground));
        }
        feet += top;
    }
    if w.raw_brightness(x, y, z) < MIN_LIGHT {
        return Verdict::of(Reason::DARK, Some(ground));
    }
    let b = Aabb::at_feet(Vec3::new(x as f64 + 0.5, feet, z as f64 + 0.5), width, height);
    if w.box_has_fluid(&b) {
        return Verdict::of(Reason::WATER, Some(ground));
    }
    if w.box_blocked(&b, false) {
        return Verdict::of(Reason::BLOCKED, Some(ground));
    }
    Verdict { reason: Reason::PLACED, feet, ground: Some(ground) }
}

/// `FaunaSpawner.place`/`placeUncounted`: the feet position of an animal of the species on the column, or `None`.
pub fn place(w: &dyn FaunaWorld, species: Species, x: i32, z: i32) -> Option<Vec3> {
    let e = species.entity();
    place_box(w, e.width, e.height, x, z, false)
}

/// [`place`] for any hitbox (the frog: 0.5 × 0.5 with its own ground).
pub fn place_box(w: &dyn FaunaWorld, width: f32, height: f32, x: i32, z: i32, frog: bool) -> Option<Vec3> {
    let v = check(w, width, height, x, z, frog);
    (v.reason == Reason::PLACED).then(|| Vec3::new(x as f64 + 0.5, v.feet, z as f64 + 0.5))
}

// ------------------------------------------------------------------ numbers

/// The integer part of a value plus one with the probability of its fraction (always one `nextDouble`).
pub fn stochastic_round(value: f64, r: &mut dyn FaunaRandom) -> i32 {
    let whole = value.floor();
    whole as i32 + if r.next_double() < value - whole { 1 } else { 0 }
}

/// Expected groups in a chunk: the generation density times the weighted columns over the mean group size.
pub fn expected_groups(profile: &AnimalProfile, group: Range, weighted_columns: f64) -> f64 {
    profile.generation_density_per_block() * weighted_columns / profile.mean_group_size(group)
}

/// `ChunkPos.pack`.
pub fn chunk_pack(x: i32, z: i32) -> i64 {
    (x as i64 & 0xFFFF_FFFF) | ((z as i64 & 0xFFFF_FFFF) << 32)
}

/// The random source of the spawn at generation of a chunk (`XoroshiroRandomSource` of the seed and the chunk with
/// [`GENERATION_SALT`]).
pub fn generation_random(seed: i64, chunk_x: i32, chunk_z: i32) -> XoroshiroSource {
    let lo = mix_stafford13(seed ^ GENERATION_SALT);
    let hi = mix_stafford13(chunk_pack(chunk_x, chunk_z) ^ GENERATION_SALT.wrapping_mul(31));
    XoroshiroSource::new(lo, hi)
}

/// `FaunaSpawner.pickColumn`: a column drawn with the probability of its weight (rejection, at most 32 draws), or
/// `None`; a column of weight 0 costs no float draw.
pub fn pick_column(weights: &[f32], r: &mut dyn FaunaRandom) -> Option<usize> {
    for _ in 0..32 {
        let c = r.next_int(weights.len() as i32) as usize;
        if weights[c] > 0.0 && r.next_float() < weights[c] {
            return Some(c);
        }
    }
    None
}

/// `FaunaSpawner.forestArea`: the weighted forest area around a column (square blocks), the column weights on a
/// lattice of [`AREA_STEP`] within [`AREA_RADIUS`] over the loaded chunks.
pub fn forest_area(w: &dyn FaunaWorld, profile: &AnimalProfile, cx: i32, cz: i32) -> f64 {
    let r = AREA_RADIUS;
    let mut sum = 0.0;
    let mut dx = -r;
    while dx <= r {
        let mut dz = -r;
        while dz <= r {
            if dx * dx + dz * dz <= r * r && w.loaded(cx + dx, cz + dz) {
                sum += weight(w, profile, cx + dx, cz + dz) as f64;
            }
            dz += AREA_STEP;
        }
        dx += AREA_STEP;
    }
    sum * (AREA_STEP * AREA_STEP) as f64
}

// ------------------------------------------------------------------ groups

/// The part an animal of a spawned group plays (`becomeSolitary`, `becomeHerdLeader`, `becomeMember`, a young one).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// A lone animal (`soloShare`: the wild boar male).
    Solitary,
    /// The first animal: the others follow it (the wild boar: the oldest sow).
    Leader,
    /// A grown member following the leader.
    Member,
    /// A young one (`setBaby(true)`) of the mother at this index of [`GroupPlan::members`], following the leader.
    Young { mother: usize },
}

/// One animal of a spawned group.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Member {
    /// The feet position (`snapTo`).
    pub at: Vec3,
    /// The yaw (degrees, drawn from the spawner's random).
    pub yaw: f32,
    pub role: Role,
    /// A mother of the group's young (`becomeMother`: the roe doe, the sow).
    pub mother: bool,
}

/// A spawned group: its animals in the order Java adds them; the first leads (`followLeader`).
#[derive(Clone, Debug, PartialEq)]
pub struct GroupPlan {
    pub members: Vec<Member>,
    pub solo: bool,
    /// A group of mothers with young.
    pub young: bool,
}

/// A group to spawn: the species, whether it comes from the generation (never despawns) or the spawner (wanderers,
/// `EntitySpawnReason.NATURAL`), and its animals.
#[derive(Clone, Debug, PartialEq)]
pub struct SpawnedGroup {
    pub species: Species,
    pub generation: bool,
    pub plan: GroupPlan,
}

/// `FaunaSpawner.spawnGroup`: a group of up to `size` animals, the first at `first`, the others on valid places within
/// [`GROUP_SPREAD`] blocks (clamped into `chunk` at generation). With the profile's `soloShare` it is one lone
/// animal; in the sub-seasons of the young a group of at least two is with the profile's chance one or more mothers
/// with young (one mother per `maxYoung` young, rounded up; the young shared out among the mothers in turn).
pub fn spawn_group(
    w: &dyn FaunaWorld,
    species: Species,
    first: Vec3,
    size: i32,
    sub: SubSeason,
    r: &mut dyn FaunaRandom,
    chunk: Option<[i32; 2]>,
) -> GroupPlan {
    let profile = species.profile();
    // The draw of a lone animal only for a species that has them (the roe deer's sequence stays that of FA2).
    let solo = profile.solo_share > 0.0 && r.next_float() < profile.solo_share;
    let size = if solo { 1 } else { size };
    let young = size >= 2 && profile.young(sub) && r.next_float() < profile.young_chance;
    let adults = if young { ((size + profile.max_young) / (1 + profile.max_young)).max(1) } else { size };
    let mut members: Vec<Member> = Vec::new();
    let mut mothers: Vec<usize> = Vec::new();
    let mut young_placed = 0usize;
    for i in 0..size {
        let mut at = Some(first);
        if i > 0 {
            at = None;
            let mut t = 0;
            while t < 4 && at.is_none() {
                let mut x = floor_int(first.x) + r.next_int(2 * GROUP_SPREAD + 1) - GROUP_SPREAD;
                let mut z = floor_int(first.z) + r.next_int(2 * GROUP_SPREAD + 1) - GROUP_SPREAD;
                if let Some([cx, cz]) = chunk {
                    x = x.clamp(cx << 4, (cx << 4) + 15);
                    z = z.clamp(cz << 4, (cz << 4) + 15);
                }
                at = place(w, species, x, z);
                t += 1;
            }
        }
        let Some(at) = at else { continue };
        let yaw = r.next_float() * 360.0;
        let index = members.len();
        let (role, mother) = if index == 0 {
            (if solo { Role::Solitary } else { Role::Leader }, young)
        } else if young && i >= adults {
            let m = mothers[young_placed % mothers.len()];
            young_placed += 1;
            (Role::Young { mother: m }, false)
        } else {
            (Role::Member, young)
        };
        if mother {
            mothers.push(index);
        }
        members.push(Member { at, yaw, role, mother });
    }
    GroupPlan { members, solo, young }
}

// ------------------------------------------------------------------ spawn at generation

/// `FaunaSpawner.spawnAtGeneration`: the groups of one chunk at its last generation stage, after vanilla's spawn (see
/// the module comment). `w` reads the generation region; nothing when `spawning` ([`spawning`]) is off.
pub fn spawn_at_generation(w: &dyn FaunaWorld, h: &ChunkHabitats, seed: i64, sub: SubSeason, spawning: bool) -> Vec<SpawnedGroup> {
    let mut out = Vec::new();
    if !spawning {
        return out;
    }
    let mut r = generation_random(seed, h.chunk_x, h.chunk_z);
    for species in Species::ALL {
        let profile = species.profile();
        let weights = column_weights(h, profile);
        let sum: f64 = weights.iter().map(|&v| v as f64).sum();
        let group = profile.group(sub);
        let groups = stochastic_round(expected_groups(profile, group, sum), &mut r);
        for _ in 0..groups {
            let mut at = None;
            let mut t = 0;
            while t < GENERATION_TRIES && at.is_none() {
                if let Some(c) = pick_column(&weights, &mut r) {
                    at = place(w, species, h.min_x() + (c >> 4) as i32, h.min_z() + (c & 15) as i32);
                }
                t += 1;
            }
            let Some(at) = at else { continue };
            let size = group.sample(&mut r);
            let plan = spawn_group(w, species, at, size, sub, &mut r, Some([h.chunk_x, h.chunk_z]));
            if !plan.members.is_empty() {
                out.push(SpawnedGroup { species, generation: true, plan });
            }
        }
    }
    out
}

// ------------------------------------------------------------------ the fauna spawner

/// Whether the spawner runs in this tick (`floorMod(gameTime + 7, 300) == 0`; only in the world types of the mod).
pub fn spawner_due(game_time: i64) -> bool {
    (game_time + 7).rem_euclid(INTERVAL) == 0
}

/// The entity side of the spawner, answered by the game.
pub trait SpawnerEnv {
    /// `isPositionEntityTicking`.
    fn entity_ticking(&self, x: i32, y: i32, z: i32) -> bool;
    /// The loaded animals of the species that can despawn (wanderers; the level's limit counts them).
    fn wanderers(&self, species: Species) -> usize;
    /// `FaunaSpawner.near`: the animals of the species within a horizontal radius of a point (64 blocks up and down).
    fn count_near(&self, species: Species, at: Vec3, radius: f64) -> usize;
}

/// The animals of a species planned in this round within a horizontal radius (64 up and down) of a point: the spawned
/// animals of Java are in the level at once and counted by the next players.
fn planned_near(planned: &[SpawnedGroup], species: Species, at: Vec3, radius: f64) -> usize {
    planned
        .iter()
        .filter(|g| g.species == species)
        .flat_map(|g| g.plan.members.iter())
        .filter(|m| {
            let (dx, dz) = (m.at.x - at.x, m.at.z - at.z);
            (m.at.y - at.y).abs() <= 64.0 && dx * dx + dz * dz <= radius * radius
        })
        .count()
}

/// One round of the fauna spawner (`FaunaSpawner.tick` after its checks): `players` are the positions of the players
/// that are not spectators, in the level's order; `r` is the level's random. The returned groups are wanderers.
pub fn spawner_round(
    w: &dyn FaunaWorld,
    env: &dyn SpawnerEnv,
    players: &[Vec3],
    sub: SubSeason,
    r: &mut dyn FaunaRandom,
) -> Vec<SpawnedGroup> {
    let mut out = Vec::new();
    if players.is_empty() {
        return out;
    }
    for species in Species::ALL {
        spawn_around(w, env, species, players, sub, r, &mut out);
    }
    out
}

fn spawn_around(
    w: &dyn FaunaWorld,
    env: &dyn SpawnerEnv,
    species: Species,
    players: &[Vec3],
    sub: SubSeason,
    r: &mut dyn FaunaRandom,
    out: &mut Vec<SpawnedGroup>,
) {
    let profile = species.profile();
    let mut loaded = env.wanderers(species);
    let cap = profile.max_near_player as usize * players.len();
    let mut order: Vec<usize> = (0..players.len()).collect();
    shuffle(&mut order, &mut JavaRandom::new(r.next_long()));
    for p in order {
        if loaded >= cap {
            return;
        }
        let at = players[p];
        let area = forest_area(w, profile, floor_int(at.x), floor_int(at.z));
        let target = (profile.max_near_player as f64).min(profile.spawner_density_per_block() * area);
        let near = env.count_near(species, at, COUNT_RADIUS) + planned_near(out, species, at, COUNT_RADIUS);
        let want = stochastic_round(target, r) - near as i32;
        if want <= 0 {
            continue;
        }
        let Some(spot) = spot(w, env, species, at, players, r) else { continue };
        let group = profile.group(sub);
        let size = group.min.max(want.min(group.sample(r)));
        let plan = spawn_group(w, species, spot, size, sub, r, None);
        if !plan.members.is_empty() {
            loaded += plan.members.len();
            out.push(SpawnedGroup { species, generation: false, plan });
        }
    }
}

/// `FaunaSpawner.spot`: a place [`SPAWN_MIN`]-[`SPAWN_MAX`] blocks from the player on an entity-ticking chunk, not
/// near any player, accepted with the probability of the column's weight, valid for the species ([`TRIES`] draws).
fn spot(w: &dyn FaunaWorld, env: &dyn SpawnerEnv, species: Species, player: Vec3, players: &[Vec3], r: &mut dyn FaunaRandom) -> Option<Vec3> {
    for _ in 0..TRIES {
        let angle = r.next_double() * std::f64::consts::PI * 2.0;
        let d = SPAWN_MIN as f64 + r.next_double() * (SPAWN_MAX - SPAWN_MIN) as f64;
        let x = floor_int(player.x + fdlibm::cos(angle) * d);
        let z = floor_int(player.z + fdlibm::sin(angle) * d);
        if !env.entity_ticking(x, floor_int(player.y), z) {
            continue;
        }
        if near_player(players, x as f64 + 0.5, z as f64 + 0.5) {
            continue;
        }
        if r.next_float() >= weight(w, species.profile(), x, z) {
            continue;
        }
        if let Some(at) = place(w, species, x, z) {
            return Some(at);
        }
    }
    None
}

/// Whether a point is closer than [`SPAWN_MIN`] blocks (horizontal) to any player.
pub fn near_player(players: &[Vec3], x: f64, z: f64) -> bool {
    let m = (SPAWN_MIN * SPAWN_MIN) as f64;
    players.iter().any(|p| (p.x - x) * (p.x - x) + (p.z - z) * (p.z - z) < m)
}

// ------------------------------------------------------------------ despawn

/// `PolishAnimal.removeWhenFarAway`: only a wanderer (an animal of the fauna spawner), only beyond
/// [`DESPAWN_DISTANCE`] blocks from the nearest player, and only without a name, a leash or `persistenceRequired`.
/// Every other animal of the mod never despawns (vanilla's random despawn is left out).
pub fn remove_when_far_away(wanderer: bool, dist_sqr: f64, named: bool, leashed: bool, persistence_required: bool) -> bool {
    wanderer && dist_sqr > DESPAWN_DISTANCE * DESPAWN_DISTANCE && !named && !leashed && !persistence_required
}
