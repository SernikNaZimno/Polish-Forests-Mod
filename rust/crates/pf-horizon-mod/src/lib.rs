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

mod blocks;
mod spawn;
mod worldgen;
mod worlds;

use mod_api::{CreateSpawnPositionEvent, Flow, Hooks, Registrar, RegistrationContext, ServerAboutToStartEvent, ServerHost};

/// The mod: it holds no state of its own (the worlds are kept in `worlds`, the block tables in `blocks`).
#[derive(Default)]
pub struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        blocks::request(registrar);
        worldgen::register(registrar);
    }

    fn server_about_to_start(&self, host: &mut dyn ServerHost, _: &mut ServerAboutToStartEvent) {
        // Before the server opens its worlds: the whole block table, and no world of an earlier game.
        blocks::resolve(host);
        worlds::forget();
    }

    fn create_spawn_position(&self, host: &mut dyn ServerHost, event: &mut CreateSpawnPositionEvent<'_>) -> Flow {
        spawn::choose(host, event)
    }
}
