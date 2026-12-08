//! `Calibration`: thresholds and initial values of the habitat classifier (docs/03-m2-biomy.md §2–§5, ecology report).
//! All classification thresholds are here, except the mountain belt elevations (only in `altitudinal_belts`).
//!
//! Units: heights and depths in model meters; distances marked "·k" are multiplied by the scale's `local`
//! (REALISTIC 1, GAMEPLAY 0.5); zone minimums are in blocks (E11) and do not scale; slopes in degrees (in GAMEPLAY
//! compared with the slope in blocks, §3.2). Every value is the Java literal (integers written with `.0`).

use crate::jmath;

// ------------------------------------------------------------------ general

/// Narrowest zone belt that becomes a biome (3 quarts, i.e. biome cells of 4 blocks, Z4).
pub const BIOME_BAND: f64 = 12.0;
/// Wavelength of the zone boundary jitter noise (m·k), the middle of the 30–60 m range.
pub const BORDER_WAVELENGTH: f64 = 45.0;
/// Zone width jitter: ±20%.
pub const WIDTH_JITTER: f64 = 0.20;
/// Position jitter on the valley floor: ±0.05 u.
pub const U_JITTER: f64 = 0.05;
/// Wavelength of the patch noise (floating-leaved plants, reedbed in patches, gaps in riparian forest, backswamps) in m·k.
pub const PATCH_WAVELENGTH: f64 = 35.0;
/// Wavelength of the within-biome variant noise (lowland beech forest, heath openings) in m·k.
pub const VARIANT_WAVELENGTH: f64 = 1_500.0;

// ------------------------------------------------------------------ DGW (§3.3)

/// Typical water table depth below the smoothed terrain: OUTWASH_PLAIN, COASTLAND, OLD_GLACIAL_PLAIN, MORAINE_PLATEAU, FOOTHILLS, BESKIDS.
pub const G_OUTWASH_PLAIN: f64 = 2.5;
pub const G_COASTLAND: f64 = 1.5;
pub const G_OLD_GLACIAL_PLAIN: f64 = 3.0;
pub const G_MORAINE_PLATEAU: f64 = 4.0;
pub const G_FOOTHILLS: f64 = 5.0;
pub const G_BESKIDS: f64 = 8.0;
/// Water table gradient away from water: sand, till, flysch.
pub const I_SAND: f64 = 0.003;
pub const I_TILL: f64 = 0.01;
pub const I_FLYSCH: f64 = 0.04;
/// The water level raises the water table by this much (m).
pub const WATER_LEVEL_OFFSET: f64 = 0.3;
/// The influence of watercourses and standing water on the water table is phased in with the terrain incision
/// into a valley or hollow (rawSurface − H) from the first to the second threshold (m); always on the floor.
/// Without this, DGW jumped at the edge of the river network query range (d = +∞ beyond it), where the terrain
/// is no longer incised.
pub const INCISION_FROM: f64 = 0.5;
pub const INCISION_TO: f64 = 3.0;
/// Penalty on the water-derived water table outside a valley (m): disables the L_w + i·r term while keeping continuity.
pub const OUTSIDE_VALLEY_PENALTY: f64 = 50.0;
/// Upper limit of DGW (m).
pub const DGW_MAX: f64 = 12.0;
/// Perched water on till: terrain concavity (m) and the corresponding DGW.
pub const PERCHED_1: f64 = -1.5;
pub const PERCHED_1_DGW: f64 = 1.0;
pub const PERCHED_2: f64 = -3.0;
pub const PERCHED_2_DGW: f64 = 0.3;
/// Shore on lake mud: DGW at most this.
pub const LAKE_MUD_DGW: f64 = 0.2;

// ------------------------------------------------------------------ moisture (§3.3)

pub const DGW_DRY: f64 = 4.0;
pub const DGW_FRESH: f64 = 2.0;
pub const DGW_MOIST: f64 = 0.8;
pub const DGW_BOGGY: f64 = 0.5;
/// Dry: a dune at least this high (m) or a convexity above `DRY_CONVEXITY`.
pub const DRY_DUNE: f64 = 4.0;
pub const DRY_CONVEXITY: f64 = 2.0;

// ------------------------------------------------------------------ fertility (§3.3): shares of B, BM, LM, L in %

