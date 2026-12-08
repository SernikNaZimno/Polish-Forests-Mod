//! `WatersideZones`: classifier step 3, waterside zones (§4, ecology report §2). First the rings of standing water,
//! then watercourses by class A, B or C. Zones come from d, u, W, the order and the gradient; boundaries jitter by
//! ±20% of the width and ±0.05 u; minimums in blocks (E11). Riparian forests only on the valley floor, in spring
//! areas and in seeps at the foot of the valley side.

use super::association::Association;
use super::calibration as cal;
use super::habitat_biome::HabitatBiome;
use super::habitat_classifier::{result, Column, Mode};
use super::open_water::{self, TrophicState};
use super::species_ranges;
use super::zone::Zone;
use crate::jmath;
use crate::landscape::{StandingWaterKind, Substrate};
use crate::noise;

/// Watercourse class (§4): A large lowland river, B small lowland river, C mountain stream.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StreamClass {
    A,
    B,
    C,
}

/// F2: the channel of the dominant valley takes over the zones of the floor only when it is wider than the nearest
/// channel by more than this factor.
const FLOOR_CHANNEL_WIDER: f64 = 1.05;

/// Class of the nearest watercourse: C in the mountains or at a gradient > 3‰, A at order 3 or W ≥ 30 m (1:1).
pub(crate) fn stream_class(c: &Column) -> StreamClass {
    stream_class_of(c, c.wr(), c.w.channel_gradient)
}

/// Class of a watercourse with a channel `wr` m wide at 1:1 scale and the given gradient in ‰ (F2: the channel of the
/// dominant valley with its own gradient).
pub(crate) fn stream_class_of(c: &Column, wr: f64, gradient: f64) -> StreamClass {
    let w = c.w;
    if c.w_mountains > 0.5 || gradient > cal::CLASS_GRADIENT {
        return StreamClass::C;
    }
    // The order and gradient come from the dominant valley, W from the channel: order 3 gives class A only with a
    // wider channel.
    if c.w_lowland >= cal::CLASS_LOWLAND_WEIGHT
        && (wr >= cal::CLASS_A_WR || w.stream_order == 3 && wr >= cal::CLASS_A_WR_ORDER3)
    {
        return StreamClass::A;
    }
    StreamClass::B
}

pub(crate) fn classify(c: &Column) -> i32 {
    let w = c.w;
    let mut r = result::NONE;
    let narrow_oxbow = w.standing_water_kind == StandingWaterKind::OXBOW_LAKE
        && !(w.standing_water_radius >= cal::LAKE_OXBOW_MIN && w.channel_dist > w.standing_water_radius);
    if w.standing_water_kind != StandingWaterKind::NONE && w.s.is_finite() && !narrow_oxbow {
        r = lakes(c);
        if result::biome(r).is_some() {
            return r;
        }
    }
    if w.stream_order > 0 && w.channel_dist.is_finite() {
        r = result::further(r, stream(c));
    }
    r
}

// ------------------------------------------------------------------ watercourses

/// Zones of a watercourse (F2). On the floor of a large river (class A) the zones follow the channel of the dominant
/// valley, and a smaller, closer watercourse keeps only its own ash-alder belt. Elsewhere the nearest channel
/// decides, and only by real water (`Column::by_water`, step H).
fn stream(c: &Column) -> i32 {
    let w = c.w;
    let wet = c.by_water();
    if w.in_floor
        && !w.floor_channel_width.is_nan()
        && !w.channel_width.is_nan()
        && w.floor_channel_width > FLOOR_CHANNEL_WIDER * w.channel_width
        && w.floor_channel_dist.is_finite()
    {
        let k = c.k;
        // Belt of the smaller watercourse: its ash-alder riparian forest belt from class B.
        let mut ash_alder = jmath::min(
            cal::B_ASH_ALDER_MAX_K * k,
            jmath::max(cal::B_ASH_ALDER_MIN_K * k, cal::B_ASH_ALDER_W * w.channel_width),
        );
        if c.w_outwash_plain > 0.5 {
            ash_alder =
                jmath::clamp(ash_alder, cal::B_ASH_ALDER_OUTWASH_PLAIN_MIN_K * k, cal::B_ASH_ALDER_OUTWASH_PLAIN_MAX_K * k);
        }
        if (!wet || jmath::max(0.0, w.channel_dist) > width(cal::MIN_ASH_ALDER, ash_alder, c.jitter()))
            && c.on_valley_floor_from(w.floor_channel_dist, w.floor_channel_level)
            && stream_class_of(c, c.wr_of(w.floor_channel_width), w.floor_channel_gradient) == StreamClass::A
        {
            return class_a(c, jmath::max(0.0, w.floor_channel_dist), w.floor_channel_width, true);
        }
    }
    // Step H: no zones along a channel stretch without water.
    if wet { nearest_stream(c) } else { result::NONE }
}

