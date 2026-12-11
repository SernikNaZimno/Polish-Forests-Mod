// HEAD helper of [[injection]] "command" (hook `perform_command` v1, horizon-client): a player's `/polishforests`
// line. The immediate replies answer as the command's feedback; a search runs on its own thread and its replies come
// with the server tick ([[injection]] "command_replies").
fn command(
    game: &mut crate::game::Game<'_>,
    player: &horizon_client::mod_api::NativeServerPlayer,
    command: &str,
    ran: &mut bool,
) {
    use horizon_world::worldgen::generator::polish_forests::commands as pf;
    let fauna = {
        let mobs: Vec<(String, [f64; 3])> =
            game.native_mobs(&player.dimension).into_iter().map(|m| (m.kind, m.pos)).collect();
        pf::fauna(command, player.position, &mobs)
    };
    let Some(replies) = fauna.or_else(|| pf::perform(command, player.uuid, &player.dimension, player.position)) else {
        return;
    };
    *ran = true;
    for reply in &replies {
        game.native_feedback(text(reply));
    }
}

/// A reply of the commands as a chat line (a failure in red, as `sendFailure`).
fn text(reply: &horizon_world::worldgen::generator::polish_forests::place::commands::Reply) -> horizon_client::text::Text {
    let line = msg(&reply.msg);
    if reply.failure { line.with_style(&color(0xFF5555)) } else { line }
}

fn color(rgb: u32) -> horizon_client::text::Style {
    horizon_client::text::Style { color: Some(rgb), ..Default::default() }
}

fn msg(m: &horizon_world::worldgen::generator::polish_forests::place::commands::Msg) -> horizon_client::text::Text {
    use horizon_client::text::{ClickEvent, Style, Text};
    use horizon_world::worldgen::generator::polish_forests::place::commands::Msg;
    match m {
        Msg::Translate { key, args } => Text::translate(key, &args.iter().map(msg).collect::<Vec<_>>()),
        Msg::Literal(s) => Text::literal(s.clone()),
        Msg::Colored(inner, rgb) => msg(inner).with_style(&color(*rgb)),
        Msg::Italic(inner) => msg(inner).with_style(&Style { italic: Some(true), ..Default::default() }),
        Msg::Suggest { text, command, hover } => msg(text).with_style(&Style {
            click: Some(ClickEvent::SuggestCommand(command.clone())),
            hover: Some(Box::new(msg(hover))),
            ..Default::default()
        }),
        Msg::Teleport { x, y, z } => Text::teleport_link(*x, *y, *z),
        Msg::Concat(parts) => parts.iter().fold(Text::empty(), |t, p| t.append(msg(p))),
    }
}
