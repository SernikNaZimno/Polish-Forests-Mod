//! The forest ambience (Java `sound.AmbienceRules`, `ForestVoice`, `ForestAmbience`, `ModSounds`; step FA4, decision
//! PW-16): one event per player every 10-40 s from a tall trunk 24-64 blocks away in a forest habitat of the mod, a voice
//! chosen by the kind of forest, the sub-season and the part of the day, heard by that player only (category ambient).
//! A player running through a forest may startle a jay (a screech and an alarm the roe deer and boars hear).
//!
//! - the pure rules: [`phase`], [`kind`], [`wet`], [`interval`], [`silence`], [`chorus`], [`choose`] and the voices'
//!   months and weights ([`ForestVoice`]);
//! - the schedule of a player ([`Listener`], Java `ForestAmbience.Listener` and `tick`): a game-side hook calls
//!   [`Listener::tick`] every level tick for each non-spectator player when the game rule [`GAME_RULE`] is on and the
//!   level is a world of the mod (`FaunaSpawner.applies`), with an [`AmbienceWorld`] that answers the few block, biome
//!   and entity queries; the tick returns what to play (the sound packet to that player, the jay's screech and alarm).
//!
//! The weather plays no part in Java's rules (no rule reads rain or thunder), so none here either.

use super::super::random::mix_stafford13;
use super::calendar::SubSeason;
use super::random::{GameRandom, XoroshiroSource};
use pf_core::habitat::HabitatBiome;
use pf_core::{fdlibm, jmath};

/// Least ticks between two events (`AmbienceRules.MIN_INTERVAL`).
pub const MIN_INTERVAL: i32 = 200;
/// Most ticks between two events (`AmbienceRules.MAX_INTERVAL`).
pub const MAX_INTERVAL: i32 = 800;

/// The game rule that turns the ambience off (`ForestAmbience.rule()`, boolean, category MISC).
pub const GAME_RULE: &str = "polishforests:forest_ambience";
/// The default of [`GAME_RULE`].
pub const GAME_RULE_DEFAULT: bool = true;

/// `ForestAmbience.MIN_DISTANCE`: least distance of the voice's trunk from the player (blocks).
pub const MIN_DISTANCE: i32 = 24;
/// `MAX_DISTANCE`.
pub const MAX_DISTANCE: i32 = 64;
/// `MIN_TRUNK`: least number of logs in the trunk the voice comes from.
pub const MIN_TRUNK: i32 = 6;
/// `TREE_TRIES`: places tried for a trunk (each a 5 x 5 patch of columns).
pub const TREE_TRIES: i32 = 6;
/// `MAX_HEARD`: largest distance from the player's eyes to the voice (blocks, 3D).
pub const MAX_HEARD: f64 = 80.0;
/// `JAY_CHECK`: ticks between two checks of a running player (on game time ≡ 5 mod 10).
pub const JAY_CHECK: i64 = 10;
/// `JAY_CHANCE`: chance of a startled jay per check.
pub const JAY_CHANCE: f32 = 0.35;
/// `JAY_COOLDOWN`.
pub const JAY_COOLDOWN: i32 = 200;
/// `JAY_COOLDOWN_MAX`.
pub const JAY_COOLDOWN_MAX: i32 = 400;
/// `JAY_MIN_DISTANCE`.
pub const JAY_MIN_DISTANCE: i32 = 8;
/// `JAY_MAX_DISTANCE`.
pub const JAY_MAX_DISTANCE: i32 = 24;
/// `JAY_RADIUS`: radius of the jay's alarm (`ForestAlarm.Kind.JAY`).
pub const JAY_RADIUS: f64 = 32.0;
/// `JAY_STRENGTH`: strength of the jay's alarm.
pub const JAY_STRENGTH: f32 = 1.0;
/// `JAY_NEAR`: radius (horizontal) within which a jay entity takes over the jay of the ambience (step FA6).
pub const JAY_NEAR: f64 = 48.0;
/// `SALT`: salt of the draws of the ambience.
pub const SALT: i64 = 0x5A4E_FA04_A3B1_E7C5;