pub(crate) const FERTILITY_OUTWASH_PLAIN: [f64; 4] = [65.0, 31.0, 4.0, 0.0];
pub(crate) const FERTILITY_MORAINE_PLATEAU: [f64; 4] = [0.0, 10.0, 30.0, 60.0];
pub(crate) const FERTILITY_OLD_GLACIAL_PLAIN: [f64; 4] = [15.0, 25.0, 30.0, 30.0];
pub(crate) const FERTILITY_COASTLAND: [f64; 4] = [70.0, 20.0, 10.0, 0.0];
pub(crate) const FERTILITY_FOOTHILLS: [f64; 4] = [0.0, 10.0, 30.0, 60.0];
pub(crate) const FERTILITY_BESKIDS: [f64; 4] = [0.0, 15.0, 30.0, 55.0];
/// Step H (Z9): jitter of the cumulative fertility thresholds, at most this much of the richness quantile and at most
/// half of the shares on both sides of the threshold (so a share of 0 stays 0, the thresholds stay ordered and the
/// shares are kept on average). The richness comes from a noise with a 2 km·k wavelength, so without the jitter
/// the boundaries of the zonal biomes were its isolines: parallel bands that look straight within a few hundred meters.
/// 0.05 moves a boundary by about ±50 m·k.
pub const FERTILITY_JITTER: f64 = 0.05;
/// Wavelength of the fertility threshold jitter (m·k; 75 m at gameplay scale, Z9: ≥ 64 m).
pub const FERTILITY_JITTER_WAVELENGTH: f64 = 150.0;
/// Valley floor by terrain: ground at most this many meters above the water level of the nearest channel (the
/// model floor lies 1.2–2.2 m above the water level) and no farther from the channel than the floor half-width
/// (at least `FLOOR_MIN_K`·k). The model's `inFloor` flag comes from the dominant valley and is
/// sometimes cut off by a straight line where the valley changes.
pub const FLOOR_H: f64 = 2.3;
pub const FLOOR_MIN_K: f64 = 80.0;
/// Step H (open S4 problem 1): the zones and riparian forests of a watercourse only by real water, i.e. on ground at
/// most this many meters above the (soft) water level of the channels. A channel stretch that the valley does not
/// cut (dry, the water level lies 10 m and more below the ground, e.g. short headwater segments on massif domes)
/// otherwise drew belts of willows and tall herbs along a line without water. The banks of real channels lie
/// 1.2–2.3 m above the water (the model floor), dry uncut stretches mostly more than 10 m.
pub const BANK_H: f64 = 4.0;
/// Ground lower than this many meters above the water level of the nearest channel lies by a different channel
/// than the one whose floor it is on (a tributary descending in a rapid to the floor of a larger valley): the
/// `inFloor` flag then decides, and h = H − water level − 1 is undefined.
pub const OTHER_CHANNEL_H: f64 = 1.15;
/// The model valley floor lies at least this many meters above the water level of its own channel (water level for DGW).
pub const FLOOR_ABOVE_WATER_LEVEL: f64 = 1.2;
/// Share of outwash plain and coastland sands above which alluvium on valley floors gets the region's fertility instead of L.
pub const ALLUVIUM_ON_SAND: f64 = 0.5;
/// Step H, round 1 of the review: the `ALLUVIUM_ON_SAND` threshold jitters by ±this much of the weight with a
/// noise of `FERTILITY_JITTER_WAVELENGTH` m·k. The type weights change slowly (the coastal belt over
/// 2000 m·k), so the floor of every valley crossing the 0.5 isoline switched from floodplain forest to pine forest
/// along a straight line across the whole floor (e.g. parallel to the coast in `coast_lagoon_3km`).
pub const ALLUVIUM_ON_SAND_JITTER: f64 = 0.15;

// ------------------------------------------------------------------ zonal biomes (§2.1)

pub const H_DRY_PINE: f64 = 350.0;
pub const H_FRESH_PINE: f64 = 500.0;
pub const H_BOG_WOODLAND: f64 = 400.0;
pub const H_LOWLAND_BEECH: f64 = 350.0;
pub const H_ALDER_CARR: f64 = 500.0;
pub const H_ASH_ALDER_RIPARIAN: f64 = 600.0;
pub const H_WILLOW_RIPARIAN: f64 = 300.0;
/// Upland fir forest at P ≥ 0.5 in 250–650 m (lower down, pine forest and mixed forest).
pub const H_FIR_FOREST_FROM: f64 = 250.0;
pub const H_FIR_FOREST_TO: f64 = 650.0;
pub const P_FIR_FOREST: f64 = 0.5;
/// Lowland beech forest: drainage at a slope above (°) or a convexity ≥ −`BEECH_CONCAVITY`.
pub const SLOPE_BEECH: f64 = 3.0;
/// Step H: lowland beech forest is excluded only from real hollows, terrain at least this many meters below the
/// smoothed terrain (rawSurface − sBar). With the S4 limit 0 the boundary followed the sign of a field that on flat
/// ground is a few decimeters of bilinear texture of the coarse terrain grid (CoarseTerrainField) and of the
/// smoothing around kettles (circular arcs). Perched water starts at −1.5 m (`PERCHED_1`).
pub const BEECH_CONCAVITY: f64 = 0.75;
/// Step H (round 1 of the review): the fresh/moist boundary of lowland beech forest (DGW = `DGW_FRESH`)
/// jitters by ±this many meters of DGW with a noise of `FERTILITY_JITTER_WAVELENGTH` m·k. On flat ground, e.g.
/// the coastal hinterland at the terrain clamp of the shore, DGW follows the slowly changing type weights, so its
/// isoline was a ruler-straight edge of the beech forest parallel to the shore.
pub const BEECH_DGW_JITTER: f64 = 0.3;
/// The share of lowland beech forest within the beech range grows with O from this threshold to the full value.
pub const O_BEECH_FROM: f64 = 0.40;
pub const O_BEECH_TO: f64 = 0.85;
/// Highest share of beech forest among the sites that allow it. Step H: 0.85 → 0.5 together with
/// `BEECH_CONCAVITY`: flat ground now counts as drained, which doubled the lowland beech forest (REAL 3.7% → 7.2%
/// of all columns, GAMEPLAY 4.9% → 6.9%); 0.5 brings it back to about the S4 shares.
pub const BEECH_MAX: f64 = 0.5;
/// NATURAL mode: heath openings on dunes (part of the dry pine forest, ≤ 5% of the outwash plain), patches with a wavelength of 150 m·k.
pub const HEATH_SHARE_NATURAL: f64 = 0.25;
pub const HEATH_OPENING_WAVELENGTH: f64 = 150.0;

