//! Polish Forests for Horizon (stage R9, `docs/rust-horizon/04-nightly-nowy-model.md`): the mod's code on Horizon's
//! mod API. The game is not patched: everything here is a hook, a registered generator or a part.
//!
//! The pure logic lives in `pf-core` (the landscape, habitat, surface, stand and tree models, golden-tested against
//! the Java mod) and `pf-horizon-place` (block names, chunk plans, object writers). In the repository they are path
//! crates; in the package the launcher builds they are modules of this crate (`pf-content`'s `native.rs` swaps the two
//! lines below; `check-package.sh` type-checks the result),
//! so the code names them `crate::pf_core` and `crate::place` in both.

extern crate pf_core;
extern crate pf_horizon_place as place;

mod ambience;
mod blocks;
mod commands;
mod config;
mod habitat_line;
mod parts;
mod running;
mod seasons;
mod spawn;
mod worldgen;
mod worlds;

use mod_api::{
    BiomeColorsEvent, ClientHost, ClientTickPostEvent, ConfigLoadingEvent, ConfigReloadingEvent, CreateSpawnPositionEvent,
    DebugEntryLinesEvent, Flow, Hooks, HostSide, LevelRef, LevelTickPostEvent, LevelUnloadEvent, RegisterCommandsEvent,
    RegisterConfigsEvent, RegisterDebugEntriesEvent, Registrar, RegistrationContext, RightClickBlockEvent, RunModCommandEvent,
    ServerAboutToStartEvent, ServerHost, ServerStartedEvent, ServerStoppedEvent,
};

const OVERWORLD: &str = "minecraft:overworld";

/// The mod: it holds no state of its own (the worlds are kept in `worlds`, the block tables in `blocks`, what the
/// running game's hooks share in their modules).
#[derive(Default)]
pub struct Mod;

/// A server level's tick has ended, or the level has just opened: what its hooks without a host read, the leaves
/// that fall and, with the Overworld, the reports of the finished searches.
fn server_level(host: &mut dyn ServerHost, level: LevelRef) {
    let Some(dimension) = level.dimension().id(host) else {
        return;
    };
    running::server_level(host, level, &dimension);
    parts::finish_falls(host, level, &dimension);
    if dimension == OVERWORLD {
        commands::deliver(host);
    }
}

/// Nothing of a server's world outlives it.
fn forget_server_world() {
    running::forget();
    parts::forget();
    commands::forget();
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        blocks::request(registrar);
        parts::register(registrar);
        worldgen::register(registrar);
    }

    fn server_about_to_start(&self, host: &mut dyn ServerHost, _: &mut ServerAboutToStartEvent) {
        // Before the server opens its worlds: the whole block table, and no world of an earlier game.
        blocks::resolve(host);
        worlds::forget();
        forget_server_world();
    }

    fn server_started(&self, host: &mut dyn ServerHost, _: &mut ServerStartedEvent) {
        if let Some(level) = host.level(OVERWORLD) {
            server_level(host, level);
        }
    }

    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        forget_server_world();
    }

    fn level_unload(&self, _: &mut dyn ServerHost, event: &mut LevelUnloadEvent<'_>) {
        if event.dimension == OVERWORLD {
            forget_server_world();
        }
    }

    fn level_tick_post(&self, host: HostSide, event: &mut LevelTickPostEvent) {
        if let HostSide::Server(host) = host {
            server_level(host, event.level);
        }
    }

    fn create_spawn_position(&self, host: &mut dyn ServerHost, event: &mut CreateSpawnPositionEvent<'_>) -> Flow {
        spawn::choose(host, event)
    }

    fn right_click_block(&self, host: HostSide, event: &mut RightClickBlockEvent<'_>) -> Flow {
        parts::right_click_block(host, event);
        Flow::Continue
    }

    fn register_commands(&self, _: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        commands::register(event);
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        commands::run(host, event)
    }

    fn register_configs(&self, _: HostSide, event: &mut RegisterConfigsEvent<'_>) {
        config::register(event);
    }

    fn config_loading(&self, _: HostSide, event: &mut ConfigLoadingEvent<'_>) {
        config::loaded(event.config);
    }

    fn config_reloading(&self, _: HostSide, event: &mut ConfigReloadingEvent<'_>) {
        config::loaded(event.config);
    }

    fn biome_colors(&self, host: &dyn ClientHost, event: &mut BiomeColorsEvent<'_>) {
        seasons::biome_colors(host, event);
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        seasons::client_tick(host);
        ambience::client_tick(host);
    }

    fn register_debug_entries(&self, _: &RegistrationContext, event: &mut RegisterDebugEntriesEvent<'_>) {
        habitat_line::register(event);
    }

    fn debug_entry_lines(&self, host: &dyn ClientHost, event: &mut DebugEntryLinesEvent<'_>) {
        habitat_line::lines(host, event);
    }
}
