//! Flight from players and alarms (Java `entity/base/FleeFromPlayers`, `PolishAnimal.fleeDistance`/`nearestThreat`,
//! the `watchful` checks of `RoeDeer` and `WildBoar`).
//!
//! When a player is closer than the animal's flight distance ([`flee_distance`]: the profile's `fleeMin` for a sneaking
//! player, `fleeMax` for a sprinting one, the middle for a walking one) the animal runs away from it, re-aiming every
//! second, until it is `beyond` blocks further than that distance or [`MAX_TICKS`] have passed; also from the source
//! of an alarm heard at the flight intensity, for [`ALARM_TICKS`]. The distance alone decides, without a line of sight
//! (a deer hears and smells a walking person through the undergrowth). A player within the flight distance plus
//! [`FleeParams::alert_beyond`] makes a ground animal stand and watch ([`watchful`]).
//!
//! Where it runs to is vanilla's `RandomPos` (`LandRandomPos.getPosAway`, `DefaultRandomPos`) over the fauna's world
//! queries ([`leg_targets`]; [`panic_target`] for SmartBrainLib's `Panic` of a hurt animal); the game side checks which
//! of the places a path reaches.

use super::alarm::AnimalAlarm;
use super::profile::{AnimalProfile, Species};
use super::random::FaunaRandom;
use super::world::{Block, BlockKind, FaunaWorld, Fluid};
use super::Vec3;

/// Longest flight before the animal stops to look back (ticks).
pub const MAX_TICKS: i64 = 200;
/// Ticks of a flight from an alarm.
pub const ALARM_TICKS: i64 = 100;
/// Length of one leg of the flight (blocks; `LandRandomPos.getPosAway(animal, 16, 7, from)` in the game).
pub const LEG: i32 = 16;
/// Places drawn for one leg until one has a path that reaches it.
pub const LEG_TRIES: i32 = 3;
/// Ticks a flight marks the animal fleeing at each re-aim (`markFleeing(40, warns)`).
pub const FLEE_MARK: i64 = 40;

/// A player as the fauna sees it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Player {
    pub entity_id: i32,
    pub pos: Vec3,
    pub alive: bool,
    pub spectator: bool,
    /// `isShiftKeyDown`.
    pub sneaking: bool,
    pub sprinting: bool,
    pub invisible: bool,
    /// `getArmorCoverPercentage` (0-1).
    pub armor_cover: f32,
}

/// The flight parameters of a species (the arguments of its `FleeFromPlayers`, `Panic`, `LeaveWater` and the
/// `ALERT_BEYOND` of its `playerNear`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FleeParams {
    /// Speed modifier of the flight's walk target.
    pub speed: f32,
    /// How far beyond its flight distance it runs (blocks).
    pub beyond: f32,
    /// How far beyond the flight distance a player makes it stop and watch (blocks; 0: it does not watch).
    pub alert_beyond: f32,
    /// Speed modifier of the panic when hurt (`markFleeing(100)` at its start).
    pub panic_speed: f32,
    /// Speed modifier of the walk out of water.
    pub leave_water_speed: f32,
}

pub fn params(species: Species) -> FleeParams {
    match species {
        Species::RoeDeer => FleeParams { speed: 2.4, beyond: 16.0, alert_beyond: 10.0, panic_speed: 2.4, leave_water_speed: 1.2 },
        Species::WildBoar => FleeParams { speed: 2.3, beyond: 16.0, alert_beyond: 8.0, panic_speed: 2.2, leave_water_speed: 1.2 },
        // The squirrel and the jay flee in their own minds (to a trunk, to a perch), no SmartBrainLib flight.
        Species::RedSquirrel => FleeParams { speed: 2.0, beyond: 0.0, alert_beyond: 0.0, panic_speed: 0.0, leave_water_speed: 1.4 },
        Species::EurasianJay => FleeParams { speed: 1.0, beyond: 0.0, alert_beyond: 0.0, panic_speed: 0.0, leave_water_speed: 1.4 },
    }
}

