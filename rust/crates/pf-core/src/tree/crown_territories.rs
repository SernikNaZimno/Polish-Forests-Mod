//! `CrownTerritories`, `CrownTerritory` and `Vacancies` (step V5, decision PW-9 a): every kept candidate of the trunk
//! pattern that grows a tree owns the cell of a power diagram of its layer, clipped to a disc of its reach; vacant
//! candidates and canopy gaps are markers the crowns next to them lean over. Positions are columns and weights integers
//! in sixteenths of a block squared, so the ownership of a column is an exact comparison.
//!
//! `Session.trunks()` and `Session.rootKinds()` are [`Session::trunks`]: one view implementing both [`Trunks`] and
//! [`RootKinds`].

use super::root_plan::{self, RootKinds};
use super::stand_map::{AgeClass, CrownLayer, StandMap};
use super::tree_request::Trunks;
use std::cell::RefCell;
use crate::jmath;
use crate::memo::MemoTable;
use crate::noise::{self, Noise};
use crate::stand::tree_stand_plan::Candidates;
use std::collections::HashMap;
use std::sync::Arc;

/// Salt of the crown hash (rule ZW-2).
pub const SALT: &str = "feature.tree.crown";
/// Largest distance of a territory column from its trunk (blocks).
pub const MAX_REACH: i32 = 16;
/// Distance up to which two trunks can share a column: twice [`MAX_REACH`].
pub const SEARCH: i32 = 2 * MAX_REACH;
/// Reach of a tree next to a marker, as a multiple of its crown radius.
pub const EDGE_REACH: f64 = 1.5;
/// Least and largest factor of the crown radius jitter.
pub const JITTER_MIN: f64 = 0.85;
pub const JITTER_MAX: f64 = 1.2;

/// Crown radius (blocks) by layer and age class.
const RADIUS: [[f64; 3]; 3] = [[3.5, 5.5, 7.0], [2.5, 3.5, 4.5], [1.0, 1.5, 2.0]];
/// Shares of the canopy and the subcanopy among the candidates by stand (managed, natural) and age class.
const SHARES: [[[f64; 2]; 3]; 2] = [[[0.95, 0.05], [0.85, 0.10], [0.80, 0.10]], [[0.70, 0.25], [0.35, 0.58], [0.30, 0.64]]];
const R: i32 = MAX_REACH;
const ROWS: usize = (2 * R + 1) as usize;
const LAYER_SALT: i64 = 1;
const RADIUS_SALT: i64 = 2;
const TILE_CACHE_BITS: u32 = 12;

/// Kept trunk candidates that grow no tree, the markers of the crown territories.
pub trait Vacancies {
    /// Whether the kept candidate at column (x, z) grows no tree (exact; asked about the trunk's own chunk only).
    fn vacant(&self, x: i32, z: i32) -> bool;

    /// Whether the kept candidate at column (x, z) surely grows no tree whatever its habitat code; must imply
    /// [`Vacancies::vacant`]. None by default.
    fn surely_vacant(&self, _x: i32, _z: i32) -> bool {
        false
    }
}

/// A kept candidate as a site of the diagrams: its column, layer, age class, crown radius and whether it stands in a
/// canopy gap; `weight` and `edge_weight` are the squared radius and the squared edge reach in sixteenths.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Site {
    pub x: i32,
    pub z: i32,
    pub layer: CrownLayer,
    pub age: AgeClass,
    pub natural: bool,
    pub radius: f32,
    pub gap: bool,
    pub weight: i32,
    pub edge_weight: i32,
}

impl Site {
    /// Whether this site precedes the other one when their powers are equal.
    fn before(&self, o: &Site) -> bool {
        if self.x != o.x { self.x < o.x } else { self.z < o.z }
    }
}

/// The crown territories of a world: a pure function of the seed and the stand map.
pub struct CrownTerritories {
    world_seed: i64,
    crown: Noise,
    stands: Arc<dyn StandMap>,
    tile_cache: MemoTable<(i64, Arc<[Site]>)>,
}

impl CrownTerritories {
    pub fn new(world_seed: i64, stands: Arc<dyn StandMap>) -> Self {
        CrownTerritories {
            world_seed,
            crown: Noise::new(world_seed).derive(SALT),
            stands,
            tile_cache: MemoTable::new(TILE_CACHE_BITS),
        }
    }

    /// The stand map of the territories.
    pub fn stands(&self) -> &dyn StandMap {
        &*self.stands
    }

