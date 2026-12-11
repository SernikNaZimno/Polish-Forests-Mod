// HEAD helper of [[injection]] "command_replies" (hook `server_tick` v1, horizon-client): the replies of the finished
// `/polishforests` searches, each to its player (dropped when they left).
fn command_replies(game: &mut crate::game::Game<'_>) {
    use horizon_world::worldgen::generator::polish_forests::commands as pf;
    for (player, replies) in pf::finished() {
        for reply in &replies {
            game.native_tell(player, text(reply));
        }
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