/// `PolishAnimal.fleeDistance`: `fleeMin` for a sneaking player, `fleeMax` for a sprinting one, the middle for a
/// walking one; 0 for a spectator (a creative player is still a threat); an invisible player counts only from very
/// close (times 0.7 times its armor cover, at least 0.1). Floats as Java.
pub fn flee_distance(profile: &AnimalProfile, p: &Player) -> f32 {
    if p.spectator {
        return 0.0;
    }
    let d = if p.sneaking {
        profile.flee_min as f32
    } else if p.sprinting {
        profile.flee_max as f32
    } else {
        (profile.flee_min + profile.flee_max) as f32 / 2.0
    };
    if p.invisible { d * 0.7 * p.armor_cover.max(0.1) } else { d }
}

/// `PolishAnimal.nearestThreat`: the index of the nearest player (alive, not a spectator) closer than its flight
/// distance (`flee` gives it, so a species may change it: the sow that holds her ground), or `None`.
pub fn nearest_threat(pos: Vec3, players: &[Player], flee: &dyn Fn(&Player) -> f32) -> Option<usize> {
    let mut best = None;
    let mut best_dist = f64::MAX;
    for (i, p) in players.iter().enumerate() {
        if p.spectator || !p.alive {
            continue;
        }
        let d = pos.entity_distance(p.pos);
        if d < flee(p) && (d as f64) < best_dist {
            best = Some(i);
            best_dist = d as f64;
        }
    }
    best
}

/// `playerNear` of the roe deer and the wild boar: a player (alive, not a spectator) within the flight distance plus
/// `alert_beyond`, while the animal is not fleeing (nor warning: `busy`).
pub fn player_near(pos: Vec3, players: &[Player], flee: &dyn Fn(&Player) -> f32, alert_beyond: f32, busy: bool) -> bool {
    !busy && players.iter().any(|p| !p.spectator && p.alive && pos.entity_distance(p.pos) < flee(p) + alert_beyond)
}

/// `watchful`: it stands and watches after a weaker alarm or with a player near (the `Idle` of 30-69 ticks with the
/// action `ALERT`, before the daily routine).
pub fn watchful(alarm: &AnimalAlarm, now: i64, player_near: bool) -> bool {
    alarm.is_alerted(now) || player_near
}

/// What an animal flees from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FleeFrom {
    /// The player at this index of the snapshot.
    Player(usize),
    /// The source of an alarm.
    Alarm(Vec3),
}

/// The start of a flight (`FleeFromPlayers.start`): what it flees from, whether the flight warns (bark, snort), and
/// for an alarm the game time until which it runs (the alarm is then cleared: [`AnimalAlarm::clear_alarm`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FleeStart {
    pub from: FleeFrom,
    pub warns: bool,
    pub alarm_until: Option<i64>,
}

/// `FleeFromPlayers.checkExtraStartConditions` and `start`: only an animal that flees on its own (`fleesAlone`); a
/// threat first ([`nearest_threat`]), else an alarm it flees from. A flight from a player always warns; a flight from
/// an alarm warns unless the alarm was another animal's warning.
pub fn flee_start(flees_alone: bool, threat: Option<usize>, alarm: &AnimalAlarm, now: i64) -> Option<FleeStart> {
    if !flees_alone {
        return None;
    }
    if let Some(i) = threat {
        return Some(FleeStart { from: FleeFrom::Player(i), warns: true, alarm_until: None });
    }
    alarm.alarm_source(now).map(|s| FleeStart { from: FleeFrom::Alarm(s), warns: !alarm.alarm_from_bark, alarm_until: Some(now + ALARM_TICKS) })
}

/// `FleeFromPlayers.shouldKeepRunning`: a flight from an alarm runs its time; a flight from a player while the player
/// (alive, not a spectator, in the level) is closer than its flight distance plus `beyond`. `player` is the threat's
/// current snapshot (`None` when it left the level or was removed); the behaviour also ends after [`MAX_TICKS`].
pub fn flee_keep_running(
    flees_alone: bool,
    start: &FleeStart,
    now: i64,
    pos: Vec3,
    player: Option<&Player>,
    flee_distance: f32,
    beyond: f32,
) -> bool {
    if !flees_alone {
        return false;
    }
    if let Some(until) = start.alarm_until {
        return now < until;
    }
    player.is_some_and(|p| p.alive && !p.spectator && pos.entity_distance(p.pos) < flee_distance + beyond)
}

/// `FleeFromPlayers.tick`: whether the flight takes a new leg now (no path in progress, or every 20 ticks of the
/// animal's age); each new leg marks it fleeing for [`FLEE_MARK`] ticks with the flight's `warns`.
pub fn reaim(path_in_progress: bool, tick_count: i32) -> bool {
    !path_in_progress || tick_count % 20 == 0
}

