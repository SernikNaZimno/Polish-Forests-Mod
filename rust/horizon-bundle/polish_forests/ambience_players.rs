// HEAD helpers of [[injection]]s "ambience_sprint" (hook `player_sprint` v1) and "ambience_logout" (hook
// `player_logged_out` v1), horizon-client: a sprinting player startles the jays; a player who leaves is forgotten.
fn ambience_player(player: u128, sprinting: Option<bool>) {
    use horizon_world::worldgen::generator::polish_forests::ambience;
    match sprinting {
        Some(s) => ambience::sprint(player, s),
        None => ambience::forget(player),
    }
}