// ------------------------------------------------------------------ waterside zones (§4)

/// Watercourse classes: lowland weight, width at 1:1 scale (m), gradient (‰).
pub const CLASS_LOWLAND_WEIGHT: f64 = 0.5;
pub const CLASS_A_WR: f64 = 30.0;
/// Order 3 (dominant valley) gives class A only with a channel at least this wide (m, 1:1).
pub const CLASS_A_WR_ORDER3: f64 = 15.0;
/// Wide floor of a large valley (m·k): beyond the riparian forest of a small watercourse, the rest of the floor is elm-ash floodplain forest.
pub const WIDE_FLOOR_K: f64 = 250.0;
/// Wide floor of a large valley: a dominant valley of at least this order.
pub const WIDE_FLOOR_ORDER: i32 = 2;
pub const CLASS_GRADIENT: f64 = 3.0;
/// Zone minimums in blocks (E11).
pub const MIN_REEDBED: f64 = 2.0;
pub const MIN_WILLOW_SCRUB: f64 = 3.0;
pub const MIN_ASH_ALDER: f64 = 6.0;
pub const MIN_ALDER_CARR: f64 = 10.0;
pub const MIN_HERB_FRINGE: f64 = 2.0;
pub const MIN_TALL_HERBS: f64 = 2.0;
// Class A
pub const A_WILLOW_SCRUB_K: f64 = 8.0;
pub const A_WILLOW_SCRUB_W: f64 = 0.3;
pub const A_CONVEX_WILLOW_SCRUB_K: f64 = 15.0;
pub const A_CONVEX_WILLOW_SCRUB_W: f64 = 1.0;
pub const A_POINT_BAR_W: f64 = 0.5;
/// Point bar in patches: patch noise (wavelength 35 m·k) above the threshold (about 60% of the convex bank).
pub const A_POINT_BAR_PATCH: f64 = -0.2;
pub const A_HERB_FRINGE_K: f64 = 4.0;
pub const A_HERB_FRINGE_W: f64 = 0.05;
pub const A_D_WHITE_WILLOW_W: f64 = 1.7;
pub const A_D_WHITE_WILLOW_MIN: f64 = 30.0;
pub const A_D_WHITE_WILLOW_MAX: f64 = 300.0;
pub const A_D_POPLAR_W: f64 = 3.3;
pub const A_D_POPLAR_MIN: f64 = 80.0;
pub const A_D_POPLAR_MAX: f64 = 500.0;
pub const A_BACKSWAMP_U: f64 = 0.6;
/// Backswamps in the lower parts of the floor: h = H − water level − 1 below the threshold (m). The model floor
/// lies flat 1.2–2.2 m above the water level with noise of wavelength 90 m·k, so h of 0.2–1.2 m describes the
/// higher and lower parts of the floor (as a stand-in for η, §4). Step K8c added a finer octave of 35 m·k on the
/// lowland floors; the classifier takes it out of H (Waters.floorFine), so h still has the 90 m·k noise only. The plan used `convexity`, but it has
/// short-wave components (outwash plain undulation) and gave stripes every few meters on the floor (Z9: a biome
/// only from inputs with a wavelength ≥ 64 m).
pub const A_BACKSWAMP_H: f64 = 0.6;
/// Backswamps in patches: noise quantile with a wavelength of `BACKSWAMP_WAVELENGTH` m (without k) below the share (about 25% of the floor).
pub const BACKSWAMP_SHARE: f64 = 0.5;
pub const BACKSWAMP_WAVELENGTH: f64 = 120.0;
pub const A_BACKSWAMP_D_K: f64 = 60.0;
pub const A_BACKSWAMP_D_W: f64 = 2.0;
pub const A_PEAT_HALF_WIDTH_K: f64 = 300.0;
pub const A_PEAT_GRADIENT: f64 = 0.5;
/// Share of fen in the backswamps of wide floors (the rest is alder carr); patches with a wavelength of
/// `BACKSWAMP_WAVELENGTH` m without k, because they select the biome (Z9).
pub const A_PEAT_SHARE: f64 = 0.4;
/// Gaps in the riparian forest (HERB_FRINGE zone): patch noise below the threshold.
pub const A_GAPS: f64 = -0.5;
// Class B
pub const B_HERBS_K: f64 = 1.5;
pub const B_HERBS_W: f64 = 0.5;
pub const B_WILLOWS_WR: f64 = 15.0;
pub const B_WILLOWS_K: f64 = 20.0;
pub const B_ASH_ALDER_MAX_K: f64 = 80.0;
pub const B_ASH_ALDER_MIN_K: f64 = 15.0;
pub const B_ASH_ALDER_W: f64 = 4.0;
pub const B_ASH_ALDER_OUTWASH_PLAIN_MIN_K: f64 = 5.0;
pub const B_ASH_ALDER_OUTWASH_PLAIN_MAX_K: f64 = 25.0;
pub const B_ALDER_CARR_HALF_WIDTH_K: f64 = 60.0;
pub const B_ALDER_CARR_D_K: f64 = 20.0;
pub const B_ALDER_CARR_D_W: f64 = 4.0;
pub const B_ALDER_CARR_H: f64 = 0.45;
pub const B_ALDER_CARR_U: f64 = 0.5;
pub const B_WILLOW_CARR_K: f64 = 15.0;
pub const B_TREE_ROW_FROM_K: f64 = 3.0;
pub const B_TREE_ROW_TO_K: f64 = 10.0;
// Class C
pub const C_GRAVEL_BAR_WR: f64 = 6.0;
pub const C_GRAVEL_BAR_H_FROM: f64 = 300.0;
pub const C_GRAVEL_BAR_H_TO: f64 = 1_000.0;
pub const C_WILLOW_SCRUB_WR: f64 = 4.0;
pub const C_WILLOW_SCRUB_H: f64 = 900.0;
pub const C_GRAY_ALDER_MAX_K: f64 = 60.0;
pub const C_GRAY_ALDER_MIN_K: f64 = 10.0;
pub const C_GRAY_ALDER_W: f64 = 3.0;
pub const C_GRAY_ALDER_H: f64 = 1_000.0;
pub const C_GRAY_ALDER_H_N: f64 = 900.0;
pub const C_WHOLE_FLOOR_K: f64 = 30.0;
pub const C_NARROW_FLOOR_K: f64 = 10.0;
pub const C_HERBS_W: f64 = 0.5;
pub const C_HERBS_MIN: f64 = 1.0;
pub const C_CARICI_H: f64 = 700.0;
pub const C_CARICI_P: f64 = 0.4;
pub const C_SPRING_FEN_H_FROM: f64 = 400.0;
pub const C_SPRING_FEN_H_TO: f64 = 1_100.0;
pub const C_SPRING_FEN_DGW: f64 = 0.3;
/// Spring areas: the HEADWATERS landform covers the whole floor of the headwater section, so a spring area is
/// a belt from the channel with a width of 0–`SPRING_AREA_K`·k varying with noise (radius 10–40k), on
/// average `SPRING_AREA_SHARE` of the full belt.
pub const SPRING_AREA_K: f64 = 40.0;
pub const SPRING_AREA_SHARE: f64 = 0.3;
/// Alder carr on the wide floor of a small river: patches on this fraction of the condition (patch noise quantile
/// with a wavelength of `ALDER_CARR_PATCH_WAVELENGTH` m without the k multiplier, so that patches are at
/// least about 10 blocks wide in GAMEPLAY too).
pub const B_ALDER_CARR_SHARE: f64 = 0.45;
pub const ALDER_CARR_PATCH_WAVELENGTH: f64 = 120.0;
/// Seep at the foot of a valley side (ash-alder riparian forest): DGW at most this.
pub const SEEP_DGW: f64 = 0.5;
/// Seep only low above the watercourse: at most this many meters above the (soft) water level of the nearby channels
/// (the floor lies 1.2–2.3 m above it), in terrain incised into the valley (rawSurface − H ≥ `INCISION_FROM`).
/// The same limit holds for the bank belt of ash-alder riparian forest on a narrow floor (E11). Step H: equal to
/// `BANK_H` (S4: 5 m), because the zones of a watercourse exist only up to BANK_H above the water
/// (`Column.byWater`); a higher limit would be dead.
pub const SEEP_HL: f64 = BANK_H;
/// Spring areas in patches with a wavelength of this many meters without the k multiplier (patches select the
/// biome, Z9; with a wavelength of 35 m·k, GAMEPLAY produced islets and shreds of riparian forest narrower than
/// 6 blocks).
pub const SPRING_AREA_WAVELENGTH: f64 = 120.0;
// Lakes, kettle ponds, oxbow lakes (§4.4)
pub const LAKE_DEPTH: f64 = 5.0;
pub const LAKE_DEPTH_OXBOW: f64 = 3.0;
pub const LAKE_SUBMERGED: f64 = 1.5;
pub const LAKE_FLOATING_LEAVED_FROM: f64 = 0.8;
pub const LAKE_FLOATING_LEAVED_TO: f64 = 3.0;
/// Floating-leaved plants: share of the water surface in oxbow lakes and in bays of large lakes (patch noise quantile).
pub const LAKE_FLOATING_LEAVED_OXBOW: f64 = 0.75;
pub const LAKE_FLOATING_LEAVED_LAKE: f64 = 0.3;
pub const LAKE_REEDBED_Z: f64 = 1.5;
/// Reedbed as a biome in water: a water body with a radius (half-width) of at least this much (m·k).
pub const LAKE_REEDBED_BIOME_RADIUS_K: f64 = 50.0;
pub const LAKE_SHORE_REEDBED_K: f64 = 10.0;
pub const LAKE_SHORE_REEDBED_H: f64 = 0.3;
pub const LAKE_WILLOW_CARR_K: f64 = 30.0;
pub const LAKE_WILLOW_CARR_H: f64 = 0.8;
pub const LAKE_ALDER_CARR_K: f64 = 150.0;
pub const LAKE_ALDER_CARR_KETTLE_K: f64 = 40.0;
pub const LAKE_ALDER_CARR_H: f64 = 1.0;
pub const LAKE_ALDER_CARR_SLOPE: f64 = 3.0;
pub const LAKE_OXBOW_REEDBED_K: f64 = 15.0;
pub const LAKE_OXBOW_WILLOW_CARR_K: f64 = 35.0;
pub const LAKE_OXBOW_ALDER_CARR_U: f64 = 0.5;
/// Oxbow ring only around oxbow lakes with a half-width of at least this much (m): the model also reports a ring
/// at narrow watercourses, where no oxbow water forms (the channel bank displaces it), which produced a row of
/// identical willow carr dashes along a stream.
pub const LAKE_OXBOW_MIN: f64 = 8.0;
/// Lakes on the outwash plain: a lake hash below the threshold gives dystrophic, below the second one oligotrophic.
pub const LAKE_DYSTROPHIC: f64 = 0.3;
pub const LAKE_OLIGOTROPHIC: f64 = 0.55;
pub const LAKE_FLOATING_MAT_K: f64 = 20.0;
pub const LAKE_SHORE_ALDER_K: f64 = 5.0;
/// Reedbed of a lobelia lake in patches on 20% of the shore.
pub const LAKE_LOBELIA_REEDBED: f64 = 0.8;
pub const LAKE_DYSTROPHIC_PEAT_K: f64 = 15.0;
pub const LAKE_DYSTROPHIC_BOG_WOODLAND: f64 = 45.0;
/// Kettle bog: radius of the boundary between raised bog and bog woodland (m·k).
pub const KETTLE_BOG_RADIUS_K: f64 = 75.0;
/// Ring of bog woodland around ombrotrophic peat (deviation S2: kettle belt of 45 m).
pub const KETTLE_RING: f64 = 45.0;
// Lagoon (§4.4)
pub const LAGOON_Z: f64 = 1.5;
pub const LAGOON_PEAT_H: f64 = 0.4;
pub const LAGOON_ALDER_CARR_H: f64 = 1.0;