    /// Site of the candidate at column (x, z) (whether or not a candidate stands there): a pure function.
    pub fn site(&self, x: i32, z: i32) -> Site {
        let age = self.stands.age_class(x, z);
        let natural = self.stands.natural(x, z);
        let gap = self.stands.canopy_gap(x, z);
        let layer = if gap {
            CrownLayer::REGENERATION
        } else {
            let s = SHARES[natural as usize][age.ordinal()];
            let u = self.crown.unit(x as i64, z as i64, LAYER_SALT);
            if u < s[0] {
                CrownLayer::CANOPY
            } else if u < s[0] + s[1] {
                CrownLayer::SUBCANOPY
            } else {
                CrownLayer::REGENERATION
            }
        };
        let jitter = JITTER_MIN + (JITTER_MAX - JITTER_MIN) * self.crown.unit(x as i64, z as i64, RADIUS_SALT);
        let radius = jmath::min(MAX_REACH as f64 / EDGE_REACH, RADIUS[layer.ordinal()][age.ordinal()] * jitter);
        let weight = jmath::round(16.0 * radius * radius) as i32;
        let edge_weight = jmath::round(16.0 * EDGE_REACH * EDGE_REACH * radius * radius) as i32;
        Site { x, z, layer, age, natural, radius: radius as f32, gap, weight, edge_weight }
    }

    /// A working state for one thread (exact vacancies in the trunk's chunk, sure ones within radius 1).
    pub fn session(&self) -> Session<'_> {
        Session::new(self, 0, 1)
    }

    /// A session with the exact vacancies within `exact_chunks` and the sure ones within `sure_chunks` (tests).
    pub fn session_with(&self, exact_chunks: i32, sure_chunks: i32) -> Session<'_> {
        Session::new(self, exact_chunks, sure_chunks)
    }
}

/// The columns of row dz of a territory (bit dx + [`MAX_REACH`]) within the disc of `reach16` that the trunk wins
/// against every pair partner i < m (step OP2: one half-line per partner, in exact integers).
#[allow(clippy::too_many_arguments)]
pub fn row(dz: i32, span: i32, reach16: i64, px: &[i32], pz: &[i32], pa: &[i32], pb: &[i32], p_first: &[bool], m: usize) -> i64 {
    let q = reach16 - 16 * dz as i64 * dz as i64;
    if q < 0 {
        return 0;
    }
    let most = q / 16;
    let mut r = (most as f64).sqrt() as i64;
    while r * r > most {
        r -= 1;
    }
    while (r + 1) * (r + 1) <= most {
        r += 1;
    }
    let mut lo = (-span as i64).max(-r);
    let mut hi = (span as i64).min(r);
    let mut i = 0;
    while i < m && lo <= hi {
        let a = 32 * px[i] as i64;
        let mut k = 16 * (px[i] as i64 * px[i] as i64 + pz[i] as i64 * pz[i] as i64) + pa[i] as i64
            - pb[i] as i64
            - 32 * pz[i] as i64 * dz as i64;
        if !p_first[i] {
            k -= 1;
        }
        if a > 0 {
            hi = hi.min(k.div_euclid(a));
        } else if a < 0 {
            lo = lo.max(-k.div_euclid(-a));
        } else if k < 0 {
            return 0;
        }
        i += 1;
    }
    if lo > hi {
        return 0;
    }
    let bits = if hi - lo + 1 == 64 { -1i64 } else { (1i64 << (hi - lo + 1)) - 1 };
    bits << (lo + R as i64)
}

/// A working state for one thread: the memo of the candidate pattern and the sites around the chunks asked about. The
/// results never depend on what the session was asked before.
pub struct Session<'a> {
    crowns: &'a CrownTerritories,
    candidates: Candidates,
    tiles: HashMap<i64, Arc<[Site]>>,
    kept_masks: HashMap<i64, i64>,
    px: Vec<i32>,
    pz: Vec<i32>,
    pa: Vec<i32>,
    pb: Vec<i32>,
    p_first: Vec<bool>,
    exact_chunks: i32,
    sure_chunks: i32,
    edge: bool,
}

/// A view of a session: the kept candidates as [`Trunks`] and their root kinds as [`RootKinds`].
pub struct SessionTrunks<'s, 'a> {
    session: RefCell<&'s mut Session<'a>>,
}