/// The parts of the day (`AmbienceRules.Phase`; ticks of the day: 0 is 6:00, 6000 noon, 18000 midnight).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub enum Phase {
    /// 4:30-8:00.
    DAWN,
    /// 8:00-16:30.
    DAY,
    /// 16:30-19:30.
    DUSK,
    /// 19:30-4:30.
    NIGHT,
}

impl Phase {
    pub const ALL: [Phase; 4] = [Phase::DAWN, Phase::DAY, Phase::DUSK, Phase::NIGHT];
}

/// The kind of forest the voice is in (`AmbienceRules.ForestKind`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub enum ForestKind {
    BROADLEAF,
    MIXED,
    CONIFER,
}

impl ForestKind {
    pub const ALL: [ForestKind; 3] = [ForestKind::BROADLEAF, ForestKind::MIXED, ForestKind::CONIFER];
}

/// `AmbienceRules.phase`: the part of the day at a time of day (ticks, any day: `getOverworldClockTime()`).
pub fn phase(time_of_day: i64) -> Phase {
    let t = time_of_day.rem_euclid(24_000) as i32;
    if t >= 22_500 || t < 2_000 {
        return Phase::DAWN;
    }
    if t < 10_500 {
        return Phase::DAY;
    }
    if t < 13_500 {
        Phase::DUSK
    } else {
        Phase::NIGHT
    }
}

/// `AmbienceRules.kind`: the kind of a forest habitat of the mod, `None` for a habitat that is no forest.
pub fn kind(b: Option<HabitatBiome>) -> Option<ForestKind> {
    use HabitatBiome::*;
    let b = b.filter(|b| b.is_forest())?;
    Some(match b {
        MIXED_FOREST | MIXED_PINE_FOREST | UPLAND_FIR_FOREST => ForestKind::MIXED,
        DRY_PINE_FOREST | FRESH_PINE_FOREST | COASTAL_PINE_FOREST | MOIST_PINE_FOREST | BOG_WOODLAND | MONTANE_SPRUCE_FOREST
        | DWARF_PINE_SCRUB => ForestKind::CONIFER,
        _ => ForestKind::BROADLEAF,
    })
}

/// `AmbienceRules.wet`: alder carr, the floodplain forests, the gray alder forest, the bog woodland and the moist pine
/// forest.
pub fn wet(b: Option<HabitatBiome>) -> bool {
    use HabitatBiome::*;
    matches!(
        b,
        Some(ALDER_CARR | ASH_ALDER_FOREST | WILLOW_POPLAR_FOREST | ELM_ASH_FOREST | GRAY_ALDER_FOREST | BOG_WOODLAND | MOIST_PINE_FOREST)
    )
}

/// `AmbienceRules.interval`: ticks to the next event, dawn 200-360, dusk 240-480, day 400-800, night 480-800.
pub fn interval<R: GameRandom>(phase: Phase, random: &mut R) -> i32 {
    match phase {
        Phase::DAWN => 200 + random.next_int(161),
        Phase::DUSK => 240 + random.next_int(241),
        Phase::DAY => 400 + random.next_int(401),
        Phase::NIGHT => 480 + random.next_int(321),
    }
}

/// `AmbienceRules.silence`: the chance that an event stays silent (December 0.55, January 0.6, February 0.45, November
/// 0.3, September and October 0.15, August 0.1, else 0).
pub fn silence(sub: SubSeason) -> f32 {
    match sub {
        SubSeason::EARLY_WINTER => 0.55,
        SubSeason::MID_WINTER => 0.6,
        SubSeason::LATE_WINTER => 0.45,
        SubSeason::LATE_AUTUMN => 0.3,
        SubSeason::EARLY_AUTUMN | SubSeason::MID_AUTUMN => 0.15,
        SubSeason::LATE_SUMMER => 0.1,
        _ => 0.0,
    }
}