// ------------------------------------------------------------------ coast (§5.2, lengths · k)

pub const BEACH_B: f64 = 60.0;
pub const DUNES_D: f64 = 220.0;
pub const STRANDLINE_B: f64 = 0.35;
pub const EMBRYO_DUNE_K: f64 = 20.0;
pub const GRAY_DUNE_K: f64 = 170.0;
/// Step H (round 1 of the review): the landward end of the gray dune belt (B + D + GRAY_DUNE_K·k) jitters by
/// ±this share of GRAY_DUNE_K (at most ±100 m·k, typically a few tens of meters) with a noise of
/// `GRAY_DUNE_JITTER_WAVELENGTH` m·k, so neither the gray dunes nor the dunes running across a valley floor
/// (`Column.duneOverFloor`) end on a line parallel to the shore (±0.3 at 150 m·k still looked straight
/// across the 800 m wide floors of REAL rivers).
pub const GRAY_DUNE_JITTER: f64 = 0.6;
pub const GRAY_DUNE_JITTER_WAVELENGTH: f64 = 300.0;
pub const WINDSWEPT_PINE_K: f64 = 420.0;
pub const COASTAL_PINE_K: f64 = 2_000.0;
pub const COASTAL_PINE_H: f64 = 40.0;
/// Jitter of the crowberry pine forest boundary: ±15% (variant noise).
pub const COASTAL_PINE_JITTER: f64 = 0.15;
/// Dune shore: the `lowShore` field (1 − the share of a high shore with a cliff from the coast shape, D5 in
/// step K5b) at least this much. There: beach, foredune, gray dunes, spit and lagoon; below it: a cliff. Before K5b
/// the field was 1 − smoothstep(6, 20, hl) of the compressed relief, and a dune shore needed only 0.25 (the dune
/// hump hid below the belt terrain at low < 0.5); now the terrain of the shore is the blend of a low shore and a
/// cliff by the same share, so the midpoint separates them (docs/m2/poprawka-geometrii.md, K5b).
pub const LOW_SHORE: f64 = 0.5;
/// Step H (D5): on a dune shore the beach, white and gray dunes run across the valley floors of the rivers that reach
/// the sea, up to the jittered end of the gray dune belt (`GRAY_DUNE_JITTER`), and only the river mouth
/// itself, at most max(MOUTH_K·k, MOUTH_W·W) from the channel (±20%, noise of 150 m·k), keeps the waterside zones.
/// The low hinterland of D5 lies at the level of the river floors, so before this rule the floodplain forests reached
/// the beach on 15% of the dune shores (floors up to 800 m wide). Behind the dune belt the floors keep the waterside
/// zones: the floor surface there is the terrain clamp of the shore (2.000 m), so the height thresholds of the
/// lagoon hinterland would cut it along straight lines.
pub const MOUTH_K: f64 = 30.0;
pub const MOUTH_W: f64 = 1.5;
pub const CLIFF_H: f64 = 8.0;
pub const CLIFF_TOP_K: f64 = 20.0;
pub const CLIFF_WINDSWEPT_FOREST_K: f64 = 150.0;
/// Shingle beach below a cliff: terrain before incision higher than this (m).
pub const SHINGLE_BEACH_RAW: f64 = 8.0;