impl Trunks for SessionTrunks<'_, '_> {
    fn trunk(&self, x: i32, z: i32) -> bool {
        self.session.borrow().candidate(x, z)
    }

    fn for_each(&self, min_x: i32, min_z: i32, max_x: i32, max_z: i32, visitor: &mut dyn FnMut(i32, i32)) {
        self.session.borrow_mut().for_each_trunk(min_x, min_z, max_x, max_z, visitor);
    }
}

impl RootKinds for SessionTrunks<'_, '_> {
    fn kind(&self, x: i32, z: i32) -> i32 {
        match self.session.borrow_mut().candidate_site(x, z) {
            None => root_plan::FLARES,
            Some(s) => root_plan::kind_of(s.layer, s.age),
        }
    }
}

const MAX_TILES: usize = 256;
const TILE_REACH: i32 = SEARCH / 16;

impl<'a> Session<'a> {
    fn new(crowns: &'a CrownTerritories, exact_chunks: i32, sure_chunks: i32) -> Self {
        Session {
            crowns,
            candidates: Candidates::new(crowns.world_seed),
            tiles: HashMap::new(),
            kept_masks: HashMap::new(),
            px: Vec::new(),
            pz: Vec::new(),
            pa: Vec::new(),
            pb: Vec::new(),
            p_first: Vec::new(),
            exact_chunks,
            sure_chunks,
            edge: false,
        }
    }

    /// Whether the column (x, z) holds a kept candidate of the M2 pattern.
    pub fn candidate(&self, x: i32, z: i32) -> bool {
        self.candidates.kept(x, z)
    }

    /// The kept candidates in [minX, maxX] × [minZ, maxZ] as the trunks of the tree planner, in the order of the cells.
    pub fn for_each_trunk(&mut self, min_x: i32, min_z: i32, max_x: i32, max_z: i32, visitor: impl FnMut(i32, i32)) {
        self.candidates.for_each_masked(min_x, min_z, max_x, max_z, visitor, &mut self.kept_masks);
    }

    /// The session as the trunks of the tree and root planners and the kinds of the root planner (`Session.trunks()`,
    /// `Session.rootKinds()`).
    pub fn trunks(&mut self) -> SessionTrunks<'_, 'a> {
        SessionTrunks { session: RefCell::new(self) }
    }

    /// Sites of the kept candidates of the chunk, memoized in the session and in the cache shared by the sessions.
    pub fn tile(&mut self, chunk_x: i32, chunk_z: i32) -> Arc<[Site]> {
        let key = (chunk_x as i64) << 32 | (chunk_z as i64 & 0xFFFF_FFFF);
        if let Some(known) = self.tiles.get(&key) {
            return known.clone();
        }
        if self.tiles.len() >= MAX_TILES {
            self.tiles.clear();
        }
        let hash = noise::mix(key);
        let sites = match self.crowns.tile_cache.find(hash, |e| e.0 == key) {
            Some((_, s)) => s,
            None => {
                let mut out = Vec::new();
                let crowns = self.crowns;
                self.candidates.for_each_masked(
                    chunk_x * 16,
                    chunk_z * 16,
                    chunk_x * 16 + 15,
                    chunk_z * 16 + 15,
                    |x, z| out.push(crowns.site(x, z)),
                    &mut self.kept_masks,
                );
                let s: Arc<[Site]> = out.into();
                self.crowns.tile_cache.put(hash, (key, s.clone()));
                s
            }
        };
        self.tiles.insert(key, sites.clone());
        sites
    }

    /// The site of the kept candidate at column (x, z) from the memo of its chunk, or `None` where none stands.
    pub fn candidate_site(&mut self, x: i32, z: i32) -> Option<Site> {
        self.tile(x >> 4, z >> 4).iter().find(|s| s.x == x && s.z == z).copied()
    }

    /// Territories of the kept candidates of the chunk that grow a tree (all of them without `vacancies`), in the order
    /// of the candidate cells.
    pub fn chunk(&mut self, chunk_x: i32, chunk_z: i32, vacancies: Option<&dyn Vacancies>) -> Vec<CrownTerritory> {
        let sites = self.tile(chunk_x, chunk_z);
        let mut out = Vec::new();
        for s in sites.iter() {
            if vacancies.is_none_or(|v| !v.vacant(s.x, s.z)) {
                out.push(self.territory_of(*s, vacancies));
            }
        }
        out
    }