/// Zones of the nearest watercourse.
fn nearest_stream(c: &Column) -> i32 {
    let d = jmath::max(0.0, c.w.channel_dist);
    let channel_width = c.w.channel_width;
    if channel_width.is_nan() {
        return result::NONE;
    }
    match stream_class(c) {
        StreamClass::A => class_a(c, d, channel_width, false),
        StreamClass::B => class_b(c, d, channel_width),
        StreamClass::C => class_c(c, d, channel_width),
    }
}

/// Belt width with jitter `f`, not less than the minimum in blocks (E11).
fn width(minimum: f64, base: f64, f: f64) -> f64 {
    jmath::max(minimum, base * f)
}

/// Biome of the belt by the bank, or `None` when the belt is narrower than a biome (then only a zone).
fn band(width: f64, biome: HabitatBiome) -> Option<HabitatBiome> {
    if width >= cal::BIOME_BAND { Some(biome) } else { None }
}

/// Class A (§4.1): point bar, willow scrub, herb fringe, willow and poplar riparian forest, backswamps, elm-ash
/// floodplain forest. `floor_channel`: the channel is the channel of the dominant valley (F2): no convex bank, the
/// column is on its floor, and the height and floor position are measured from it.
fn class_a(c: &Column, d: f64, channel_width: f64, floor_channel: bool) -> i32 {
    let w = c.w;
    let k = c.k;
    let f = c.jitter();
    let convex = !floor_channel && w.convex_bank;
    let mut willow_band = jmath::max(cal::A_WILLOW_SCRUB_K * k, cal::A_WILLOW_SCRUB_W * channel_width);
    if convex {
        willow_band = jmath::max(
            willow_band,
            jmath::max(cal::A_CONVEX_WILLOW_SCRUB_K * k, cal::A_CONVEX_WILLOW_SCRUB_W * channel_width),
        );
    }
    let willow_scrub = width(cal::MIN_WILLOW_SCRUB, willow_band, f);
    let mut zone = Zone::NONE;
    if convex && d < cal::A_POINT_BAR_W * channel_width * f && c.patch(3) > cal::A_POINT_BAR_PATCH {
        if let Some(b) = band(cal::A_POINT_BAR_W * channel_width, HabitatBiome::WILLOW_SCRUB) {
            return result::of(Some(b), Zone::POINT_BAR, Association::TYPICAL);
        }
        zone = Zone::POINT_BAR;
    } else if d <= willow_scrub {
        if let Some(b) = band(willow_band, HabitatBiome::WILLOW_SCRUB) {
            return result::of(Some(b), Zone::WILLOW_SCRUB, Association::TYPICAL);
        }
        zone = Zone::WILLOW_SCRUB;
    } else {
        let fringe = width(
            cal::MIN_HERB_FRINGE,
            jmath::max(cal::A_HERB_FRINGE_K * k, cal::A_HERB_FRINGE_W * channel_width),
            f,
        );
        if d <= willow_scrub + fringe {
            zone = Zone::HERB_FRINGE;
        }
    }
    if !floor_channel && !c.on_valley_floor() {
        return on_slope(c, zone);
    }
    if zone == Zone::NONE && c.patch(4) < cal::A_GAPS {
        // Gaps in the riparian forest: tall herbs of the herb fringe.
        zone = Zone::HERB_FRINGE;
    }
    let d_white_willow = jmath::clamp(
        cal::A_D_WHITE_WILLOW_W * channel_width,
        cal::A_D_WHITE_WILLOW_MIN * k,
        cal::A_D_WHITE_WILLOW_MAX * k,
    ) * f;
    let d_poplar = jmath::clamp(cal::A_D_POPLAR_W * channel_width, cal::A_D_POPLAR_MIN * k, cal::A_D_POPLAR_MAX * k) * f;
    let softwood = c.H < cal::H_WILLOW_RIPARIAN;
    if d <= d_white_willow && softwood {
        return result::of(Some(HabitatBiome::WILLOW_POPLAR_FOREST), zone, Association::SALICETUM_ALBAE);
    }
    // Poplar riparian forest by d (deviation S4: no u < 0.35 condition and no preference for humps).
    if d <= d_poplar && softwood {
        return result::of(Some(HabitatBiome::WILLOW_POPLAR_FOREST), zone, Association::POPULETUM_ALBAE);
    }
    rest_of_floor(c, d, channel_width, zone, floor_channel)
}