// ------------------------------------------------------------------ PRESENT_DAY mode (§2.2, column D, §4.5): forest mask (S8)

/// Noise F of the forest mask: long and short octave (m·k), weight of the short one, edge noise (m·k) and its weight.
pub const F_WAVELENGTH: f64 = 6_000.0;
pub const F_FINE_WAVELENGTH: f64 = 2_000.0;
pub const F_FINE: f64 = 0.5;
pub const F_EDGE_WAVELENGTH: f64 = 300.0;
pub const F_EDGE: f64 = 0.08;
/// Woodlot octave of F (round 1 of the S8 review, new salt `habitat.forest_cover.woodlots`): wavelength (m·k) and
/// weight. Small woods between the fields, and enough variation of F within a few hundred meters that the forest edges
/// follow F and not the site boundaries.
pub const F_WOODLOT_WAVELENGTH: f64 = 600.0;
pub const F_WOODLOT: f64 = 0.6;
/// Step S8c (rule Z10): two edge octaves of F, wavelengths in blocks (the same in both scales, like the ramp widths of
/// `ForestCover.rise`) and weights. The short one is a new field with a new salt
/// (`habitat.forest_cover.edge_fine`), the middle one the same field shifted in coordinates. Where F and P_forest
/// are both smooth over hundreds of meters, the contour F = P_forest followed the slower of them as a long, almost
/// straight arc (the example of the S10 review: a contour of the altitude jitter of the mountain P_forest, which changes
/// there by about 0.001 per block, while F changed by 0.0003). The octaves bend it into bays and tongues of 10–30 blocks
/// (36 blocks: edge pixels on straight stretches of the realistic scale 22.9% → 9.6%, `ForestEdgeShapeTest`; at
/// 64 m·k as first tried 22.5%) and of 30–60 blocks (110 blocks: the bends that the tree ecotone of the edge does not
/// smooth away, visible in the game); steep P_forest ramps keep their place. The quantile table includes both octaves
/// (the distribution of the sum does not depend on the wavelengths), so F stays uniform.
pub const F_EDGE_FINE_WAVELENGTH: f64 = 36.0;
pub const F_EDGE_FINE: f64 = 0.12;
pub const F_EDGE_MID_WAVELENGTH: f64 = 110.0;
pub const F_EDGE_MID: f64 = 0.15;
/// Blends of P_forest across the moisture thresholds (round 1 of the S8 review): half-width of the DGW band (m) and the
/// jitter of DGW (m) by the context noise (new salt `habitat.forest_cover.context`).
pub const P_DGW_BAND: f64 = 0.7;
pub const P_DGW_JITTER: f64 = 0.4;
/// Blend of P_forest from the alder carr to the moist fertile site over the jittered DGW (m), round 1 of the S8 review.
pub const P_CARR_DGW_FROM: f64 = 0.3;
pub const P_CARR_DGW_TO: f64 = 1.3;
/// P_forest of the dry, fresh and moist zonal site types (BiomeSharesTest, step S8; recalibrated in round 2 of the S8
/// review, when P_forest of dry land became one function of the fertility and DGW blends for every zonal and mountain
/// forest). Boggy sites take the moist value (poor) or blend down to the alder carr (fertile).
pub const P_DRY_CONIFEROUS: f64 = 0.9;
pub const P_FRESH_CONIFEROUS: f64 = 0.85;
pub const P_MOIST_CONIFEROUS: f64 = 0.8;
pub const P_FRESH_MIXED_CONIFEROUS: f64 = 0.3;
pub const P_FRESH_MIXED_BROADLEAVED: f64 = 0.3;
pub const P_MOIST_MIXED_BROADLEAVED: f64 = 0.5;
pub const P_FRESH_BROADLEAVED: f64 = 0.12;
pub const P_MOIST_BROADLEAVED: f64 = 0.35;
/// P_forest of the floodplain forests, alder carr, coast and mountain forests.
pub const P_WILLOW_POPLAR: f64 = 0.1;
pub const P_ELM_ASH: f64 = 0.08;
pub const P_ASH_ALDER: f64 = 0.09;
pub const P_ALDER_CARR: f64 = 0.1;
pub const P_COASTAL_PINE: f64 = 0.9;
pub const P_MONTANE_SPRUCE: f64 = 0.9;
pub const P_MONTANE_BEECH: f64 = 0.8;
pub const P_MOUNTAIN_FLOOR: f64 = 0.15;
pub const P_GRAY_ALDER: f64 = 0.09;
/// Step TT3: P_forest of the forests of the Tatra national park (the PRESENT_DAY mode): the natural forest of the regle
/// with the clearings of the pastures (about 7%), and on the valley floors with their glades.
pub(crate) const P_TATRA_PARK: f64 = 0.93;
pub(crate) const P_TATRA_PARK_FLOOR: f64 = 0.55;
/// Factor of P_forest of the poor sites (B, BM) outside the outwash plain (by its type weight).
pub const P_SAND_OUTSIDE_OUTWASH: f64 = 0.75;
/// Foothills: P_forest of a gentle slope (the steep ones by the context).
pub const P_FOOTHILLS: f64 = 0.23;
/// Context: P_forest moves towards P_STEEP by the steepness, a smoothstep of the slope (° in blocks) from P_SLOPE_FROM
/// to P_SLOPE_TO; at least P_MORAINE_DUNE on end moraines and inland dunes and P_VALLEY_SIDE on valley sides.
pub const P_SLOPE_FROM_GAMEPLAY: f64 = 12.0;
pub const P_SLOPE_TO_GAMEPLAY: f64 = 35.0;
pub const P_STEEP: f64 = 0.8;
pub const P_SLOPE_FROM: f64 = 8.0;
pub const P_SLOPE_TO: f64 = 25.0;
pub const P_MORAINE_DUNE: f64 = 0.5;
pub const P_VALLEY_SIDE: f64 = 0.3;
pub const P_VALLEY_SIDE_GAMEPLAY: f64 = 0.1;
/// Valley side context (round 1 of the S8 review): it grows with the incision below the pre-valley terrain from FROM to
/// TO m, the incision jittered by ±JITTER m; its strength along the valley is a smoothstep of the quantile of the
/// context noise of BREAK_WAVELENGTH m·k from 1 − STRETCHES − BREAK_BLEND to 1 − STRETCHES + BREAK_BLEND.
pub const P_VALLEY_INCISION_FROM: f64 = 1.0;
pub const P_VALLEY_INCISION_TO: f64 = 6.0;
pub const P_VALLEY_INCISION_JITTER: f64 = 1.0;
pub const P_VALLEY_SIDE_BREAK_WAVELENGTH: f64 = 700.0;
pub const P_VALLEY_SIDE_STRETCHES: f64 = 0.6;
pub const P_VALLEY_SIDE_BREAK_BLEND: f64 = 0.3;
/// Round 2 of the S8 review: horizontal scale of the P_forest transitions. Each blend is widened by the rise of the
/// ground over P_EDGE_WIDTH_K m and moved by up to the rise over P_EDGE_SHIFT_K m (m, i.e. blocks, in both scales)
/// with a context noise of P_EDGE_SHIFT_WAVELENGTH m·k; on a valley side the gradient is the height above the floor
/// margin over the distance beyond the floor edge (at least P_SIDE_MIN_RUN_K m·k), at most P_SIDE_MAX_GRADIENT.
pub const P_EDGE_WIDTH_K: f64 = 30.0;
pub const P_EDGE_SHIFT_K: f64 = 40.0;
pub const P_EDGE_SHIFT_WAVELENGTH: f64 = 150.0;
pub const P_SIDE_MIN_RUN_K: f64 = 5.0;
pub const P_SIDE_MAX_GRADIENT: f64 = 0.6;
/// Round 2 of the S8 review: half-width of the P_forest blend across the fertility thresholds, in richness r.
pub const P_FERTILITY_BAND: f64 = 0.05;
/// Round 2 of the S8 review: the inland dune context grows with the dune height from P_DUNE_FROM to P_DUNE_TO m.
pub const P_DUNE_FROM: f64 = 2.0;
pub const P_DUNE_TO: f64 = 6.0;
/// Round 1 of the S8c review: the inland dune landform (coniferous class, dry site) as a weight in the mask. Half-width
/// (m) of the blend over the dune height around the landform threshold, and the shift (m·k) of the point where the dune
/// height is read; half-widths (m) of the dry site blends over the dune height and the convexity around
/// `DRY_DUNE` and `DRY_CONVEXITY`.
pub const P_INLAND_DUNE_BAND: f64 = 3.0;
pub const P_INLAND_DUNE_SHIFT_K: f64 = 60.0;
pub const P_DRY_DUNE_BAND: f64 = 1.0;
pub const P_DRY_CONVEXITY_BAND: f64 = 0.5;
/// Round 2 of the S8 review: P_forest in the mountains by altitude, blended in by the mountain weight from W_FROM to
/// W_TO; P_FOOTHILLS below H_FROM m, P_MONTANE_BEECH at H_TO m, P_MONTANE_SPRUCE above the upper montane belt, the
/// altitude jittered by ±H_JITTER m.
pub const P_MOUNTAIN_W_FROM: f64 = 0.35;
pub const P_MOUNTAIN_W_TO: f64 = 0.65;
pub const P_MOUNTAIN_H_FROM: f64 = 350.0;
pub const P_MOUNTAIN_H_TO: f64 = 700.0;
pub const P_MOUNTAIN_H_JITTER: f64 = 60.0;
/// Round 2 of the S8 review: floor margin. Dry land P_forest rises from P_FLOOR_MARGIN (fertile sites; poor ones
/// P_FLOOR_MARGIN_POOR) over P_FLOOR_MARGIN_H m plus the
/// rise over P_FLOOR_MARGIN_WIDTH_K m above FLOOR_H over the water level, the start moved up the side by up to
/// P_FLOOR_MARGIN_JITTER m plus the rise over P_FLOOR_MARGIN_SHIFT_K m;
/// only in a valley, by the incision from P_FLOOR_MARGIN_INCISION_FROM to _TO m.
pub const P_FLOOR_MARGIN: f64 = 0.1;
pub const P_FLOOR_MARGIN_POOR: f64 = 0.4;
pub const P_FLOOR_MARGIN_H: f64 = 0.5;
pub const P_FLOOR_MARGIN_JITTER: f64 = 0.5;
pub const P_FLOOR_MARGIN_INCISION_FROM: f64 = 0.5;
pub const P_FLOOR_MARGIN_INCISION_TO: f64 = 2.5;
pub const P_FLOOR_MARGIN_WIDTH_K: f64 = 20.0;
pub const P_FLOOR_MARGIN_SHIFT_K: f64 = 20.0;
/// Round 2 of the S8 review: gray alder forest, P_forest falls from the strip over this many strip widths.
pub const D_GRAY_ALDER_RAMP: f64 = 0.75;
/// Gray alder forest (§4.5): the strip by the stream that always stays (clamp(W·2, 5k, 20k) with the zone jitter), and
/// meadows beyond it on floors wider than D_STREAM_MEADOW_FLOOR_K·k below D_STREAM_MEADOW_H m.
pub const D_GRAY_ALDER_STRIP_W: f64 = 2.0;
pub const D_GRAY_ALDER_STRIP_MIN_K: f64 = 5.0;
pub const D_GRAY_ALDER_STRIP_MAX_K: f64 = 20.0;
pub const D_STREAM_MEADOW_FLOOR_K: f64 = 80.0;
pub const D_STREAM_MEADOW_H: f64 = 900.0;