// ------------------------------------------------------------------ where a flight runs to

/// Places drawn for one random position (`RandomPos.generateRandomPos`).
pub const POS_TRIES: i32 = 10;
/// The reach of a panic's random position (SmartBrainLib `Panic`: 5 blocks sideways, 4 up and down).
pub const PANIC_H: i32 = 5;
pub const PANIC_V: i32 = 4;

/// `BlockState.isSolidRender` as the world queries give it: a full block with a sturdy top that is no leaf.
fn solid_render(b: &Block) -> bool {
    !b.leaves && b.sturdy_top && b.collision_top.is_some_and(|t| t >= 1.0)
}

/// `GoalUtils.isNotStable` of the ground navigation, negated: the block below is solid (and the column loaded).
fn stable(w: &dyn FaunaWorld, p: [i32; 3]) -> bool {
    w.loaded(p[0], p[2]) && solid_render(&w.block(p[0], p[1] - 1, p[2]))
}

/// `GoalUtils.hasMalus` for a ground animal of the mod (the malus of water is -1): the path type at the place is not
/// free: a fluid, leaves or a block with collision; or walkable ground with water next to it (`WATER_BORDER`). The
/// dangers vanilla also reads from the neighbours (fire, cactus, a berry bush) are not among the world queries.
fn has_malus(w: &dyn FaunaWorld, p: [i32; 3]) -> bool {
    let at = w.block(p[0], p[1], p[2]);
    if at.has_fluid() || at.leaves || at.collision_top.is_some() {
        return true;
    }
    let below = w.block(p[0], p[1] - 1, p[2]);
    if below.has_fluid() || below.collision_top.is_none() {
        // `OPEN`: nothing to stand on, no malus (such a place is not stable anyway).
        return false;
    }
    for dx in -1..=1 {
        for dz in -1..=1 {
            if dx == 0 && dz == 0 {
                continue;
            }
            for dy in -1..=1 {
                if w.block(p[0] + dx, p[1] + dy, p[2] + dz).fluid == Fluid::Water {
                    return true;
                }
            }
        }
    }
    false
}

/// `Animal.getWalkTargetValue`: 10 on a grass block, else from the light (`getPathfindingCostFromLightLevels`; the
/// raw brightness of [`FaunaWorld::raw_brightness`], without the night's darkening).
fn walk_value(w: &dyn FaunaWorld, p: [i32; 3]) -> f32 {
    if w.block(p[0], p[1] - 1, p[2]).kind == BlockKind::GrassBlock {
        return 10.0;
    }
    let f = w.raw_brightness(p[0], p[1], p[2]) as f32 / 15.0;
    f / (4.0 - 3.0 * f) - 0.5
}

/// `RandomPos.generateRandomDirection`: a step within `h` blocks sideways and `v` up or down.
fn random_direction(r: &mut dyn FaunaRandom, h: i32, v: i32) -> [i32; 3] {
    let x = r.next_int(2 * h + 1) - h;
    let y = r.next_int(2 * v + 1) - v;
    let z = r.next_int(2 * h + 1) - h;
    [x, y, z]
}

/// `RandomPos.generateRandomDirectionWithinRadians(random, 0, h, v, 0, dir.x, dir.z, PI / 2)`: a step in the half
/// plane of `dir`, or `None` when it falls outside the square of `h` (Java's `Mth.atan2` is a table; here the exact
/// arc tangent).
fn random_direction_within(r: &mut dyn FaunaRandom, h: i32, v: i32, dir: Vec3) -> Option<[i32; 3]> {
    let y_rot = dir.z.atan2(dir.x) - f64::from(std::f32::consts::FRAC_PI_2);
    let angle = y_rot + f64::from(2.0 * r.next_float() - 1.0) * std::f64::consts::FRAC_PI_2;
    let dist = r.next_double().sqrt() * f64::from(std::f32::consts::SQRT_2) * f64::from(h);
    let x = -dist * angle.sin();
    let z = dist * angle.cos();
    if x.abs() > f64::from(h) || z.abs() > f64::from(h) {
        return None;
    }
    let y = r.next_int(2 * v + 1) - v;
    Some([x.floor() as i32, y, z.floor() as i32])
}

