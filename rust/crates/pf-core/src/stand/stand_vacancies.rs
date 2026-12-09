//! `StandVacancies`: the vacancies of the crown territories of the chunk being decorated (step V9, decision V5-i): a
//! pure function of the chunk's tree plan, the codes of its region and the data of its 8 neighbors.
//!
//! [`Vacancies::vacant`] is the exact answer for a candidate of the chunk, from its plan; [`Vacancies::surely_vacant`]
//! for a candidate of a neighbor: no rule gives it a tree at its stand whatever its code, or its effective tree code can
//! be proved from the region of this chunk ([`ecotone::provable_trees`]) and the decision of the neighbor's plan with
//! that code gives no tree. Answers are memoized; an instance serves the decoration of one chunk on one thread.

use super::ecotone::{self, Region};
use super::tree_stand_plan::{self, Candidates, Highest, Palette, Stand};
use crate::tree::crown_territories::Vacancies;
use std::cell::RefCell;
use std::collections::HashMap;

/// What the decoration knows of the 8 neighbors.
pub trait Neighbors {
    /// Water depth (blocks, 0: dry) of world column (x, z) of a neighbor, or -1 when its chunk has no habitats.
    fn water_depth(&self, x: i32, z: i32) -> i32;

    /// Range ramp of a neighbor chunk, or `None` when it has no habitats.
    fn ramp(&self, chunk_x: i32, chunk_z: i32) -> Option<[f32; 4]>;
}

const WINDOW: i32 = 48;

/// The vacancies of the chunk being decorated.
pub struct StandVacancies<'a, 'b: 'a> {
    chunk_x: i32,
    chunk_z: i32,
    tree: [bool; 256],
    region: &'a Region<'b>,
    palette: &'a Palette,
    stand: Stand<'a>,
    neighbors: &'a dyn Neighbors,
    candidates: &'a Candidates,
    seed: i64,
    window: RefCell<Vec<i8>>,
    sure: RefCell<HashMap<i64, bool>>,
    stands: RefCell<[Option<Option<Stand<'a>>>; 9]>,
    highest: Highest,
}

impl<'a, 'b: 'a> StandVacancies<'a, 'b> {
    /// `planned`: the trees of the chunk's plan ([`tree_stand_plan::of`]); `region`: the codes of the chunk and its 8
    /// neighbors; `stand`: the conditions of the chunk.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        chunk_x: i32,
        chunk_z: i32,
        planned: &[i32],
        region: &'a Region<'b>,
        palette: &'a Palette,
        stand: Stand<'a>,
        neighbors: &'a dyn Neighbors,
        candidates: &'a Candidates,
        seed: i64,
    ) -> Self {
        let mut tree = [false; 256];
        for &p in planned {
            tree[tree_stand_plan::column(p) as usize] = true;
        }
        let highest = palette.highest(&stand);
        StandVacancies {
            chunk_x,
            chunk_z,
            tree,
            region,
            palette,
            stand,
            neighbors,
            candidates,
            seed,
            window: RefCell::new(vec![-1; (WINDOW * WINDOW) as usize]),
            sure: RefCell::new(HashMap::new()),
            stands: RefCell::new([None; 9]),
            highest,
        }
    }

    fn compute(&self, x: i32, z: i32) -> bool {
        if x >> 4 == self.chunk_x && z >> 4 == self.chunk_z {
            return self.vacant(x, z);
        }
        if self.palette.surely_treeless_with(self.candidates, x, z, &self.stand, &self.highest) {
            return true;
        }
        let depth = self.neighbors.water_depth(x, z);
        if depth < 0 {
            return false;
        }
        let code =
            ecotone::provable_trees(self.region, self.seed, ecotone::TREES_SALT, x - (self.chunk_x << 4), z - (self.chunk_z << 4));
        if code == ecotone::UNKNOWN {
            return false;
        }
        match self.stand_of(x >> 4, z >> 4) {
            Some(s) => self.candidates.decide(x, z, code, depth, self.palette, &s) < 0,
            None => false,
        }
    }

    fn stand_of(&self, cx: i32, cz: i32) -> Option<Stand<'a>> {
        let index = (cx - self.chunk_x + 1) * 3 + cz - self.chunk_z + 1;
        if !(0..=8).contains(&index) || (cx - self.chunk_x).abs() > 1 || (cz - self.chunk_z).abs() > 1 {
            return None;
        }
        let mut stands = self.stands.borrow_mut();
        *stands[index as usize].get_or_insert_with(|| self.neighbors.ramp(cx, cz).map(|r| self.stand.with_ramp(r)))
    }
}

impl Vacancies for StandVacancies<'_, '_> {
    fn vacant(&self, x: i32, z: i32) -> bool {
        assert!(
            x >> 4 == self.chunk_x && z >> 4 == self.chunk_z,
            "exact vacancy asked outside the chunk being decorated: {x}, {z}"
        );
        !self.tree[((x & 15) << 4 | z & 15) as usize]
    }

    fn surely_vacant(&self, x: i32, z: i32) -> bool {
        let wx = x - (self.chunk_x << 4) + 16;
        let wz = z - (self.chunk_z << 4) + 16;
        if (0..WINDOW).contains(&wx) && (0..WINDOW).contains(&wz) {
            let i = (wx * WINDOW + wz) as usize;
            let known = self.window.borrow()[i];
            if known >= 0 {
                return known == 1;
            }
            let v = self.compute(x, z);
            self.window.borrow_mut()[i] = v as i8;
            return v;
        }
        let key = (x as i64) << 32 | (z as i64 & 0xFFFF_FFFF);
        if let Some(&v) = self.sure.borrow().get(&key) {
            return v;
        }
        let v = self.compute(x, z);
        self.sure.borrow_mut().insert(key, v);
        v
    }
}