// ------------------------------------------------------------------ PRESENT_DAY mode (§2.2, column D): non-forest biome

/// Variant quantile below the threshold: riparian forest → wet meadow (otherwise arable land), alder carr → wet meadow (otherwise fen).
pub const D_RIPARIAN_MEADOW: f64 = 0.5;
pub const D_ALDER_CARR_MEADOW: f64 = 0.7;
/// Fresh and moist pine forests: arable land (fresh) or wet meadow (moist) below the threshold, otherwise heath or arable land.
pub const D_PINE_ARABLE: f64 = 0.6;
/// Moist broadleaved and mixed broadleaved sites (Lw, LMw, LMb, Ol): wet meadow below the threshold, otherwise drained
/// arable land (round 1 of the S8 review: with all of them meadows, the meadows took about a fifth of the land).
pub const D_MOIST_MEADOW: f64 = 0.5;
/// Other sites: arable land where the parcel quantile lies below the threshold, otherwise hay meadow; on flat ground
/// (slope below `D_ARABLE_SLOPE`°, in GAMEPLAY `D_ARABLE_SLOPE_GAMEPLAY`° in blocks, as the slope context)
/// `D_ARABLE`, on slopes `D_ARABLE_STEEP` (round 1 of the S8 review: before it all slopes were meadows).
pub const D_ARABLE: f64 = 0.94;
pub const D_ARABLE_STEEP: f64 = 0.4;
pub const D_ARABLE_SLOPE: f64 = 5.0;
pub const D_ARABLE_SLOPE_GAMEPLAY: f64 = 8.0;
/// Round 1 of the S8 review: wavelength of the parcel noise of the arable land / hay meadow choice (m·k), and the jitter
/// of the slope threshold (°) with its wavelength (m·k).
pub const D_PARCEL_WAVELENGTH: f64 = 400.0;
pub const D_ARABLE_SLOPE_JITTER: f64 = 2.0;
pub const D_ARABLE_SLOPE_JITTER_WAVELENGTH: f64 = 200.0;

