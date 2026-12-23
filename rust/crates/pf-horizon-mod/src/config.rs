//! The mod's config file, `config/polishforests-common.toml`: the switches of a running game (forest ambience, the
//! animals, the boar's rooting) and the options of the "Poland" worlds made from now on (`options`).

use crate::fauna;
use crate::options;
use crate::place::customize;
use crate::place::season::ambience::GAME_RULE_DEFAULT;
use mod_api::{Config, ConfigFile, ConfigKind, RegisterConfigsEvent};
use std::sync::atomic::{AtomicBool, Ordering};

const MOD_ID: &str = "polishforests";

static FOREST_AMBIENCE: AtomicBool = AtomicBool::new(GAME_RULE_DEFAULT);

/// `register_configs`: the common config (every game of the process reads it).
pub fn register(event: &mut RegisterConfigsEvent<'_>) {
    event.configs.push(Config::new(MOD_ID, ConfigKind::Common, customize::DEFAULT));
}

/// `config_loading` and `config_reloading`: the text of a config file, the mod's or another mod's.
pub fn loaded(config: &ConfigFile) {
    if config.mod_id == MOD_ID && config.kind == ConfigKind::Common {
        FOREST_AMBIENCE.store(customize::forest_ambience(&config.text), Ordering::Relaxed);
        // `forest_fauna` and `boar_rooting` are the fauna's.
        fauna::set_options(&config.text);
        options::config_loaded(&config.text);
    }
}

/// Whether the forest ambience plays.
pub fn forest_ambience() -> bool {
    FOREST_AMBIENCE.load(Ordering::Relaxed)
}