/// `AmbienceRules.chorus`: whether a second voice follows within 1-3 s (the dawn chorus of April to June).
pub fn chorus(phase: Phase, sub: SubSeason) -> bool {
    phase == Phase::DAWN && matches!(sub, SubSeason::MID_SPRING | SubSeason::LATE_SPRING | SubSeason::EARLY_SUMMER)
}

/// `AmbienceRules.choose`: the voice of one event in a habitat, `None` for silence (no forest, the silence draw, or no
/// voice of the season, part of the day and forest). Draws: `nextFloat` for the silence (in a forest), `nextFloat` for
/// the voice (when any voice has weight); the weights summed in `float` in the voices' order, as Java.
pub fn choose<R: GameRandom>(habitat: Option<HabitatBiome>, sub: SubSeason, phase: Phase, random: &mut R) -> Option<ForestVoice> {
    let kind = kind(habitat)?;
    if random.next_float() < silence(sub) {
        return None;
    }
    let wet = wet(habitat);
    let mut total = 0.0f32;
    for v in ForestVoice::ALL {
        total += v.weight(phase, kind, wet, sub);
    }
    if total <= 0.0 {
        return None;
    }
    let mut r = random.next_float() * total;
    let mut last = None;
    for v in ForestVoice::ALL {
        let w = v.weight(phase, kind, wet, sub);
        if w <= 0.0 {
            continue;
        }
        last = Some(v);
        r -= w;
        if r < 0.0 {
            return Some(v);
        }
    }
    last
}

/// `ForestVoice.months`: a bit mask of the months from `first` to `last` (1 = January).
pub const fn months(first: i32, last: i32) -> i32 {
    let mut m = 0;
    let mut i = first;
    while i <= last {
        m |= 1 << i;
        i += 1;
    }
    m
}

/// The voices of the forest ambience (Java `ForestVoice`; new voices only at the end).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub enum ForestVoice {
    CHAFFINCH,
    BLACKBIRD,
    ROBIN,
    GREAT_TIT,
    COAL_TIT,
    GOLDCREST,
    CUCKOO,
    WOODPECKER_DRUM,
    WOODPECKER_CALL,
    TAWNY_OWL,
    JAY,
    COMMON_FROG,
}

/// The constructor arguments of a voice: sound, nocturnal, wet only, months, weights by part of the day, weights by kind
/// of forest, range.
struct VoiceData {
    sound: ModSound,
    nocturnal: bool,
    wet_only: bool,
    months: i32,
    phases: [f32; 4],
    kinds: [f32; 3],
    range: i32,
}

const fn vd(sound: ModSound, nocturnal: bool, wet_only: bool, months: i32, phases: [f32; 4], kinds: [f32; 3], range: i32) -> VoiceData {
    VoiceData { sound, nocturnal, wet_only, months, phases, kinds, range }
}

const VOICES: [VoiceData; 12] = [
    vd(ModSound::CHAFFINCH, false, false, months(3, 7), [1.0, 0.6, 0.35, 0.0], [1.0, 1.0, 0.8], 48),
    vd(ModSound::BLACKBIRD, false, false, months(3, 7), [1.0, 0.25, 0.9, 0.0], [1.0, 0.8, 0.3], 56),
    vd(ModSound::ROBIN, false, false, months(3, 7) | months(9, 10), [0.9, 0.3, 0.8, 0.0], [1.0, 1.0, 0.6], 48),
    vd(ModSound::GREAT_TIT, false, false, months(1, 12), [0.8, 0.6, 0.25, 0.0], [1.0, 1.0, 0.5], 48),
    vd(ModSound::COAL_TIT, false, false, months(1, 12), [0.7, 0.6, 0.2, 0.0], [0.1, 0.6, 1.0], 40),
    vd(ModSound::GOLDCREST, false, false, months(1, 12), [0.5, 0.5, 0.2, 0.0], [0.05, 0.5, 1.0], 32),
    vd(ModSound::CUCKOO, false, false, months(4, 6), [0.6, 0.45, 0.3, 0.0], [1.0, 1.0, 1.0], 96),
    vd(ModSound::WOODPECKER_DRUM, false, false, months(1, 5), [0.7, 0.5, 0.1, 0.0], [1.0, 1.0, 0.7], 80),
    vd(ModSound::WOODPECKER_CALL, false, false, months(1, 12), [0.3, 0.35, 0.15, 0.0], [1.0, 1.0, 0.8], 48),
    vd(ModSound::TAWNY_OWL, true, false, months(1, 12), [0.0, 0.0, 0.1, 1.0], [1.0, 1.0, 0.7], 80),
    vd(ModSound::JAY, false, false, months(1, 12), [0.15, 0.25, 0.1, 0.0], [1.0, 1.0, 0.8], 56),
    vd(ModSound::COMMON_FROG_CROAK, true, true, months(3, 4), [0.0, 0.15, 0.7, 1.0], [1.0, 1.0, 1.0], 40),
];

