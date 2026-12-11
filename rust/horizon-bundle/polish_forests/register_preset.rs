// HEAD helper of [[injection]] "preset" (hook `frame` v1, horizon-client): registers the world types "Poland" (1:1
// scale), "Poland (Gameplay Scale)" and "Default + Polish Forests" (R8b) once.
// The label is a translation key; the content mod's lang files carry it. A failed registration (catalog full, id
// taken) is logged and the game goes on without the world type.
fn preset(_game: &mut crate::game::Game<'_>) {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        use horizon_world::worldgen::generator::polish_forests::preset;
        let registered = crate::save::custom_presets::register(crate::save::custom_presets::CustomPreset {
            id: preset::PRESET_ID,
            label: preset::PRESET_LABEL,
            overworld: preset::overworld,
            recognizes: preset::recognizes,
        });
        if let Err(e) = registered {
            log::warn!("Polish Forests: world type not registered: {e}");
        }
        let registered = crate::save::custom_presets::register(crate::save::custom_presets::CustomPreset {
            id: preset::PRESET_GAMEPLAY_ID,
            label: preset::PRESET_GAMEPLAY_LABEL,
            overworld: preset::overworld_gameplay,
            recognizes: preset::recognizes_gameplay,
        });
        if let Err(e) = registered {
            log::warn!("Polish Forests: world type (gameplay scale) not registered: {e}");
        }
        let registered = crate::save::custom_presets::register(crate::save::custom_presets::CustomPreset {
            id: preset::VANILLA_FORESTS_ID,
            label: preset::VANILLA_FORESTS_LABEL,
            overworld: preset::overworld_vanilla_forests,
            recognizes: preset::recognizes_vanilla_forests,
        });
        if let Err(e) = registered {
            log::warn!("Polish Forests: world type Default + Polish Forests not registered: {e}");
        }
    });
}
