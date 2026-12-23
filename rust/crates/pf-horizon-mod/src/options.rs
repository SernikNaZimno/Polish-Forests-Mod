//! The options of a "Poland" world: the Java mod's Customize screen (region scale, agriculture, managed forest
//! share, loose cover, Tatra), which Horizon has no screen for.
//!
//! A new world takes the options of the mod's config file (`config/polishforests-common.toml`) and keeps them in
//! its save, in the mod's folder of world data (`customize::WORLD_FILE`); a world opened again reads its own, so
//! the config file never changes a world that exists. The world's file is read when the server's first level
//! opens ([`level_loaded`]): the save is open by then and no chunk has been generated or loaded.
//!
//! In game: `level_load` of the level a world opens in comes before the world spawn is chosen and before any chunk
//! job, and `world_data_files` reads and writes the save's `horizon-mod-data/polishforests/` there.

use crate::place::customize;
use crate::place::mod_preset;
use crate::place::settings::Scale;
use crate::worlds;
use mod_api::{ConfigFileError, ConfigPath, ServerHost};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

/// The text of the mod's config file as last loaded.
static CONFIG: Mutex<Option<String>> = Mutex::new(None);
/// A server is starting and its world's options are not read yet.
static PENDING: AtomicBool = AtomicBool::new(false);

/// `config_loading` and `config_reloading`: the options of the worlds made from now on.
pub fn config_loaded(text: &str) {
    *CONFIG.lock().unwrap_or_else(|p| p.into_inner()) = Some(text.to_owned());
}

/// `server_about_to_start`: the world about to open has its own options, not the last world's.
pub fn server_about_to_start() {
    PENDING.store(true, Ordering::Relaxed);
    worlds::set_options(None);
}

/// `level_load` on the server: the first level of a starting server gives the world's options.
pub fn level_loaded(host: &mut dyn ServerHost) {
    if !PENDING.swap(false, Ordering::Relaxed) {
        return;
    }
    // A world of another type keeps no options of this mod. Where the Overworld's range cannot be read yet, the
    // world is taken for one of the mod's.
    let range = host.level("minecraft:overworld").and_then(|level| level.height(&*host));
    if range.is_some_and(|(min_y, height)| mod_preset::scale_of_range(min_y, height).is_none()) {
        return;
    }
    let Ok(path) = ConfigPath::new(customize::WORLD_FILE) else {
        return;
    };
    let text = match host.world_data_files().read(&path) {
        Ok(bytes) => kept(&String::from_utf8_lossy(&bytes)),
        Err(ConfigFileError::NotFound) => {
            let text = new_world();
            if let Err(e) = host.world_data_files().write(&path, text.as_bytes()) {
                eprintln!("Polish Forests: this world's options cannot be saved ({e:?}); it follows the config file each time it opens");
            }
            Some(text)
        }
        Err(e) => {
            eprintln!("Polish Forests: this world's options cannot be read ({e:?}); the world types' own are used");
            None
        }
    };
    if worlds::set_options(text) {
        eprintln!("Polish Forests: terrain was computed before this world's options were read; chunks made so far may not match them");
    }
}

/// The text of a world that has one, if every scale reads it.
fn kept(text: &str) -> Option<String> {
    for scale in [Scale::Realistic, Scale::Gameplay] {
        if let Err(e) = customize::of_world(text, worlds::preset(scale)) {
            eprintln!("Polish Forests: {} of this world is not readable ({e}); the world types' own options are used", customize::WORLD_FILE);
            return None;
        }
    }
    Some(text.to_owned())
}

/// The text a new world keeps: the config file's options. They are the same for both scales but the scale itself,
/// which the text does not hold.
fn new_world() -> String {
    let base = worlds::preset(Scale::Realistic);
    let config = CONFIG.lock().unwrap_or_else(|p| p.into_inner()).clone();
    let settings = match config.as_deref().map(|text| customize::apply(text, base)) {
        Some(Ok(settings)) => settings,
        Some(Err(e)) => {
            eprintln!("Polish Forests: config/polishforests-common.toml is not readable ({e}); the new world takes the world types' own options");
            base
        }
        None => base,
    };
    customize::world_text(&settings)
}
