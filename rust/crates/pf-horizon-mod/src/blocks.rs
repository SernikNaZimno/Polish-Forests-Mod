//! Block names to Horizon's block keys and states.
//!
//! The pure crates name a block by its registry name and properties (`place::blocks::BlockKey`). A chunk generator
//! writes Horizon's `BlockState`s and has no way to look a name up while it runs, so the names are resolved before:
//! the blocks every chunk needs (the surface materials and the mod's own blocks) are requested at registration, and
//! the whole registry is read once the server is about to start ([`resolve`]), which also covers the vanilla plants
//! and logs the decoration palettes name.

use crate::pf_core::surface::Material;
use crate::place::blocks::{self as names, BlockKey as Name};
use mod_api::{BlockKey, BlockState, ChunkAccess, Registrar, ServerHost};
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, OnceLock, RwLock};

type Table = HashMap<String, BlockKey>;

/// The blocks requested at registration.
static REQUESTED: OnceLock<Arc<Table>> = OnceLock::new();
/// Every block of the registry, once a server was about to start.
static ALL: RwLock<Option<Arc<Table>>> = RwLock::new(None);
/// Counts the tables: a thread's state cache is of one of them.
static TABLES: AtomicU64 = AtomicU64::new(1);

/// The surface materials the terrain of any chunk may hold. The cave materials are left out: the caves are not
/// generated on Horizon's mod API (04-nightly-nowy-model.md, section 3), and a name the game does not know stops
/// the game at startup.
fn terrain_materials() -> impl Iterator<Item = Material> {
    Material::ALL
        .iter()
        .copied()
        .filter(|m| !matches!(m, Material::AIR | Material::LAVA | Material::SANDSTONE | Material::SULFUR | Material::CINNABAR))
}

/// Asks the game for the blocks every chunk needs (a mod names existing blocks at registration).
pub fn request(registrar: &mut dyn Registrar) {
    let mut table = Table::new();
    let mut ask = |name: &str| {
        if !table.contains_key(name) {
            table.insert(name.to_owned(), registrar.block_key(name));
        }
    };
    ask("minecraft:air");
    for m in terrain_materials() {
        ask(&m.id());
    }
    for name in names::own_names() {
        ask(name);
    }
    let _ = REQUESTED.set(Arc::new(table));
}

/// The key of a block requested at registration.
pub fn requested(name: &str) -> Option<BlockKey> {
    REQUESTED.get()?.get(name).copied()
}

/// Reads every block of the completed registry (the server is about to start, nothing is generated yet).
pub fn resolve(host: &mut dyn ServerHost) {
    let mut table = Table::new();
    for key in host.block_keys() {
        table.insert(key.id(host).to_string(), key);
    }
    if table.is_empty() {
        return;
    }
    *ALL.write().unwrap_or_else(|p| p.into_inner()) = Some(Arc::new(table));
    TABLES.fetch_add(1, Ordering::Relaxed);
}

fn table() -> Option<Arc<Table>> {
    if let Some(all) = ALL.read().unwrap_or_else(|p| p.into_inner()).as_ref() {
        return Some(all.clone());
    }
    REQUESTED.get().cloned()
}

thread_local! {
    /// The states this generation thread has built, of the table with this number.
    static STATES: RefCell<(u64, HashMap<Name, Option<BlockState>>)> = RefCell::new((0, HashMap::new()));
}

/// How many states a thread keeps before it starts over.
const STATES_KEPT: usize = 16384;

/// The block states of one chunk fill: built once per state and thread, never per placed block.
pub struct Palette {
    table: Option<Arc<Table>>,
    number: u64,
    materials: Vec<Option<Option<BlockState>>>,
    stone: Option<Option<BlockState>>,
}

impl Palette {
    pub fn new() -> Self {
        let number = TABLES.load(Ordering::Relaxed);
        Palette { table: table(), number, materials: vec![None; Material::ALL.len()], stone: None }
    }

    /// The state of a named block, `None` when the game has no such block or state.
    pub fn state(&self, chunk: &dyn ChunkAccess, name: &Name) -> Option<BlockState> {
        let table = self.table.as_ref()?;
        STATES.with(|cell| {
            let mut cell = cell.borrow_mut();
            if cell.0 != self.number || cell.1.len() > STATES_KEPT {
                *cell = (self.number, HashMap::new());
            }
            if let Some(state) = cell.1.get(name) {
                return *state;
            }
            let state = table.get(name.name.as_str()).map(|&key| {
                if name.properties.is_empty() {
                    chunk.state(key)
                } else {
                    let properties: Vec<(&str, &str)> =
                        name.properties.iter().map(|(k, v)| (k.as_ref(), v.as_str())).collect();
                    chunk.state_with(key, &properties)
                }
            });
            cell.1.insert(name.clone(), state);
            state
        })
    }

    /// The state of a surface material; stone where the game lacks the block (a hole in the ground would be worse).
    pub fn material(&mut self, chunk: &dyn ChunkAccess, m: Material) -> Option<BlockState> {
        if let Some(state) = self.materials[m.ordinal()] {
            return state;
        }
        let state = self.state(chunk, &names::material(m)).or_else(|| self.stone(chunk));
        self.materials[m.ordinal()] = Some(state);
        state
    }

    fn stone(&mut self, chunk: &dyn ChunkAccess) -> Option<BlockState> {
        if self.stone.is_none() {
            self.stone = Some(self.state(chunk, &Name::of("minecraft:stone")));
        }
        self.stone.flatten()
    }
}