// ------------------------------------------------------------------ ranges (§9)

pub const BEECH_O: f64 = 0.40;
pub const BEECH_P: f64 = 0.40;
pub const FIR_P: f64 = 0.50;
pub const FIR_H: f64 = 1_250.0;
pub const SPRUCE_O: f64 = 0.30;
pub const SPRUCE_P: f64 = 0.50;
pub const HORNBEAM_H: f64 = 600.0;
pub const HORNBEAM_H_S: f64 = 700.0;
pub const GRAY_ALDER_P: f64 = 0.50;
pub const GRAY_ALDER_O: f64 = 0.30;
pub const SESSILE_OAK_O: f64 = 0.35;
pub const SESSILE_OAK_P: f64 = 0.40;
pub const SESSILE_OAK_H: f64 = 600.0;
pub const LARCH_P_FROM: f64 = 0.50;
pub const LARCH_P_TO: f64 = 0.80;
pub const LARCH_H_FROM: f64 = 250.0;
pub const LARCH_H_TO: f64 = 650.0;
pub const IVY_O: f64 = 0.45;
pub const IVY_P: f64 = 0.50;
pub const YEW_O: f64 = 0.6;
pub const YEW_P: f64 = 0.6;

// ------------------------------------------------------------------ slope at gameplay scale

/// Derivative of the gameplay-scale vertical mapping (blocks per meter) at elevation `meters`:
/// blocks = 1.89 · m^0.742 (`VerticalScale.GAMEPLAY`). The slope in blocks is tan(slope) · this factor (§3.2).
pub fn gameplay_blocks_per_meter(meters: f64) -> f64 {
    let m = jmath::max(1.0, meters);
    1.89 * 0.742 * m.powf(0.742 - 1.0)
}