impl ForestVoice {
    pub const ALL: [ForestVoice; 12] = {
        use ForestVoice::*;
        [CHAFFINCH, BLACKBIRD, ROBIN, GREAT_TIT, COAL_TIT, GOLDCREST, CUCKOO, WOODPECKER_DRUM, WOODPECKER_CALL, TAWNY_OWL, JAY, COMMON_FROG]
    };

    fn data(self) -> &'static VoiceData {
        &VOICES[self as usize]
    }

    pub fn ordinal(self) -> usize {
        self as usize
    }

    /// `sound()`: the sound event of the voice.
    pub fn sound(self) -> ModSound {
        self.data().sound
    }

    /// `nocturnal()`: a voice of the night, the only kind heard in [`Phase::NIGHT`].
    pub fn nocturnal(self) -> bool {
        self.data().nocturnal
    }

    /// `wetOnly()`: heard only in the wet forests.
    pub fn wet_only(self) -> bool {
        self.data().wet_only
    }

    /// The month mask (bit 1 = January).
    pub fn months(self) -> i32 {
        self.data().months
    }

    /// `inSeason`: whether the voice is heard in the month of a sub-season.
    pub fn in_season(self, sub: SubSeason) -> bool {
        self.data().months & (1 << sub.month()) != 0
    }

    /// `weight`: the weight of the voice in a draw (0 when it is not heard then and there).
    pub fn weight(self, phase: Phase, kind: ForestKind, wet: bool, sub: SubSeason) -> f32 {
        let d = self.data();
        if !self.in_season(sub) || (d.wet_only && !wet) || (phase == Phase::NIGHT && !d.nocturnal) {
            return 0.0;
        }
        d.phases[phase as usize] * d.kinds[kind as usize]
    }

    /// `range()`: how far it carries (blocks); the volume makes the range at least this.
    pub fn range(self) -> i32 {
        self.data().range
    }
}

/// The sound events of the mod (Java `ModSounds`; ids `polishforests:<path>`, order of `tools/sound/recipes.py`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub enum ModSound {
    CHAFFINCH,
    BLACKBIRD,
    ROBIN,
    GREAT_TIT,
    COAL_TIT,
    GOLDCREST,
    CUCKOO,
    WOODPECKER_DRUM,
    WOODPECKER_CALL,
    TAWNY_OWL,
    JAY,
    COMMON_FROG_CROAK,
    ROE_DEER_BARK,
    WILD_BOAR_GRUNT,
    WILD_BOAR_SNORT,
}

