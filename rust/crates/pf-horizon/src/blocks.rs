//! Block keys to Horizon block state ids: through the game's block registry, which holds our content mod's blocks
//! when the mod is on. The surface materials are resolved once per world (a missing block fails the world's
//! constructor, as Java's `MaterialStates`); other keys on first use, then from a cache.

use super::hw::block_state_properties::BlockProperties;
use super::hw::chunk::BlockState;
use super::hw::registry::{BlockRegistry, BlockStateId};
use super::place::blocks::{self as keys, BlockKey};
use pf_core::surface::Material;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// The id of a key's state: its block's default state with the key's properties set.
pub fn resolve_in(registry: &BlockRegistry, key: &BlockKey) -> Result<BlockStateId, String> {
    let mut properties = BlockProperties::new();
    for (k, v) in &key.properties {
        properties.insert(k.to_string(), v.clone());
    }
    registry
        .resolve(&BlockState { name: key.name.clone(), properties })
        .map_err(|e| format!("block {key}: {e} (is the Polish Forests content mod on?)"))
}

/// One world's block states.
pub struct BlockStates {
    registry: &'static BlockRegistry,
    materials: Vec<BlockStateId>,
    air: [Option<BlockStateId>; 3],
    water: BlockStateId,
    cache: Mutex<HashMap<BlockKey, BlockStateId>>,
    keys: Mutex<HashMap<BlockStateId, Arc<BlockKey>>>,
}

impl std::fmt::Debug for BlockStates {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BlockStates").field("materials", &self.materials.len()).finish_non_exhaustive()
    }
}

impl BlockStates {
    /// Resolves every surface material; the error names the blocks the registry lacks.
    pub fn new(registry: &'static BlockRegistry) -> Result<Self, String> {
        let mut materials = Vec::with_capacity(Material::ALL.len());
        let mut missing = Vec::new();
        for key in keys::material_table() {
            match resolve_in(registry, &key) {
                Ok(id) => materials.push(id),
                Err(_) => {
                    missing.push(key.to_string());
                    materials.push(BlockStateId(0));
                }
            }
        }
        if !missing.is_empty() {
            return Err(format!(
                "Polish Forests: the block registry lacks {} (is the Polish Forests content mod on?)",
                missing.join(", ")
            ));
        }
        let air = ["minecraft:air", "minecraft:cave_air", "minecraft:void_air"].map(|n| registry.default_state(n));
        let water = materials[Material::WATER.ordinal()];
        Ok(BlockStates { registry, materials, air, water, cache: Mutex::new(HashMap::new()), keys: Mutex::new(HashMap::new()) })
    }

    pub fn registry(&self) -> &'static BlockRegistry {
        self.registry
    }

    /// The state of a surface material.
    pub fn material(&self, m: Material) -> BlockStateId {
        self.materials[m.ordinal()]
    }

    pub fn water(&self) -> BlockStateId {
        self.water
    }

    pub fn is_air(&self, id: BlockStateId) -> bool {
        self.air.contains(&Some(id))
    }

    /// The key of a state id (the world's blocks as the writers read them; cached).
    pub fn key(&self, id: BlockStateId) -> Result<Arc<BlockKey>, String> {
        if let Some(k) = self.keys.lock().unwrap_or_else(|p| p.into_inner()).get(&id) {
            return Ok(k.clone());
        }
        let state = self.registry.state(id).ok_or_else(|| format!("unknown block state id {}", id.0))?;
        let mut key = BlockKey::of(state.name.clone());
        for (k, v) in state.properties.iter() {
            key = key.with_owned(k.clone().into(), v.clone());
        }
        let key = Arc::new(key);
        self.keys.lock().unwrap_or_else(|p| p.into_inner()).insert(id, key.clone());
        Ok(key)
    }

    /// The state of any key (cached).
    pub fn resolve(&self, key: &BlockKey) -> Result<BlockStateId, String> {
        if let Some(&id) = self.cache.lock().unwrap_or_else(|p| p.into_inner()).get(key) {
            return Ok(id);
        }
        let id = resolve_in(self.registry, key)?;
        self.cache.lock().unwrap_or_else(|p| p.into_inner()).insert(key.clone(), id);
        Ok(id)
    }
}