/// Rest of the floor of a large valley: backswamps (alder carr, fen) or elm-ash floodplain forest. `floor_channel`:
/// distances and heights from the channel of the dominant valley (F2).
fn rest_of_floor(c: &Column, d: f64, channel_width: f64, zone: Zone, floor_channel: bool) -> i32 {
    let w = c.w;
    let k = c.k;
    let from_backswamp = jmath::max(cal::A_BACKSWAMP_D_K * k, cal::A_BACKSWAMP_D_W * channel_width);
    if (if floor_channel { c.u_jittered_from(w.floor_channel_dist, true) } else { c.u_jittered() }) > cal::A_BACKSWAMP_U
        && (if floor_channel { c.height_above_channel_at(w.floor_channel_level) } else { c.height_above_channel() })
            < cal::A_BACKSWAMP_H
        && d > from_backswamp
        && (1.0 - cal::A_BACKSWAMP_U) * w.floor_half_width >= 2.0 * cal::MIN_ALDER_CARR
        && c.patch_q_at(10, cal::BACKSWAMP_WAVELENGTH / k) < cal::BACKSWAMP_SHARE
    {
        let peat = w.floor_half_width > cal::A_PEAT_HALF_WIDTH_K * k
            && w.channel_gradient < cal::A_PEAT_GRADIENT
            && c.patch_q_at(5, cal::BACKSWAMP_WAVELENGTH / k) < cal::A_PEAT_SHARE;
        let s = if zone == Zone::HERB_FRINGE { Zone::NONE } else { zone };
        return result::of(
            Some(if peat { HabitatBiome::FEN } else { HabitatBiome::ALDER_CARR }),
            s,
            Association::BACKSWAMP,
        );
    }
    result::of(Some(HabitatBiome::ELM_ASH_FOREST), zone, Association::TYPICAL)
}