/// `ModSounds` in order: event path, English and Polish subtitle (key `subtitles.polishforests.<path>`).
const SOUNDS: [(&str, &str, &str); 15] = [
    ("ambient.forest.chaffinch", "Chaffinch sings", "Zięba śpiewa"),
    ("ambient.forest.blackbird", "Blackbird sings", "Kos śpiewa"),
    ("ambient.forest.robin", "Robin sings", "Rudzik śpiewa"),
    ("ambient.forest.great_tit", "Great tit sings", "Bogatka śpiewa"),
    ("ambient.forest.coal_tit", "Coal tit sings", "Sosnówka śpiewa"),
    ("ambient.forest.goldcrest", "Goldcrest sings", "Mysikrólik śpiewa"),
    ("ambient.forest.cuckoo", "Cuckoo calls", "Kukułka kuka"),
    ("ambient.forest.woodpecker_drum", "Woodpecker drums", "Dzięcioł bębni"),
    ("ambient.forest.woodpecker_call", "Woodpecker calls", "Dzięcioł się odzywa"),
    ("ambient.forest.tawny_owl", "Tawny owl hoots", "Puszczyk pohukuje"),
    ("ambient.forest.jay", "Jay screeches", "Sójka skrzeczy"),
    ("entity.common_frog.croak", "Common frog croaks", "Żaba trawna rechocze"),
    ("entity.roe_deer.bark", "Roe deer barks", "Sarna szczeka"),
    ("entity.wild_boar.grunt", "Wild boar grunts", "Dzik chrząka"),
    ("entity.wild_boar.snort", "Wild boar snorts", "Dzik prycha"),
];

impl ModSound {
    pub const ALL: [ModSound; 15] = {
        use ModSound::*;
        [
            CHAFFINCH, BLACKBIRD, ROBIN, GREAT_TIT, COAL_TIT, GOLDCREST, CUCKOO, WOODPECKER_DRUM, WOODPECKER_CALL, TAWNY_OWL, JAY,
            COMMON_FROG_CROAK, ROE_DEER_BARK, WILD_BOAR_GRUNT, WILD_BOAR_SNORT,
        ]
    };

    /// The id path (`ambient.forest.chaffinch`).
    pub fn path(self) -> &'static str {
        SOUNDS[self as usize].0
    }

    /// The sound event id (`polishforests:ambient.forest.chaffinch`, a variable-range event).
    pub fn id(self) -> String {
        format!("polishforests:{}", self.path())
    }

    /// The subtitle key, English and Polish text (`ModSounds.Subtitle`).
    pub fn subtitle(self) -> (String, &'static str, &'static str) {
        let (path, en, pl) = SOUNDS[self as usize];
        (format!("subtitles.polishforests.{path}"), en, pl)
    }

    /// `ModSounds.byPath`.
    pub fn by_path(path: &str) -> Option<ModSound> {
        ModSound::ALL.iter().copied().find(|s| s.path() == path)
    }
}

/// `ForestAmbience.play`: the volume of a voice heard `distance` blocks away (eyes to voice): the range is at least the
/// voice's (`max(range, d + 8) / 16`).
pub fn voice_volume(voice: ForestVoice, distance: f64) -> f32 {
    jmath::max(voice.range() as f64, distance + 8.0) as f32 / 16.0
}

/// `ForestAmbience.screech`: the volume of the jay's screech `distance` blocks from the player's feet.
pub fn screech_volume(distance: f64) -> f32 {
    jmath::max(56.0, distance + 8.0) as f32 / 16.0
}

/// The pitch of a voice or screech: `0.94 + nextFloat() * 0.12`.
pub fn pitch<R: GameRandom>(random: &mut R) -> f32 {
    0.94 + random.next_float() * 0.12
}

/// `ForestAmbience.scaled`: ticks divided by the time scale (only the fauna game test sets a scale above 1), at least 1.
pub fn scaled(ticks: i32, time_scale: i32) -> i32 {
    (ticks / time_scale.max(1)).max(1)
}

/// The block, biome and entity queries of the ambience (the game side answers them from its level).
pub trait AmbienceWorld {
    /// `level.hasChunk(chunkX, chunkZ)`: a loaded chunk.
    fn has_chunk(&self, chunk_x: i32, chunk_z: i32) -> bool;
    /// `level.getHeight(MOTION_BLOCKING_NO_LEAVES, x, z)`: one above the top block that blocks motion, leaves excluded.
    fn height_no_leaves(&self, x: i32, z: i32) -> i32;
    /// The block at a position is in `#minecraft:logs`.
    fn is_log(&self, x: i32, y: i32, z: i32) -> bool;
    /// `FaunaHabitat.of(level.getBiome(pos))`: the habitat of the biome at a position (`None` for a biome not of the mod).
    fn habitat(&self, x: i32, y: i32, z: i32) -> Option<HabitatBiome>;
    /// `ForestAmbience.jayNear`: a Eurasian jay entity within [`JAY_NEAR`] blocks (horizontal) of a point.
    fn jay_near(&self, x: f64, y: f64, z: f64) -> bool;
    /// `JayMind.answerAmbience(level, at, JAY_NEAR, now)`: the nearest jay entity answers the startled jay (it
    /// screeches and raises its own alarm); false when there is none (or one screeched just before).
    fn jay_answers(&mut self, x: f64, y: f64, z: f64, now: i64) -> bool;
}