    /// Territory of the trunk at column (x, z), which must be a kept candidate that is not vacant (panics otherwise, as
    /// the Java code throws).
    pub fn territory(&mut self, x: i32, z: i32, vacancies: Option<&dyn Vacancies>) -> CrownTerritory {
        assert!(self.candidates.kept(x, z), "no trunk candidate at {x}, {z}");
        if let Some(v) = vacancies {
            assert!(!v.vacant(x, z), "vacant trunk candidate at {x}, {z}");
        }
        let site = self.crowns.site(x, z);
        self.territory_of(site, vacancies)
    }

    fn territory_of(&mut self, t: Site, vacancies: Option<&dyn Vacancies>) -> CrownTerritory {
        let cx = t.x >> 4;
        let cz = t.z >> 4;
        self.px.clear();
        self.pz.clear();
        self.pa.clear();
        self.pb.clear();
        self.p_first.clear();
        self.edge = false;
        for ti in -TILE_REACH..=TILE_REACH {
            for tj in -TILE_REACH..=TILE_REACH {
                let ring = ti.abs().max(tj.abs());
                let sites = self.tile(cx + ti, cz + tj);
                self.pairs(&t, &sites, vacancies, ring <= self.exact_chunks, ring <= self.sure_chunks);
            }
        }
        let radius = t.radius as f64;
        let reach = jmath::min(MAX_REACH as f64, if self.edge { EDGE_REACH * radius } else { radius });
        let mut m = 0;
        for i in 0..self.px.len() {
            let d = ((self.px[i] * self.px[i] + self.pz[i] * self.pz[i]) as f64).sqrt();
            let s = (16.0 * d * d + self.pa[i] as f64 - self.pb[i] as f64) / (32.0 * d);
            if s <= reach + 0.01 {
                self.px[m] = self.px[i];
                self.pz[m] = self.pz[i];
                self.pa[m] = self.pa[i];
                self.pb[m] = self.pb[i];
                self.p_first[m] = self.p_first[i];
                m += 1;
            }
        }
        let reach16 = (16.0 * reach * reach).floor() as i64;
        let mut rows = [0i64; ROWS];
        let span = reach.floor() as i32;
        for dz in -span..=span {
            rows[(dz + R) as usize] = row(dz, span, reach16, &self.px, &self.pz, &self.pa, &self.pb, &self.p_first, m);
        }
        CrownTerritory { x: t.x, z: t.z, layer: t.layer, radius: t.radius, reach: reach as f32, edge: self.edge, rows }
    }

    /// Adds the pairs of tree t (not vacant) with the sites of one chunk, asking `vacancies` for the exact or the sure
    /// vacancy of the sites, or neither.
    fn pairs(&mut self, t: &Site, sites: &[Site], vacancies: Option<&dyn Vacancies>, exact: bool, sure: bool) {
        let layer = t.layer;
        let edge_limit = EDGE_REACH * t.radius as f64;
        let marker_limit = 2.0 * jmath::min(MAX_REACH as f64, edge_limit) + 1.0;
        let marker_limit2 = (marker_limit * marker_limit).ceil() as i32;
        let limit = jmath::min(MAX_REACH as f64, EDGE_REACH * t.radius as f64) + 0.01;
        let asks = vacancies.is_some() && (exact || sure);
        for u in sites {
            let dx = u.x - t.x;
            let dz = u.z - t.z;
            let d2 = dx * dx + dz * dz;
            if d2 == 0 || d2 > SEARCH * SEARCH {
                continue;
            }
            if u.layer != layer && d2 > marker_limit2 {
                continue;
            }
            if d2 as f64 > edge_limit * edge_limit {
                let gap_marker = u.gap && layer != CrownLayer::REGENERATION;
                let marker_kept = (gap_marker || asks) && !beyond(d2, t.edge_weight, 0, limit);
                let mut tree_kept = false;
                if !marker_kept && !gap_marker && u.layer == layer {
                    let m2 = sq(dx - 1, dz).min(sq(dx + 1, dz)).min(sq(dx, dz - 1).min(sq(dx, dz + 1)));
                    let cap = 16 * m2.max(2) - 17;
                    tree_kept =
                        !beyond(d2, t.weight.min(u.weight + cap), u.weight.min(t.weight + cap), limit);
                }
                if !marker_kept && !tree_kept {
                    continue;
                }
            }
            let u_marker = (u.gap && layer != CrownLayer::REGENERATION)
                || vacancies.is_some_and(|v| if exact { v.vacant(u.x, u.z) } else { sure && v.surely_vacant(u.x, u.z) });
            let foreign = u.layer != layer;
            if foreign && !u_marker {
                continue;
            }
            let (a, b);
            if u_marker {
                a = t.edge_weight;
                b = 0;
                if d2 as f64 <= edge_limit * edge_limit {
                    self.edge = true;
                }
            } else {
                let m2 = sq(dx - 1, dz).min(sq(dx + 1, dz)).min(sq(dx, dz - 1).min(sq(dx, dz + 1)));
                let cap = 16 * m2.max(2) - 17;
                a = t.weight.min(u.weight + cap);
                b = u.weight.min(t.weight + cap);
            }
            self.px.push(dx);
            self.pz.push(dz);
            self.pa.push(a);
            self.pb.push(b);
            self.p_first.push(t.before(u));
        }
    }
}

