//! `TreeRequest`, the input of the tree planner, and the interfaces of its surroundings (`TreeShapePlan.Ground`,
//! `TreeShapePlan.Open`, `TreeShapePlan.Trunks`).

use super::crown_territories::CrownTerritory;
use super::species_shape::SpeciesShape;
use super::stand_map::{AgeClass, CrownLayer, StandMap};
use super::tree_form::{TreeForm, TreeSize};
use crate::habitat::Species;

/// The ground of the world columns around a tree (`TreeShapePlan.Ground`).
pub trait Ground {
    /// Y of the top ground block of world column (x, z), or [`UNKNOWN`].
    fn top(&self, x: i32, z: i32) -> i32;

    /// Whether world column (x, z) holds water above its ground; false by default and where unknown.
    fn water(&self, _x: i32, _z: i32) -> bool {
        false
    }
}

/// `TreeShapePlan.Ground.UNKNOWN`.
pub const UNKNOWN: i32 = i32::MIN;

impl<F: Fn(i32, i32) -> i32> Ground for F {
    fn top(&self, x: i32, z: i32) -> i32 {
        self(x, z)
    }
}

/// Open land around a tree at a forest edge (`TreeShapePlan.Open`).
pub trait Open {
    /// Whether world column (x, z) is open land for sure (false when unknown).
    fn open(&self, x: i32, z: i32) -> bool;
}

/// Columns of other trunks (`TreeShapePlan.Trunks`).
pub trait Trunks {
    /// Whether a trunk (of any layer) may stand at column (x, z).
    fn trunk(&self, x: i32, z: i32) -> bool;

    /// Calls the visitor for every column of [minX, maxX] × [minZ, maxZ] where [`Trunks::trunk`] holds, in any order.
    fn for_each(&self, min_x: i32, min_z: i32, max_x: i32, max_z: i32, visitor: &mut dyn FnMut(i32, i32)) {
        for x in min_x..=max_x {
            for z in min_z..=max_z {
                if self.trunk(x, z) {
                    visitor(x, z);
                }
            }
        }
    }
}

/// Input of the tree planner. Build with [`TreeRequest::new`] (a lone, open-grown tree) and the `with_*` methods.
#[derive(Clone, Copy)]
pub struct TreeRequest<'a> {
    pub species: Species,
    pub layer: CrownLayer,
    pub age: AgeClass,
    pub world_seed: i64,
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub territory: Option<&'a CrownTerritory>,
    pub trunks: Option<&'a dyn Trunks>,
    pub stands: Option<&'a dyn StandMap>,
    pub ground: Option<&'a dyn Ground>,
    pub open: Option<&'a dyn Open>,
    pub size: TreeSize,
    pub form: TreeForm,
}

impl<'a> TreeRequest<'a> {
    /// A lone, open-grown tree without a territory (panics for a species without a shape, as Java throws).
    #[allow(clippy::too_many_arguments)]
    pub fn new(species: Species, layer: CrownLayer, age: AgeClass, world_seed: i64, x: i32, y: i32, z: i32) -> Self {
        assert!(SpeciesShape::supported(species), "no tree shape for {}", species.name());
        TreeRequest {
            species,
            layer,
            age,
            world_seed,
            x,
            y,
            z,
            territory: None,
            trunks: None,
            stands: None,
            ground: None,
            open: None,
            size: TreeSize::ONE,
            form: TreeForm::NORMAL,
        }
    }

    /// With the crown territory of the trunk (panics when it is not the territory of (x, z)).
    pub fn with_territory(mut self, t: Option<&'a CrownTerritory>) -> Self {
        if let Some(t) = t {
            assert!(
                t.x() == self.x && t.z() == self.z,
                "the territory of {}, {} is not the one of {}, {}",
                t.x(),
                t.z(),
                self.x,
                self.z
            );
        }
        self.territory = t;
        self
    }

    pub fn with_trunks(mut self, t: Option<&'a dyn Trunks>) -> Self {
        self.trunks = t;
        self
    }

    pub fn with_stands(mut self, s: Option<&'a dyn StandMap>) -> Self {
        self.stands = s;
        self
    }

    pub fn with_ground(mut self, g: Option<&'a dyn Ground>) -> Self {
        self.ground = g;
        self
    }

    pub fn with_open(mut self, o: Option<&'a dyn Open>) -> Self {
        self.open = o;
        self
    }

    pub fn with_size(mut self, s: TreeSize) -> Self {
        self.size = s;
        self
    }

    pub fn with_form(mut self, f: TreeForm) -> Self {
        self.form = f;
        self
    }

    /// This request in another layer.
    pub fn with_layer(mut self, l: CrownLayer) -> Self {
        self.layer = l;
        self
    }

    /// Whether the tree grows alone (no territory and no stand map).
    pub fn open_grown(&self) -> bool {
        self.territory.is_none() && self.stands.is_none()
    }

    /// Height of the ground of world column (x, z) above the ground of the trunk, 0 on level ground or where unknown.
    pub fn ground_shift(&self, wx: i32, wz: i32) -> i32 {
        match self.ground {
            None => 0,
            Some(g) => {
                let top = g.top(wx, wz);
                if top == UNKNOWN { 0 } else { top + 1 - self.y }
            }
        }
    }

    /// Whether world column (x, z) holds water above its ground; false when unknown.
    pub fn water(&self, wx: i32, wz: i32) -> bool {
        self.ground.is_some_and(|g| g.water(wx, wz))
    }

    /// Age class of the stand at column (x, z): from the stand map, or the request's own.
    pub fn age_at(&self, wx: i32, wz: i32) -> AgeClass {
        match self.stands {
            None => self.age,
            Some(s) => s.age_class(wx, wz),
        }
    }
}