/// Class B (§4.2): bank tall herbs, willows, ash-alder riparian forest, alder carr on wide floors, spring areas.
fn class_b(c: &Column, d: f64, channel_width: f64) -> i32 {
    let w = c.w;
    let k = c.k;
    let f = c.jitter();
    let herbs = width(cal::MIN_TALL_HERBS, jmath::max(cal::B_HERBS_K * k, cal::B_HERBS_W * channel_width), f);
    let mut zone = Zone::NONE;
    if d <= herbs {
        zone = Zone::TALL_HERBS;
    } else if c.wr() >= cal::B_WILLOWS_WR && c.sandy() && d <= cal::B_WILLOWS_K * k * f {
        zone = Zone::RIVERSIDE_WILLOWS;
    } else if c.classifier.mode == Mode::PRESENT_DAY
        && d >= cal::B_TREE_ROW_FROM_K * k
        && d <= cal::B_TREE_ROW_TO_K * k * f
    {
        zone = Zone::TREE_ROW;
    }
    if c.is_spring_area() && c.H < cal::H_ASH_ALDER_RIPARIAN {
        // The spring area keeps its zone in both modes (S8: the tree row does not replace it).
        return result::of(
            Some(HabitatBiome::ASH_ALDER_FOREST),
            if zone == Zone::NONE || zone == Zone::TREE_ROW { Zone::SPRING_AREA } else { zone },
            Association::SPRING_FED,
        );
    }
    if !c.on_valley_floor() {
        // Narrow floor (or none): riparian forest by the bank in a belt of at least 6 blocks (E11), low above the water.
        if d <= cal::MIN_ASH_ALDER
            && c.H < cal::H_ASH_ALDER_RIPARIAN
            && !c.w.soft_channel_level.is_nan()
            && c.H - c.w.soft_channel_level <= cal::SEEP_HL
        {
            return result::of(Some(HabitatBiome::ASH_ALDER_FOREST), zone, Association::TYPICAL);
        }
        return on_slope(c, zone);
    }
    let mut ash_alder =
        jmath::min(cal::B_ASH_ALDER_MAX_K * k, jmath::max(cal::B_ASH_ALDER_MIN_K * k, cal::B_ASH_ALDER_W * channel_width));
    if c.w_outwash_plain > 0.5 {
        ash_alder =
            jmath::clamp(ash_alder, cal::B_ASH_ALDER_OUTWASH_PLAIN_MIN_K * k, cal::B_ASH_ALDER_OUTWASH_PLAIN_MAX_K * k);
    }
    ash_alder = width(cal::MIN_ASH_ALDER, ash_alder, f);
    if d <= ash_alder && c.H < cal::H_ASH_ALDER_RIPARIAN {
        return result::of(Some(HabitatBiome::ASH_ALDER_FOREST), zone, Association::TYPICAL);
    }
    let from_alder_carr = jmath::max(cal::B_ALDER_CARR_D_K * k, cal::B_ALDER_CARR_D_W * channel_width) * f;
    // Alder carr only on a floor with room for patches wider than 10 blocks beyond the riparian forest (E11).
    if w.floor_half_width > cal::B_ALDER_CARR_HALF_WIDTH_K * k
        && w.floor_half_width - from_alder_carr >= 2.0 * cal::MIN_ALDER_CARR
        && d > from_alder_carr
        && c.H < cal::H_ALDER_CARR
        && (c.substrate == Substrate::PEAT
            || (c.height_above_channel() < cal::B_ALDER_CARR_H || c.u_jittered() > cal::B_ALDER_CARR_U)
                && c.patch_q_at(6, cal::ALDER_CARR_PATCH_WAVELENGTH / k) < cal::B_ALDER_CARR_SHARE)
    {
        let s = if zone == Zone::NONE && d < from_alder_carr + cal::B_WILLOW_CARR_K * k { Zone::WILLOW_CARR } else { zone };
        return result::of(Some(HabitatBiome::ALDER_CARR), s, Association::TYPICAL);
    }
    // Small watercourse on the wide floor of a large valley: beyond it, the rest of that floor.
    if w.floor_half_width > cal::WIDE_FLOOR_K * k
        && c.w_lowland >= cal::CLASS_LOWLAND_WEIGHT
        && w.stream_order >= cal::WIDE_FLOOR_ORDER
    {
        return rest_of_floor(c, d, channel_width, zone, false);
    }
    // Floor margin: zonal site.
    result::of_zone(zone)
}