/// `ForestAmbience.tallTrunk`: a tall trunk `min`-`max` blocks from a point, up to [`TREE_TRIES`] random places in that
/// ring, at each the tallest trunk of a 5 x 5 patch whose top (under the crown) is a log with at least [`MIN_TRUNK`] logs;
/// only loaded chunks. Returns the top log. Draws two `nextDouble` per try.
pub fn tall_trunk<W: AmbienceWorld + ?Sized, R: GameRandom>(
    world: &W,
    px: f64,
    pz: f64,
    min: i32,
    max: i32,
    random: &mut R,
) -> Option<[i32; 3]> {
    for _ in 0..TREE_TRIES {
        let angle = random.next_double() * std::f64::consts::PI * 2.0;
        let d = min as f64 + random.next_double() * (max - min) as f64;
        let cx = jmath::floor_int(px + fdlibm::cos(angle) * d);
        let cz = jmath::floor_int(pz + fdlibm::sin(angle) * d);
        let mut best = None;
        let mut best_height = 0;
        for dx in -2..=2 {
            for dz in -2..=2 {
                let x = cx + dx;
                let z = cz + dz;
                if !world.has_chunk(x >> 4, z >> 4) {
                    continue;
                }
                let top = world.height_no_leaves(x, z) - 1;
                if !world.is_log(x, top, z) {
                    continue;
                }
                let mut h = 1;
                while h < 48 && world.is_log(x, top - h, z) {
                    h += 1;
                }
                if h >= MIN_TRUNK && h > best_height {
                    best = Some([x, top, z]);
                    best_height = h;
                }
            }
        }
        if best.is_some() {
            return best;
        }
    }
    None
}

/// The listener a voice is played to (`ServerPlayer`): its feet and eye position, whether it is a running threat
/// (`ForestAlarm.runningThreat`: sprinting, alive, visible, not a spectator) and the habitat of its surface column
/// (`FaunaHabitat.surface(level, blockX, blockZ)`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlayerView {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub eye_y: f64,
    pub running_threat: bool,
    pub surface_habitat: Option<HabitatBiome>,
}

/// A voice to play: a `ClientboundSoundPacket` to the listener only, category ambient.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Play {
    pub voice: ForestVoice,
    pub sound: ModSound,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub volume: f32,
    pub pitch: f32,
    /// The packet's sound seed (`random.nextLong()`).
    pub seed: i64,
    /// The second voice of a dawn chorus.
    pub chorus: bool,
}

/// The outcome of one event (`ForestAmbience.event`; the counters of the census by outcome).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EventOutcome {
    /// No tall trunk found (`NO_TREE`).
    NoTree,
    /// The trunk stands in no forest habitat (`NOT_FOREST`).
    NotForest,
    /// The voice would be farther than [`MAX_HEARD`] (`TOO_FAR`).
    TooFar,
    /// The jay was drawn but a jay entity is near (`JAY_VOICE_DEFERRED`).
    JayDeferred,
    /// The silence draw or no voice (`SILENT`).
    Silent,
    Played(Play),
}

/// A startled jay (`ForestAmbience.tick`, the jay check).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum JayOutcome {
    /// A jay entity answered ([`AmbienceWorld::jay_answers`], `JAY_DEFERRED`).
    Answered,
    /// No tall trunk 8-24 blocks away (`NO_TREE`).
    NoTree,
    /// `level.playSound(null, at, ModSounds.JAY, AMBIENT, volume, pitch)` and the alarm `new ForestAlarm(at, JAY_RADIUS,
    /// JAY_STRENGTH, Kind.JAY, null)`.
    Screech { x: f64, y: f64, z: f64, volume: f32, pitch: f32 },
}

