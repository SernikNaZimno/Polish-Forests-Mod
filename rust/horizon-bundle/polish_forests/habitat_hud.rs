// HEAD helper of [[injection]] "habitat_hud" (hook `hud` v1, horizon-client): with F3 open, the habitat of the column at
// the player's feet (Java `HabitatDebugEntry`, R8a-3) in a box at the bottom left, as F3 takes both top corners. Like
// Java's entry it needs the server's world, so it shows nothing on a remote server.
fn habitat_hud(
    game: &mut crate::game::Game<'_>,
    batch: &mut horizon_client::hud::HudBatch,
    corners: &mut horizon_client::extras_hud::Corners,
) {
    use horizon_client::extras::Corner;
    use horizon_world::worldgen::generator::polish_forests::commands;
    if !game.debug || !game.native_on("polishforests") {
        return;
    }
    let Some(p) = game.native_player() else { return };
    let feet = [p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32];
    let Some(line) = commands::habitat_line(p.dimension, feet) else { return };
    let text = msg(&line).plain();
    if text.is_empty() || !game.native_corner_shown(Corner::BottomLeft) {
        return;
    }
    let w = game.native_text_width(&text) + 4.0;
    let (x, y) = corners.place(Corner::BottomLeft, w, 12.0);
    game.native_fill(batch, [x, y, w, 12.0], 0x9050_5050);
    game.native_text(batch, &text, [x + 2.0, y + 2.0], 0xE0E0E0, false);
}

fn msg(m: &horizon_world::worldgen::generator::polish_forests::place::commands::Msg) -> horizon_client::text::Text {
    use horizon_client::text::Text;
    use horizon_world::worldgen::generator::polish_forests::place::commands::Msg;
    match m {
        Msg::Translate { key, args } => Text::translate(key, &args.iter().map(msg).collect::<Vec<_>>()),
        Msg::Literal(s) => Text::literal(s.clone()),
        Msg::Colored(inner, _) | Msg::Italic(inner) => msg(inner),
        Msg::Suggest { text, .. } => msg(text),
        Msg::Teleport { x, y, z } => Text::teleport_link(*x, *y, *z),
        Msg::Concat(parts) => parts.iter().fold(Text::empty(), |t, p| t.append(msg(p))),
    }
}
