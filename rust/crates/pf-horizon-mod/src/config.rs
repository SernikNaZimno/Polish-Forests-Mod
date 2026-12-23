//! The mod's config file, `config/polishforests-common.toml`: the switches of a running game.
//!
//! The Java mod's Customize screen (region scale, agriculture, managed forest share, loose cover, caves, Tatra) is
//! not here: a "Poland" world of this port is generated from its world type's preset alone (`worlds::settings`),
//! and the game gives a generator nothing of a world's own settings to keep other values in.

use crate::fauna;
use crate::place::customize;
use crate::place::season::ambience::GAME_RULE_DEFAULT;
use mod_api::{Config, ConfigFile, ConfigKind, RegisterConfigsEvent};
use std::sync::atomic::{AtomicBool, Ordering};

const MOD_ID: &str = "polishforests";

/// The text of a missing file.
const DEFAULT: &str = "# Polish Forests\n\
\n\
# The forest ambience: birds, woodpeckers and owls by habitat, season and hour, heard among tall trees\n\
# (the Java mod's game rule polishforests:forest_ambience).\n\
forest_ambience = true\n\
\n\
# The animals of the mod (roe deer, wild boar, red squirrel, Eurasian jay) and the frogs of the frog spawner\n\
# appear; animals already in the world stay (the Java mod's game rule polishforests:forest_fauna).\n\
forest_fauna = true\n\
\n\
# The wild boar roots up the ground and leaves mud at a wallow (the Java mod's game rule\n\
# polishforests:boar_rooting; vanilla's mob_griefing rules it too).\n\
boar_rooting = true\n";

static FOREST_AMBIENCE: AtomicBool = AtomicBool::new(GAME_RULE_DEFAULT);

/// `register_configs`: the common config (every game of the process reads it).
pub fn register(event: &mut RegisterConfigsEvent<'_>) {
    event.configs.push(Config::new(MOD_ID, ConfigKind::Common, DEFAULT));
}

/// `config_loading` and `config_reloading`: the text of a config file, the mod's or another mod's.
pub fn loaded(config: &ConfigFile) {
    if config.mod_id == MOD_ID && config.kind == ConfigKind::Common {
        FOREST_AMBIENCE.store(customize::forest_ambience(&config.text), Ordering::Relaxed);
        // `forest_fauna` and `boar_rooting` are the fauna's.
        fauna::set_options(&config.text);
    }
}

/// Whether the forest ambience plays.
pub fn forest_ambience() -> bool {
    FOREST_AMBIENCE.load(Ordering::Relaxed)
}