/// What one tick of a listener asks the game to do, in Java's order.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tick {
    /// The pending second voice of a dawn chorus.
    pub chorus: Option<EventOutcome>,
    /// The scheduled event.
    pub event: Option<EventOutcome>,
    pub jay: Option<JayOutcome>,
}

/// The state of one player (`ForestAmbience.Listener`): the next event, a pending chorus voice, the jay's cooldown and the
/// random source of the draws (from the world seed and the player's UUID, salt [`SALT`]). The game side keeps one per
/// player online and drops it on disconnect (`forget`) and when the server stops.
#[derive(Clone, Debug, PartialEq)]
pub struct Listener {
    pub next: i64,
    pub chorus_at: i64,
    pub next_jay: i64,
    pub random: XoroshiroSource,
}

impl Listener {
    /// `new Listener(seed, id, now)`: the first event within 200-800 ticks.
    pub fn new(seed: i64, uuid_most: i64, uuid_least: i64, now: i64, time_scale: i32) -> Listener {
        let lo = mix_stafford13(seed ^ SALT);
        let hi = mix_stafford13(uuid_most ^ uuid_least ^ SALT.wrapping_mul(31));
        let mut random = XoroshiroSource::new(lo, hi);
        let next = now + scaled(MIN_INTERVAL + random.next_int(MAX_INTERVAL - MIN_INTERVAL), time_scale) as i64;
        Listener { next, chorus_at: -1, next_jay: 0, random }
    }

    /// `ForestAmbience.tick` for one player at game time `now` (`level.getGameTime()`), the world clock `clock_time`
    /// (`getOverworldClockTime()`, the part of the day) and the sub-season of the season provider.
    pub fn tick<W: AmbienceWorld + ?Sized>(
        &mut self,
        world: &mut W,
        player: &PlayerView,
        now: i64,
        clock_time: i64,
        sub: SubSeason,
        time_scale: i32,
    ) -> Tick {
        let mut out = Tick::default();
        if self.chorus_at >= 0 && now >= self.chorus_at {
            self.chorus_at = -1;
            out.chorus = Some(self.event(world, player, now, clock_time, sub, true, time_scale));
        }
        let part = phase(clock_time);
        if now >= self.next {
            self.next = now + scaled(interval(part, &mut self.random), time_scale) as i64;
            out.event = Some(self.event(world, player, now, clock_time, sub, false, time_scale));
        }
        if now.rem_euclid(JAY_CHECK) == 5
            && player.running_threat
            && now >= self.next_jay
            && part != Phase::NIGHT
            && kind(player.surface_habitat).is_some()
            && self.random.next_float() < JAY_CHANCE
        {
            self.next_jay =
                now + scaled(JAY_COOLDOWN + self.random.next_int(JAY_COOLDOWN_MAX - JAY_COOLDOWN + 1), time_scale) as i64;
            out.jay = Some(if world.jay_answers(player.x, player.y, player.z, now) {
                JayOutcome::Answered
            } else {
                screech(world, player, &mut self.random)
            });
        }
        out
    }