/// Whether a pair of tree t with a partner of squared distance d2 and weights a and b is dropped by the territory: its
/// boundary lies beyond `limit`.
fn beyond(d2: i32, a: i32, b: i32, limit: f64) -> bool {
    let d = (d2 as f64).sqrt();
    let s = (16.0 * d * d + a as f64 - b as f64) / (32.0 * d);
    s > limit
}

fn sq(x: i32, z: i32) -> i32 {
    x * x + z * z
}

/// Crown territory of one trunk: row `dz + MAX_REACH` holds bit `dx + MAX_REACH` for every column (x + dx, z + dz) of
/// the territory. Immutable.
#[derive(Clone, Debug, PartialEq)]
pub struct CrownTerritory {
    x: i32,
    z: i32,
    layer: CrownLayer,
    radius: f32,
    reach: f32,
    edge: bool,
    rows: [i64; ROWS],
}

impl CrownTerritory {
    /// Trunk column, x.
    pub fn x(&self) -> i32 {
        self.x
    }

    /// Trunk column, z.
    pub fn z(&self) -> i32 {
        self.z
    }

    pub fn layer(&self) -> CrownLayer {
        self.layer
    }

    /// Crown radius of the trunk's layer and age class (blocks).
    pub fn radius(&self) -> f32 {
        self.radius
    }

    /// Largest distance of a territory column from the trunk (blocks).
    pub fn reach(&self) -> f32 {
        self.reach
    }

    /// Whether a marker stands within the edge reach of the trunk.
    pub fn edge(&self) -> bool {
        self.edge
    }

    /// The rows of the territory (bit masks).
    pub fn rows(&self) -> &[i64; ROWS] {
        &self.rows
    }

    /// Whether the column (wx, wz) in world coordinates belongs to the territory.
    pub fn contains(&self, wx: i32, wz: i32) -> bool {
        let dx = wx - self.x;
        let dz = wz - self.z;
        if !(-R..=R).contains(&dx) || !(-R..=R).contains(&dz) {
            return false;
        }
        ((self.rows[(dz + R) as usize] as u64) >> (dx + R)) & 1 != 0
    }

    /// The territory without the columns `out` holds, keeping the trunk's own column.
    pub fn without(&self, out: impl Fn(i32, i32) -> bool) -> CrownTerritory {
        let mut kept = self.rows;
        for dz in -R..=R {
            let mut bits = self.rows[(dz + R) as usize];
            while bits != 0 {
                let bit = bits.trailing_zeros() as i32;
                bits &= bits - 1;
                let dx = bit - R;
                if (dx != 0 || dz != 0) && out(self.x + dx, self.z + dz) {
                    kept[(dz + R) as usize] &= !(1i64 << bit);
                }
            }
        }
        CrownTerritory { rows: kept, ..self.clone() }
    }

    /// Number of columns.
    pub fn area(&self) -> i32 {
        self.rows.iter().map(|r| r.count_ones() as i32).sum()
    }

    /// Mean offset of the columns from the trunk, [dx, dz] (blocks).
    pub fn centroid_offset(&self) -> [f64; 2] {
        let (mut sx, mut sz, mut n) = (0.0, 0.0, 0);
        for dz in -R..=R {
            let mut row = self.rows[(dz + R) as usize];
            while row != 0 {
                let dx = row.trailing_zeros() as i32 - R;
                sx += dx as f64;
                sz += dz as f64;
                n += 1;
                row &= row - 1;
            }
        }
        [sx / n as f64, sz / n as f64]
    }
}