/// Class C (§4.3): gravel bar, montane willow scrub, gray alder forest, streamside tall herbs, spring fens.
fn class_c(c: &Column, d: f64, channel_width: f64) -> i32 {
    let w = c.w;
    let k = c.k;
    let f = c.jitter();
    let h = c.H;
    let wr = c.wr();
    let mut zone = Zone::NONE;
    if w.convex_bank
        && wr >= cal::C_GRAVEL_BAR_WR
        && d <= channel_width * f
        && h >= cal::C_GRAVEL_BAR_H_FROM
        && h <= cal::C_GRAVEL_BAR_H_TO
    {
        if let Some(b) = band(channel_width, HabitatBiome::WILLOW_SCRUB) {
            return result::of(Some(b), Zone::GRAVEL_BAR, Association::TYPICAL);
        }
        zone = Zone::GRAVEL_BAR;
    } else if wr >= cal::C_WILLOW_SCRUB_WR
        && d <= width(cal::MIN_WILLOW_SCRUB, channel_width, f)
        && h <= cal::C_WILLOW_SCRUB_H
    {
        if let Some(b) = band(jmath::max(cal::MIN_WILLOW_SCRUB, channel_width), HabitatBiome::WILLOW_SCRUB) {
            return result::of(Some(b), Zone::WILLOW_SCRUB, Association::TYPICAL);
        }
        zone = Zone::WILLOW_SCRUB;
    }
    let alder = species_ranges::gray_alder(c.O, c.P);
    let headwaters = c.is_spring_area();
    if (headwaters || c.valley_slope() && c.dgw() <= cal::C_SPRING_FEN_DGW)
        && h >= cal::C_SPRING_FEN_H_FROM
        && h <= cal::C_SPRING_FEN_H_TO
        && alder
    {
        return result::of(
            Some(HabitatBiome::GRAY_ALDER_FOREST),
            if zone == Zone::NONE && headwaters { Zone::SPRING_AREA } else { zone },
            Association::SPRING_FEN,
        );
    }
    if headwaters && h < cal::H_ASH_ALDER_RIPARIAN {
        return result::of(
            Some(HabitatBiome::ASH_ALDER_FOREST),
            if zone == Zone::NONE { Zone::SPRING_AREA } else { zone },
            Association::SPRING_FED,
        );
    }
    if !c.on_valley_floor() {
        return on_slope(c, zone);
    }
    // Step H (Z9): the floor half-width jitters by ±20% with a noise of 150 m·k, and the riparian belt tapers.
    let half_width =
        w.floor_half_width * (1.0 + cal::WIDTH_JITTER * c.jitter_noise(16, cal::FERTILITY_JITTER_WAVELENGTH));
    let narrow = cal::C_NARROW_FLOOR_K * k;
    let whole_floor = cal::C_WHOLE_FLOOR_K * k;
    if h > cal::C_GRAY_ALDER_H || half_width < 0.75 * narrow {
        // High up and in narrow V-shaped valleys: zonal forest down to the bank, tall herbs by the water.
        if zone == Zone::NONE && d <= width(cal::C_HERBS_MIN, cal::C_HERBS_W * channel_width, f) {
            zone = Zone::MONTANE_TALL_HERBS;
        }
        return result::of_zone(zone);
    }
    let gray_alder_band = jmath::min(
        cal::C_GRAY_ALDER_MAX_K * k,
        jmath::max(cal::C_GRAY_ALDER_MIN_K * k, cal::C_GRAY_ALDER_W * channel_width),
    ) * f;
    // The whole floor on narrow floors (fading out up to 1.25 times C_WHOLE_FLOOR_K·k), the belt by the channel on
    // wider ones; around the narrow floor limit the belt grows from 0.
    let whole = 1.0 - noise::smoothstep(whole_floor, 1.25 * whole_floor, half_width);
    // The whole floor reaches as far as the floor margin or a mouth funnel of the terrain floor.
    let floor_reach = jmath::max(cal::FLOOR_MIN_K * k, 2.0 * half_width);
    let band = (gray_alder_band + jmath::max(0.0, floor_reach - gray_alder_band) * whole)
        * noise::smoothstep(0.75 * narrow, narrow, half_width);
    let h_max = if c.aspect_n() { cal::C_GRAY_ALDER_H_N } else { cal::C_GRAY_ALDER_H };
    if d <= band && h <= h_max {
        if w.stream_order == 1
            && h < cal::C_CARICI_H
            && c.P >= cal::C_CARICI_P
            && half_width < whole_floor
            && c.dgw() <= cal::SEEP_DGW
        {
            return result::of(Some(HabitatBiome::ASH_ALDER_FOREST), zone, Association::CARICI_REMOTAE_FRAXINETUM);
        }
        return result::of(
            Some(if alder { HabitatBiome::GRAY_ALDER_FOREST } else { HabitatBiome::ASH_ALDER_FOREST }),
            zone,
            Association::TYPICAL,
        );
    }
    result::of_zone(zone)
}

/// Off the floor: seeps at the foot of the valley side (DGW ≤ 0.5) are ash-alder riparian forest, otherwise zonal.
fn on_slope(c: &Column, zone: Zone) -> i32 {
    if c.is_seep() {
        return result::of(Some(HabitatBiome::ASH_ALDER_FOREST), zone, Association::TYPICAL);
    }
    result::of_zone(zone)
}

// ------------------------------------------------------------------ standing water (§4.4)