/// `RandomPos.generateRandomPosTowardDirection` of an animal without a home restriction: the block of the step from
/// its position.
fn toward(pos: Vec3, d: [i32; 3]) -> [i32; 3] {
    Vec3::new(f64::from(d[0]) + pos.x, f64::from(d[1]) + pos.y, f64::from(d[2]) + pos.z).block()
}

/// `RandomPos.generateRandomPos`: the place of the highest walk value among [`POS_TRIES`] draws (the first of equals).
fn best_of(w: &dyn FaunaWorld, draw: &mut dyn FnMut() -> Option<[i32; 3]>) -> Option<Vec3> {
    let mut best = None;
    let mut best_value = f64::NEG_INFINITY;
    for _ in 0..POS_TRIES {
        if let Some(p) = draw() {
            let value = f64::from(walk_value(w, p));
            if value > best_value {
                best_value = value;
                best = Some(p);
            }
        }
    }
    best.map(|p| Vec3::bottom_center(p[0], p[1], p[2]))
}

/// `DefaultRandomPos.generateRandomPosTowardDirection`: the place of a step if it is stable and free.
fn default_place(w: &dyn FaunaWorld, pos: Vec3, d: [i32; 3]) -> Option<[i32; 3]> {
    let p = toward(pos, d);
    (stable(w, p) && !has_malus(w, p)).then_some(p)
}

/// `DefaultRandomPos.getPos(animal, h, v)`: a random place to stand within `h` blocks sideways and `v` up or down.
pub fn default_pos(w: &dyn FaunaWorld, pos: Vec3, h: i32, v: i32, r: &mut dyn FaunaRandom) -> Option<Vec3> {
    best_of(w, &mut || {
        let d = random_direction(r, h, v);
        default_place(w, pos, d)
    })
}

/// `DefaultRandomPos.getPosAway(animal, h, v, from)`: a random place to stand in the half plane away from `from`.
pub fn default_pos_away(w: &dyn FaunaWorld, pos: Vec3, h: i32, v: i32, from: Vec3, r: &mut dyn FaunaRandom) -> Option<Vec3> {
    let dir = pos.sub(from);
    best_of(w, &mut || {
        let d = random_direction_within(r, h, v, dir)?;
        default_place(w, pos, d)
    })
}

/// `LandRandomPos.getPosAway(animal, h, v, from)`: as [`default_pos_away`], but a place inside the ground is moved up
/// out of it (`moveUpOutOfSolid`), and it is never water.
pub fn land_pos_away(w: &dyn FaunaWorld, pos: Vec3, h: i32, v: i32, from: Vec3, r: &mut dyn FaunaRandom) -> Option<Vec3> {
    let dir = pos.sub(from);
    best_of(w, &mut || {
        let d = random_direction_within(r, h, v, dir)?;
        let mut p = toward(pos, d);
        if !stable(w, p) {
            return None;
        }
        // The level's height bounds the climb in the game; an unloaded or empty column ends it here.
        let mut up = 0;
        while up < 512 && w.block(p[0], p[1], p[2]).collision_top.is_some() {
            p[1] += 1;
            up += 1;
        }
        (w.block(p[0], p[1], p[2]).fluid != Fluid::Water && !has_malus(w, p)).then_some(p)
    })
}

/// `FleeFromPlayers.legTarget` without its path check: up to [`LEG_TRIES`] places away from `from`
/// ([`land_pos_away`] with [`LEG`] blocks, 7 up and down), or when none was found the one of [`default_pos_away`].
/// The game side walks to the first of them that a path reaches, else to the first (Java draws the next one only
/// when the path to the last one does not reach it).
pub fn leg_targets(w: &dyn FaunaWorld, pos: Vec3, from: Vec3, r: &mut dyn FaunaRandom) -> Vec<Vec3> {
    let mut out = Vec::new();
    for _ in 0..LEG_TRIES {
        if let Some(p) = land_pos_away(w, pos, LEG, 7, from, r) {
            if !out.contains(&p) {
                out.push(p);
            }
        }
    }
    if out.is_empty() {
        out.extend(default_pos_away(w, pos, LEG, 7, from, r));
    }
    out
}

