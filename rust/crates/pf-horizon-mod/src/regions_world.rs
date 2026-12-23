//! The loaded chunks around a chunk being planted, as the world of the pure writers (`place::decoration::ObjectWorld`).
//!
//! The writers read and write block by block; the game is asked in bulk. Before a chunk is planted the blocks round
//! the ground of its 3×3 chunks are read once ([`Snapshot::read`]); the writers then read that copy under the blocks
//! they have written so far, so a tree sees the soil laid before it and a plant the trunk beside it. Nothing reaches
//! the level until the writes leave as one edit ([`Snapshot::into_edit`]).
//!
//! What only a running game can confirm is marked "In game:" where the code relies on it.

use crate::parts;
use crate::place::blocks::{BlockKey as Name, shape};
use crate::place::decoration::{ObjectWorld, Probe, tags};
use crate::place::tatra;
use mod_api::{BlockEdit, BlockRun, BlockState, Heightmap, ServerHost};
use std::collections::HashMap;
use std::convert::Infallible;
use std::sync::Arc;

/// The columns of three chunks, the side of the copy.
const SIDE: i32 = 48;
/// The blocks read under and from the height of each column (its top block that blocks motion or holds a fluid,
/// leaves not counted): the roots and the soil under the ground, the water over a lake's bed and a trunk that
/// stands there already below, the tallest trees above. A read outside them takes the whole column.
const BELOW: u32 = 40;
const ABOVE: u32 = 56;
const SPAN: usize = (BELOW + ABOVE) as usize;

/// The soils whose block state says whether snow lies on them, and the blocks that are snow to them.
const SNOWY_SOILS: [&str; 3] = ["minecraft:grass_block", "minecraft:podzol", "minecraft:mycelium"];
const SNOW: [&str; 3] = ["minecraft:snow", "minecraft:snow_block", "minecraft:powder_snow"];

/// The name the writers read a state of the level by.
///
/// A soil that is not snowy reads as its bare name: the pure code names the surface materials by their default
/// state (`place::blocks::material`) and compares whole keys (the soil blend). Every other state keeps all its
/// properties, as the writers expect of a block read from a world (a snow layer's `layers`, a `waterlogged` plant).
fn name_of(host: &dyn ServerHost, state: BlockState, air: &Arc<Name>) -> Arc<Name> {
    let Some(name) = parts::name_of(state, |state| host.block_state_string(state)) else {
        return air.clone();
    };
    let bare = matches!(name.properties.as_slice(), [(property, value)] if property == "snowy" && value == "false");
    if bare { Arc::new(Name::of(name.name.clone())) } else { name }
}

/// A whole column of the level, read when the writers leave the copy: the Y of its lowest block read, and the
/// blocks from there up to its highest block (air above).
type Whole = Option<(i32, Vec<Arc<Name>>)>;

pub struct Snapshot<'a> {
    host: &'a dyn ServerHost,
    dimension: &'a str,
    seed: i64,
    min_y: i32,
    max_y: i32,
    /// The lowest column of the copy.
    x0: i32,
    z0: i32,
    /// The height each column's blocks are read round.
    bases: Vec<i32>,
    /// The first Y of each column with nothing but air from there up.
    surfaces: Vec<i32>,
    /// `SPAN` blocks a column, bottom first, as places in `names`.
    blocks: Vec<u16>,
    names: Vec<Arc<Name>>,
    whole: HashMap<(i32, i32), Whole>,
    /// The blocks written so far.
    written: HashMap<[i32; 3], Arc<Name>>,
    /// The highest block written in a column that is not air.
    tops: HashMap<(i32, i32), i32>,
    interned: HashMap<Name, Arc<Name>>,
    /// Block tag, then block name: whether the block is in the tag.
    tagged: HashMap<String, HashMap<String, bool>>,
    air: Arc<Name>,
}

