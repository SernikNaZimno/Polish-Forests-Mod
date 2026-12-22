// HEAD helper of [[injection]]s "preset" (hook `frame` v1) and "preset_dedicated" (on
// `game::dedicated::Game::write_world_gen`), horizon-client: registers the world types "Poland" (1:1 scale), "Poland
// (Gameplay Scale)" and "Default + Polish Forests" (R8b) once. A dedicated server has no frame and reads `level-type`
// before its first tick, so it registers where it writes the settings of a new world.
// The label is a translation key; the content mod's lang files carry it. A failed registration (catalog full) is
// logged and the game goes on without the world type.
fn preset(_game: &crate::game::Game<'_>) {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        use crate::save::custom_presets::{self, CustomPreset};
        use horizon_world::worldgen::generator::polish_forests::preset;
        let all = [
            CustomPreset {
                id: preset::PRESET_ID,
                label: preset::PRESET_LABEL,
                overworld: preset::overworld,
                recognizes: preset::recognizes,
            },
            CustomPreset {
                id: preset::PRESET_GAMEPLAY_ID,
                label: preset::PRESET_GAMEPLAY_LABEL,
                overworld: preset::overworld_gameplay,
                recognizes: preset::recognizes_gameplay,
            },
            CustomPreset {
                id: preset::VANILLA_FORESTS_ID,
                label: preset::VANILLA_FORESTS_LABEL,
                overworld: preset::overworld_vanilla_forests,
                recognizes: preset::recognizes_vanilla_forests,
            },
        ];
        for one in all {
            // The other injection of this helper has its own `ONCE`.
            if custom_presets::by_id(one.id).is_some() {
                continue;
            }
            let id = one.id;
            if let Err(e) = custom_presets::register(one) {
                log::warn!("Polish Forests: world type {id} not registered: {e}");
            }
        }
    });
}