fn lakes(c: &Column) -> i32 {
    let w = c.w;
    let k = c.k;
    let f = c.jitter();
    let mut s = w.s;
    let h = c.H - w.shore_level as f64 - 1.0;
    let sub = c.substrate;
    let kind = w.standing_water_kind;
    if kind == StandingWaterKind::TARN {
        // Step TT2: no reedbeds, alder carrs or shore zones by the Tatra tarns.
        return result::NONE;
    }
    if kind == StandingWaterKind::KETTLE_BOG {
        let radius = w.standing_water_radius;
        let large = radius > cal::KETTLE_BOG_RADIUS_K * k;
        if sub == Substrate::PEAT || s < 0.0 {
            if w.ombrotrophic_peat {
                return result::of(
                    Some(if large { HabitatBiome::RAISED_BOG } else { HabitatBiome::BOG_WOODLAND }),
                    Zone::NONE,
                    Association::TYPICAL,
                );
            }
            // Minerotrophic peat: a large kettle on till is a fen, others are alder carr.
            let till = c.w_moraine_plateau + c.w_old_glacial_plain > 0.5;
            return result::of(
                Some(if large && till { HabitatBiome::FEN } else { HabitatBiome::ALDER_CARR }),
                Zone::NONE,
                Association::TYPICAL,
            );
        }
        if w.ombrotrophic_peat && s <= cal::KETTLE_RING {
            return result::of(Some(HabitatBiome::BOG_WOODLAND), Zone::NONE, Association::TYPICAL);
        }
        if !w.ombrotrophic_peat && s <= cal::LAKE_ALDER_CARR_KETTLE_K * k * f && h <= cal::LAKE_ALDER_CARR_H {
            return result::of(Some(HabitatBiome::ALDER_CARR), Zone::NONE, Association::TYPICAL);
        }
        return result::NONE;
    }
    s = jmath::max(0.0, s);
    if kind == StandingWaterKind::OXBOW_LAKE {
        let reedbed = jmath::max(cal::MIN_REEDBED, cal::LAKE_OXBOW_REEDBED_K * k);
        if s <= width(cal::MIN_REEDBED, cal::LAKE_OXBOW_REEDBED_K * k, f) {
            return match band(reedbed, HabitatBiome::REEDBED) {
                Some(b) => result::of(Some(b), Zone::SHORE_REEDBED, Association::OXBOW_LAKE),
                None => result::of_zone(Zone::SHORE_REEDBED),
            };
        }
        if s <= cal::LAKE_OXBOW_WILLOW_CARR_K * k * f {
            return result::of(Some(HabitatBiome::ALDER_CARR), Zone::WILLOW_CARR, Association::OXBOW_LAKE);
        }
        if c.on_valley_floor() && c.u_jittered() > cal::LAKE_OXBOW_ALDER_CARR_U {
            return result::of(Some(HabitatBiome::ALDER_CARR), Zone::NONE, Association::OXBOW_LAKE);
        }
        return result::NONE;
    }
    let trophic = open_water::trophic_state(c);
    if trophic == TrophicState::Dystrophic {
        if s <= cal::LAKE_DYSTROPHIC_PEAT_K * k * f {
            return result::of(Some(HabitatBiome::RAISED_BOG), Zone::NONE, Association::TYPICAL);
        }
        if s <= cal::LAKE_DYSTROPHIC_BOG_WOODLAND {
            return result::of(Some(HabitatBiome::BOG_WOODLAND), Zone::NONE, Association::TYPICAL);
        }
        return result::NONE;
    }
    if trophic == TrophicState::Oligotrophic {
        // Lobelia lake: the pine forest reaches the water with a narrow belt of alder or birch.
        if s <= jmath::max(1.0, cal::LAKE_SHORE_ALDER_K * k) * f {
            return result::of_zone(Zone::SHORE_ALDERS);
        }
        return result::NONE;
    }
    let suitable_substrate = sub == Substrate::GLACIAL_TILL || sub == Substrate::PEAT || sub == Substrate::LAKE_MUD;
    let mut zone = Zone::NONE;
    if s <= width(cal::MIN_REEDBED, cal::LAKE_SHORE_REEDBED_K * k, f) && h <= cal::LAKE_SHORE_REEDBED_H {
        zone = Zone::SHORE_REEDBED;
    }
    if s <= cal::LAKE_WILLOW_CARR_K * k * f && h <= cal::LAKE_WILLOW_CARR_H && suitable_substrate {
        return result::of(
            Some(HabitatBiome::ALDER_CARR),
            if zone == Zone::NONE { Zone::WILLOW_CARR } else { zone },
            Association::TYPICAL,
        );
    }
    let alder_carr_max =
        (if kind == StandingWaterKind::KETTLE_POND { cal::LAKE_ALDER_CARR_KETTLE_K } else { cal::LAKE_ALDER_CARR_K }) * k;
    if s <= width(cal::MIN_ALDER_CARR, alder_carr_max, f)
        && h <= cal::LAKE_ALDER_CARR_H
        && c.slope < cal::LAKE_ALDER_CARR_SLOPE
        && suitable_substrate
    {
        return result::of(Some(HabitatBiome::ALDER_CARR), zone, Association::TYPICAL);
    }
    result::of_zone(zone)
}
