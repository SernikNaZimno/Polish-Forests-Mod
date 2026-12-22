// [[module]] polish_forests_live (crates/horizon-client/src/game/native_hooks.rs): the server level as the block
// behaviour of Polish Forests reads and writes it (`polish_forests::live::LiveLevel`, step R6a-2), shared by the
// block hooks' helpers (blocks_*.rs), which reach it as `super::polish_forests_live`.

use crate::game::GameLevel;
use horizon_core::position::BlockPos;
use horizon_world::level::Ticks;
use horizon_world::registry::{BlockRegistry, BlockStateId};
use horizon_world::worldgen::generator::polish_forests::live::LiveLevel;

/// A level hook's level and ticks.
pub(super) struct Live<'a, 'w> {
    pub(super) level: &'a mut GameLevel<'w>,
    pub(super) ticks: &'a mut Ticks,
}

/// The sound source of blocks (`SoundSource.BLOCKS`), an index of `SOUND_SOURCES`.
pub(super) const BLOCKS: usize = 4;

impl LiveLevel for Live<'_, '_> {
    fn registry(&self) -> &'static BlockRegistry {
        self.level.registry
    }

    fn state(&self, [x, y, z]: [i32; 3]) -> Option<BlockStateId> {
        let world = &*self.level.world;
        if !(world.shape.min_y..world.shape.max_y()).contains(&y) || !world.loaded(x, z) {
            return None;
        }
        Some(world.block(x, y, z))
    }

    fn set_state(&mut self, [x, y, z]: [i32; 3], state: BlockStateId, flags: i32) -> bool {
        let b = self.level.behaviours;
        b.set_block(&mut *self.level, &mut *self.ticks, BlockPos::new(x, y, z), state, flags)
    }

    fn in_tag(&self, block: &str, tag: &str) -> bool {
        self.level.items.block_in_tag(tag, block)
    }

    fn seed(&self) -> i64 {
        self.level.seed
    }

    fn height(&self) -> (i32, i32) {
        (self.level.world.shape.min_y, self.level.world.shape.height)
    }

    fn raw_brightness(&self, [x, y, z]: [i32; 3]) -> i32 {
        let world = &*self.level.world;
        if !world.loaded(x, z) {
            return 0;
        }
        let light = world.light(x, y, z);
        let (block, sky) = (i32::from(light & 15), i32::from(light >> 4));
        block.max(sky - self.level.darken)
    }

    fn day_time(&self) -> i64 {
        self.level.world.day_time
    }

    fn client(&self) -> bool {
        self.level.client_side
    }

    fn schedule(&mut self, pos: [i32; 3], block: &str, delay: i32) -> bool {
        self.level.native_schedule_block_tick(&mut *self.ticks, pos, block, delay)
    }

    // `Block.dropResources` then `Level.removeBlock(pos, false)`, as the game's own leaf decay: no break particles,
    // no break sound and no `block_destroy` game event (`Level.destroyBlock` would send them for every leaf).
    fn destroy(&mut self, [x, y, z]: [i32; 3]) -> bool {
        use horizon_world::level::{LevelAccess, LevelEvent};
        let world = &*self.level.world;
        if !(world.shape.min_y..world.shape.max_y()).contains(&y) || !world.loaded(x, z) {
            return false;
        }
        let state = world.block(x, y, z);
        let pos = BlockPos::new(x, y, z);
        if self.level.game_rules().block_drops {
            self.level.emit(LevelEvent::DropResources { pos, state });
        }
        let b = self.level.behaviours;
        b.remove_block(&mut *self.level, &mut *self.ticks, pos, false)
    }
}

/// A level hook's level that may only be read (`native_is_valid_bonemeal_target`, `native_is_bonemeal_success`): the
/// writes do nothing.
pub(super) struct Read<'a, 'w> {
    pub(super) level: &'a GameLevel<'w>,
}

impl LiveLevel for Read<'_, '_> {
    fn registry(&self) -> &'static BlockRegistry {
        self.level.registry
    }

    fn state(&self, [x, y, z]: [i32; 3]) -> Option<BlockStateId> {
        let world = &*self.level.world;
        if !(world.shape.min_y..world.shape.max_y()).contains(&y) || !world.loaded(x, z) {
            return None;
        }
        Some(world.block(x, y, z))
    }

    fn set_state(&mut self, _: [i32; 3], _: BlockStateId, _: i32) -> bool {
        false
    }

    fn in_tag(&self, block: &str, tag: &str) -> bool {
        self.level.items.block_in_tag(tag, block)
    }

    fn seed(&self) -> i64 {
        self.level.seed
    }

    fn height(&self) -> (i32, i32) {
        (self.level.world.shape.min_y, self.level.world.shape.height)
    }

    fn raw_brightness(&self, _: [i32; 3]) -> i32 {
        0
    }

    fn day_time(&self) -> i64 {
        self.level.world.day_time
    }

    fn client(&self) -> bool {
        self.level.client_side
    }

    fn schedule(&mut self, _: [i32; 3], _: &str, _: i32) -> bool {
        false
    }

    fn destroy(&mut self, _: [i32; 3]) -> bool {
        false
    }
}