/// SmartBrainLib `Panic.findNearbyWater`: the nearest water block (Manhattan distance, [`PANIC_H`] sideways and
/// [`PANIC_V`] up or down) for an animal on fire whose feet are in a block without collision. Among places of one
/// distance the order is x, then y, then z ascending (Java's order of ties is not kept).
fn nearby_water(w: &dyn FaunaWorld, at: [i32; 3]) -> Option<[i32; 3]> {
    if w.block(at[0], at[1], at[2]).collision_top.is_some() {
        return None;
    }
    for d in 0..=(2 * PANIC_H + PANIC_V) {
        for dx in -PANIC_H..=PANIC_H {
            for dy in -PANIC_V..=PANIC_V {
                let rest = d - dx.abs() - dy.abs();
                if rest < 0 || rest > PANIC_H {
                    continue;
                }
                let dzs: &[i32] = if rest == 0 { &[0] } else { &[-rest, rest] };
                for &dz in dzs {
                    let p = [at[0] + dx, at[1] + dy, at[2] + dz];
                    if w.block(p[0], p[1], p[2]).fluid == Fluid::Water {
                        return Some(p);
                    }
                }
            }
        }
    }
    None
}

/// SmartBrainLib `Panic.setPanicTarget`: where a hurt animal runs: to water near when it burns, else to a random
/// place away from where the damage came from (`from`, when the damage has a place), else to any random place near.
pub fn panic_target(w: &dyn FaunaWorld, pos: Vec3, from: Option<Vec3>, on_fire: bool, r: &mut dyn FaunaRandom) -> Option<Vec3> {
    if on_fire {
        if let Some(p) = nearby_water(w, pos.block()) {
            return Some(Vec3::bottom_center(p[0], p[1], p[2]));
        }
    }
    from.and_then(|f| default_pos_away(w, pos, PANIC_H, PANIC_V, f, r)).or_else(|| default_pos(w, pos, PANIC_H, PANIC_V, r))
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::random::JavaRandom;
    use super::super::world::Aabb;
    use pf_core::habitat::HabitatBiome;

    /// Flat ground with its top at y 64 (feet at 65): grass, or where `water` holds a column of water; `bare` columns
    /// are dirt.
    struct Ground {
        water: fn(i32, i32) -> bool,
        bare: fn(i32, i32) -> bool,
    }

    const LAND: Ground = Ground { water: |_, _| false, bare: |_, _| false };

    impl FaunaWorld for Ground {
        fn loaded(&self, _: i32, _: i32) -> bool {
            true
        }
        fn ground_y(&self, _: i32, _: i32) -> i32 {
            65
        }
        fn canopy_y(&self, _: i32, _: i32) -> i32 {
            65
        }
        fn biome(&self, _: i32, _: i32, _: i32) -> Option<HabitatBiome> {
            None
        }
        fn block(&self, x: i32, y: i32, z: i32) -> Block {
            let solid = |kind| Block { kind, spawnable_on: true, collision_top: Some(1.0), sturdy_top: true, replaceable: false, ..Block::AIR };
            if y > 64 {
                Block::AIR
            } else if (self.water)(x, z) && y > 60 {
                Block { kind: BlockKind::Other, fluid: Fluid::Water, replaceable: true, ..Block::AIR }
            } else if y == 64 && !(self.bare)(x, z) {
                solid(BlockKind::GrassBlock)
            } else {
                solid(BlockKind::Dirt)
            }
        }
        fn raw_brightness(&self, _: i32, _: i32, _: i32) -> i32 {
            15
        }
        fn box_has_fluid(&self, _: &Aabb) -> bool {
            false
        }
        fn box_blocked(&self, b: &Aabb, _: bool) -> bool {
            b.min.y < 65.0
        }
    }

    #[test]
    fn a_leg_of_the_flight_lies_away_from_the_threat_on_the_ground() {
        let pos = Vec3::new(0.5, 65.0, 0.5);
        let from = Vec3::new(6.5, 65.0, 0.5);
        let mut r = JavaRandom::new(7);
        let mut found = 0;
        for _ in 0..50 {
            let Some(p) = land_pos_away(&LAND, pos, LEG, 7, from, &mut r) else { continue };
            found += 1;
            // The half plane away from the threat, within the square of the leg, standing on the grass.
            assert!(p.x <= 1.0, "{p:?}");
            assert!((p.x - pos.x).abs() <= 17.0 && (p.z - pos.z).abs() <= 17.0, "{p:?}");
            assert_eq!(p.y, 65.0, "moved up out of the ground: {p:?}");
        }
        assert!(found >= 45, "{found}");
        let legs = leg_targets(&LAND, pos, from, &mut r);
        assert!(!legs.is_empty() && legs.len() <= LEG_TRIES as usize);
        assert!(legs.iter().all(|p| p.x <= 1.0 && p.y == 65.0), "{legs:?}");
    }

    #[test]
    fn a_leg_never_ends_in_water_or_beside_it() {
        // Water everywhere west of x = -4: the flight away from the east has only a strip of land.
        let w = Ground { water: |x, _| x < -4, bare: |_, _| false };
        let pos = Vec3::new(0.5, 65.0, 0.5);
        let from = Vec3::new(6.5, 65.0, 0.5);
        let mut r = JavaRandom::new(3);
        let mut found = 0;
        for _ in 0..200 {
            for p in leg_targets(&w, pos, from, &mut r) {
                found += 1;
                // x = -4 is the shore (`WATER_BORDER`): the last free column is -3.
                assert!(p.x.floor() >= -3.0, "{p:?}");
            }
        }
        assert!(found > 0);
        // An island of one column has no leg at all.
        let island = Ground { water: |x, z| x != 0 || z != 0, bare: |_, _| false };
        assert!(leg_targets(&island, pos, from, &mut r).is_empty());
    }

    #[test]
    fn a_random_place_prefers_the_grass() {
        // Grass only east of x = 3.
        let w = Ground { water: |_, _| false, bare: |x, _| x < 3 };
        assert_eq!((walk_value(&w, [4, 65, 0]), walk_value(&w, [0, 65, 0])), (10.0, 0.5));
        // Of the places drawn the one on the grass wins, the first of equals.
        let mut places = vec![Some([0, 65, 0]), None, Some([4, 65, 1]), Some([-1, 65, 0]), Some([5, 65, 5])].into_iter().cycle();
        assert_eq!(best_of(&w, &mut || places.next().flatten()), Some(Vec3::new(4.5, 65.0, 1.5)));
        assert_eq!(best_of(&w, &mut || None), None);
        // A random place stands on the ground within its reach (only a step at the animal's own height is stable on
        // flat ground: the default positions are not moved up or down).
        let pos = Vec3::new(0.5, 65.0, 0.5);
        let mut r = JavaRandom::new(11);
        let mut all = 0;
        for _ in 0..100 {
            if let Some(p) = default_pos(&w, pos, PANIC_H, PANIC_V, &mut r) {
                all += 1;
                assert!((p.x - pos.x).abs() <= 5.0 && (p.z - pos.z).abs() <= 5.0 && p.y == 65.0, "{p:?}");
            }
        }
        assert!(all >= 50, "{all}");
    }

    #[test]
    fn a_panic_runs_away_from_the_blow_and_a_burning_animal_to_water() {
        let pos = Vec3::new(0.5, 65.0, 0.5);
        let mut r = JavaRandom::new(5);
        let blow = Vec3::new(0.5, 65.0, 3.5);
        let mut away = 0;
        for _ in 0..50 {
            if let Some(p) = default_pos_away(&LAND, pos, PANIC_H, PANIC_V, blow, &mut r) {
                away += 1;
                assert!(p.z <= 1.0 && (p.z - pos.z).abs() <= 6.0, "{p:?}");
            }
        }
        assert!(away >= 20, "{away}");
        // Without a place away from the blow, or without a place of the blow: any place near.
        let mut any = 0;
        for _ in 0..50 {
            any += usize::from(panic_target(&LAND, pos, Some(blow), false, &mut r).is_some());
            any += usize::from(panic_target(&LAND, pos, None, false, &mut r).is_some());
        }
        assert!(any >= 60, "{any}");
        // A pond three blocks east: the burning animal heads for its nearest block.
        let w = Ground { water: |x, z| (3..6).contains(&x) && z.abs() < 2, bare: |_, _| false };
        assert_eq!(panic_target(&w, pos, None, true, &mut r), Some(Vec3::new(3.5, 64.0, 0.5)));
        // Not burning: a random place, never in the pond.
        for _ in 0..50 {
            if let Some(p) = panic_target(&w, pos, None, false, &mut r) {
                assert!(!(w.water)(p.x.floor() as i32, p.z.floor() as i32), "{p:?}");
            }
        }
    }
}