impl<'a> Snapshot<'a> {
    /// Reads the chunks around chunk (chunk_x, chunk_z) of the level being ticked. `Err` when the game refuses the
    /// read or one of the nine chunks is not loaded.
    ///
    /// In game: `read_columns` gives `below + above` blocks a column, bottom first, one column after another in
    /// the order asked, and `surface_heights(WorldSurface)` one above the highest block of a column that is not air.
    pub fn read(
        host: &'a dyn ServerHost,
        dimension: &'a str,
        seed: i64,
        (min_y, height): (i32, i32),
        chunk_x: i32,
        chunk_z: i32,
    ) -> Result<Self, String> {
        let (x0, z0) = ((chunk_x - 1) * 16, (chunk_z - 1) * 16);
        let columns: Vec<(i32, i32)> = (0..SIDE).flat_map(|dx| (0..SIDE).map(move |dz| (x0 + dx, z0 + dz))).collect();
        let read = host.read_columns(dimension, &columns, Heightmap::MotionBlockingNoLeaves, (BELOW, ABOVE))?;
        let surfaces = host.surface_heights(dimension, &columns, Heightmap::WorldSurface)?;
        if read.bases.len() != columns.len() || read.blocks.len() != columns.len() * SPAN || surfaces.len() != columns.len() {
            return Err("the column read has another shape than was asked for".to_owned());
        }
        let not_loaded = || "a chunk around the planted one is not loaded".to_owned();
        let bases = read.bases.iter().copied().collect::<Option<Vec<i32>>>().ok_or_else(not_loaded)?;
        let surfaces = surfaces.into_iter().collect::<Option<Vec<i32>>>().ok_or_else(not_loaded)?;
        let air = Arc::new(Name::of("minecraft:air"));
        let names = read.palette.iter().map(|&state| name_of(host, state, &air)).collect();
        Ok(Snapshot {
            host,
            dimension,
            seed,
            min_y,
            max_y: min_y + height - 1,
            x0,
            z0,
            bases,
            surfaces,
            blocks: read.blocks,
            names,
            whole: HashMap::new(),
            written: HashMap::new(),
            tops: HashMap::new(),
            interned: HashMap::new(),
            tagged: HashMap::new(),
            air,
        })
    }

    /// The place of a column in the copy.
    fn column(&self, x: i32, z: i32) -> Option<usize> {
        let (dx, dz) = (x.wrapping_sub(self.x0), z.wrapping_sub(self.z0));
        ((0..SIDE).contains(&dx) && (0..SIDE).contains(&dz)).then(|| (dx * SIDE + dz) as usize)
    }

    /// The block at a position: the one written there, else the level's.
    pub fn at(&mut self, pos: [i32; 3]) -> Arc<Name> {
        if let Some(name) = self.written.get(&pos) {
            return name.clone();
        }
        let [x, y, z] = pos;
        if y < self.min_y || y > self.max_y {
            return self.air.clone();
        }
        if let Some(column) = self.column(x, z) {
            let from_bottom = y as i64 - (self.bases[column] as i64 - BELOW as i64);
            if (0..SPAN as i64).contains(&from_bottom) {
                let place = self.blocks[column * SPAN + from_bottom as usize] as usize;
                return self.names.get(place).unwrap_or(&self.air).clone();
            }
            if from_bottom > 0 && y >= self.surfaces[column] {
                return self.air.clone();
            }
        }
        self.whole_column_block(x, y, z)
    }

    fn whole_column_block(&mut self, x: i32, y: i32, z: i32) -> Arc<Name> {
        if !self.whole.contains_key(&(x, z)) {
            let column = self.read_whole(x, z);
            self.whole.insert((x, z), column);
        }
        match &self.whole[&(x, z)] {
            Some((bottom, blocks)) => usize::try_from(y - bottom).ok().and_then(|i| blocks.get(i)).unwrap_or(&self.air).clone(),
            // Not loaded: nothing is written there either.
            None => self.air.clone(),
        }
    }

    /// A column from the bottom of the level to its highest block.
    fn read_whole(&self, x: i32, z: i32) -> Whole {
        let column = [(x, z)];
        let top = self.host.surface_heights(self.dimension, &column, Heightmap::WorldSurface).ok()?.first().copied().flatten()?;
        let below = u32::try_from(top - self.min_y).ok()?;
        if below == 0 {
            return Some((self.min_y, Vec::new()));
        }
        let read = self.host.read_columns(self.dimension, &column, Heightmap::WorldSurface, (below, 0)).ok()?;
        if read.blocks.len() != below as usize {
            return None;
        }
        let names: Vec<Arc<Name>> = read.palette.iter().map(|&state| name_of(self.host, state, &self.air)).collect();
        Some((top - below as i32, read.blocks.iter().map(|&place| names.get(place as usize).unwrap_or(&self.air).clone()).collect()))
    }

    fn in_tag(&mut self, block: &str, tag: &str) -> bool {
        if let Some(known) = self.tagged.get(tag).and_then(|blocks| blocks.get(block)) {
            return *known;
        }
        let host = self.host;
        let known =
            parts::block_of(block, |text| host.block_state_id(text)).and_then(|key| host.block_in_tag(key, tag)).unwrap_or(false);
        self.tagged.entry(tag.to_owned()).or_default().insert(block.to_owned(), known);
        known
    }

    fn intern(&mut self, block: &Name) -> Arc<Name> {
        if let Some(known) = self.interned.get(block) {
            return known.clone();
        }
        let name = Arc::new(block.clone());
        self.interned.insert(block.clone(), name.clone());
        name
    }