    #[allow(clippy::too_many_arguments)]
    fn event<W: AmbienceWorld + ?Sized>(
        &mut self,
        world: &mut W,
        p: &PlayerView,
        now: i64,
        clock_time: i64,
        sub: SubSeason,
        is_chorus: bool,
        time_scale: i32,
    ) -> EventOutcome {
        let part = phase(clock_time);
        let Some(trunk) = tall_trunk(world, p.x, p.z, MIN_DISTANCE, MAX_DISTANCE, &mut self.random) else {
            return EventOutcome::NoTree;
        };
        let habitat = world.habitat(trunk[0], trunk[1], trunk[2]);
        if kind(habitat).is_none() {
            return EventOutcome::NotForest;
        }
        let at = voice_point(trunk);
        let d = distance(at, [p.x, p.eye_y, p.z]);
        if d > MAX_HEARD {
            return EventOutcome::TooFar;
        }
        let voice = choose(habitat, sub, part, &mut self.random);
        if voice == Some(ForestVoice::JAY) && world.jay_near(p.x, p.y, p.z) {
            return EventOutcome::JayDeferred;
        }
        let Some(voice) = voice else {
            return EventOutcome::Silent;
        };
        let volume = voice_volume(voice, d);
        let pitch = pitch(&mut self.random);
        let seed = self.random.next_long();
        if !is_chorus && chorus(part, sub) {
            self.chorus_at = now + scaled(20 + self.random.next_int(41), time_scale) as i64;
        }
        EventOutcome::Played(Play {
            voice,
            sound: voice.sound(),
            x: at[0],
            y: at[1],
            z: at[2],
            volume,
            pitch,
            seed,
            chorus: is_chorus,
        })
    }
}

/// `Vec3.atCenterOf(trunk).add(0, 1.5, 0)`: the point a voice comes from, above the top log.
pub fn voice_point(trunk: [i32; 3]) -> [f64; 3] {
    [trunk[0] as f64 + 0.5, trunk[1] as f64 + 0.5 + 1.5, trunk[2] as f64 + 0.5]
}

/// `Vec3.distanceTo`.
fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    let d = b[0] - a[0];
    let e = b[1] - a[1];
    let f = b[2] - a[2];
    (d * d + e * e + f * f).sqrt()
}

/// `ForestAmbience.screech`: the jay's screech from a tall trunk 8-24 blocks from the player and its alarm (the fauna
/// game test calls it directly for the chain jay - alarm - roe deer).
pub fn screech<W: AmbienceWorld + ?Sized, R: GameRandom>(world: &W, p: &PlayerView, random: &mut R) -> JayOutcome {
    let Some(trunk) = tall_trunk(world, p.x, p.z, JAY_MIN_DISTANCE, JAY_MAX_DISTANCE, random) else {
        return JayOutcome::NoTree;
    };
    let at = voice_point(trunk);
    let volume = screech_volume(distance(at, [p.x, p.y, p.z]));
    let pitch = pitch(random);
    JayOutcome::Screech { x: at[0], y: at[1], z: at[2], volume, pitch }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parts_of_the_day_and_month_masks() {
        assert_eq!(phase(0), Phase::DAWN);
        assert_eq!(phase(-1), Phase::DAWN);
        assert_eq!(phase(2_000), Phase::DAY);
        assert_eq!(phase(10_500), Phase::DUSK);
        assert_eq!(phase(13_500), Phase::NIGHT);
        assert_eq!(phase(22_500), Phase::DAWN);
        assert_eq!(months(1, 12), 0b1_1111_1111_1110);
        assert!(ForestVoice::CUCKOO.in_season(SubSeason::MID_SPRING) && !ForestVoice::CUCKOO.in_season(SubSeason::MID_SUMMER));
        assert!(ForestVoice::ROBIN.in_season(SubSeason::MID_AUTUMN) && !ForestVoice::ROBIN.in_season(SubSeason::LATE_SUMMER));
        assert_eq!(ForestVoice::TAWNY_OWL.weight(Phase::DAY, ForestKind::BROADLEAF, false, SubSeason::MID_WINTER), 0.0);
        assert_eq!(ForestVoice::COMMON_FROG.weight(Phase::NIGHT, ForestKind::CONIFER, false, SubSeason::EARLY_SPRING), 0.0);
        assert_eq!(ForestVoice::COMMON_FROG.weight(Phase::NIGHT, ForestKind::CONIFER, true, SubSeason::EARLY_SPRING), 1.0);
        assert_eq!(kind(Some(HabitatBiome::UPLAND_FIR_FOREST)), Some(ForestKind::MIXED));
        assert_eq!(kind(Some(HabitatBiome::RIVER)), None);
    }
}