    /// Writes a block into the copy (outside the 3×3 chunks and the build range nothing is written).
    pub fn put(&mut self, pos: [i32; 3], block: &Name) {
        let [x, y, z] = pos;
        if y < self.min_y || y > self.max_y || self.column(x, z).is_none() {
            return;
        }
        // A soil named by its bare name goes under the snow that lies there as the snowy one.
        let under_snow = block.properties.is_empty()
            && SNOWY_SOILS.contains(&block.name.as_str())
            && y < self.max_y
            && SNOW.contains(&self.at([x, y + 1, z]).name.as_str());
        let name = if under_snow { self.intern(&block.clone().with("snowy", true)) } else { self.intern(block) };
        if !shape::air(block) {
            let top = self.tops.entry((x, z)).or_insert(y);
            *top = (*top).max(y);
        }
        self.written.insert(pos, name);
        // The soil under a new snow layer turns snowy. The pure freezing does it for a soil that carries the
        // property; one read or written by its bare name is done here.
        if block.name == "minecraft:snow" && y > self.min_y {
            let below = [x, y - 1, z];
            let under = self.at(below);
            if under.properties.is_empty() && SNOWY_SOILS.contains(&under.name.as_str()) {
                let snowy = self.intern(&(*under).clone().with("snowy", true));
                self.written.insert(below, snowy);
            }
        }
    }

    /// The writes as one bulk edit: a run for each vertical stretch of one state. Also the writes left out
    /// because the game has no such block state.
    ///
    /// In game: `block_state_id` of a name with some properties gives the complete state with the others at
    /// their defaults, which is what a palette entry must be.
    pub fn into_edit(self) -> (BlockEdit, u32) {
        let host = self.host;
        let mut palette: Vec<BlockState> = Vec::new();
        // An interned name has one address.
        let mut places: HashMap<usize, Option<u32>> = HashMap::new();
        let mut unknown = 0;
        let mut writes: Vec<(i32, i32, i32, u32)> = Vec::with_capacity(self.written.len());
        for (pos, name) in &self.written {
            let place = *places.entry(Arc::as_ptr(name) as usize).or_insert_with(|| {
                let state = parts::state_of(name, |text| host.block_state_id(text))?;
                palette.push(state);
                Some(palette.len() as u32 - 1)
            });
            match place {
                Some(place) => writes.push((pos[0], pos[2], pos[1], place)),
                None => unknown += 1,
            }
        }
        writes.sort_unstable();
        let mut runs: Vec<BlockRun> = Vec::new();
        for (x, z, y, block) in writes {
            if let Some(last) = runs.last_mut()
                && (last.x, last.z, last.block) == (x, z, block)
                && last.y + last.height as i32 == y
            {
                last.height += 1;
                continue;
            }
            runs.push(BlockRun { x, z, y, height: 1, surface: None, block, only: None });
        }
        (BlockEdit { palette, filters: Vec::new(), runs }, unknown)
    }
}

impl ObjectWorld for Snapshot<'_> {
    type Error = Infallible;

    fn seed(&self) -> i64 {
        self.seed
    }

    fn min_y(&self) -> i32 {
        self.min_y
    }

    fn max_y(&self) -> i32 {
        self.max_y
    }

    fn probe(&mut self, pos: [i32; 3]) -> Result<Probe, Infallible> {
        let name = self.at(pos);
        if shape::air(&name) {
            return Ok(Probe { air: true, ..Probe::default() });
        }
        Ok(Probe {
            air: false,
            replaceable_by_trees: self.in_tag(&name.name, tags::REPLACEABLE_BY_TREES),
            leaves: self.in_tag(&name.name, tags::LEAVES),
        })
    }

    fn block(&mut self, pos: [i32; 3]) -> Result<Arc<Name>, Infallible> {
        Ok(self.at(pos))
    }

    fn is(&mut self, pos: [i32; 3], tag: &str) -> Result<bool, Infallible> {
        let name = self.at(pos);
        Ok(!shape::air(&name) && self.in_tag(&name.name, tag))
    }

    fn set(&mut self, pos: [i32; 3], block: &Name) -> Result<(), Infallible> {
        self.put(pos, block);
        Ok(())
    }

    /// The first Y above the highest block of the column that blocks motion or holds a fluid, by the rule of the
    /// trait's own scan, started at the top of what the column holds instead of the top of the level.
    fn motion_blocking_top(&mut self, x: i32, z: i32) -> Result<i32, Infallible> {
        let level_top = match self.column(x, z) {
            Some(column) => self.surfaces[column] - 1,
            None => self.max_y,
        };
        let written_top = self.tops.get(&(x, z)).copied().unwrap_or(i32::MIN);
        let mut y = level_top.max(written_top).min(self.max_y);
        while y >= self.min_y {
            let name = self.at([x, y, z]);
            if !shape::fluid_empty(&name) || tatra::solid(&name) || name.name.ends_with("_leaves") {
                return Ok(y + 1);
            }
            y -= 1;
        }
        Ok(self.min_y)
    }
}
