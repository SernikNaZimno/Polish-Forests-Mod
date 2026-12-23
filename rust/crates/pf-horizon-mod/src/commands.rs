//! The `/polishforests` commands (`place::commands`): `find`, `elevation` and `highest` for operators, `list` and
//! `here` for everyone, and the fauna's census `fauna` for operators (`fauna::census`). They describe a "Poland"
//! Overworld, or the habitat biomes of a vanilla Overworld that holds the mod's biome region (`here`, `find biome`,
//! the sea, a river, a beach and the anthills of `find`, `list`; `place::commands::region`).
//!
//! The game parses a line against the registered usages and checks the usage's level; the pure parser then reads
//! the same line again for its own ranges and messages. A search answers at once ("Searching for ...") and goes on
//! by itself: on a thread of its own in a "Poland" world, with the server's ticks in a world of the region
//! (`region_search`). Its report is told to the player after a later server tick ([`deliver`]).

use crate::place::commands::vanilla::LevelBiome;
use crate::place::commands::{self as pure, Msg, Reply};
use crate::place::mod_preset;
use crate::place::settings::Scale;
use crate::place::vanilla_forests::VanillaForestWorld;
use crate::{fauna, region_search, regions, worlds};
use mod_api::{
    Command, CommandArgumentValue, CommandInvocation, CommandSource, DimensionKey, Flow, RegisterCommandsEvent, RunModCommandEvent,
    ServerHost, Text, TextHover, text::TextClick,
};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

const ROOT: &str = "polishforests";
/// The words after the root this module answers.
const WORDS: [&str; 5] = ["find", "elevation", "highest", "list", "here"];
/// The word of the fauna's census, answered by the fauna.
const FAUNA: &str = "fauna";
const OVERWORLD: &str = "minecraft:overworld";
/// The base temperature of a biome the level does not know.
const UNKNOWN_BASE: f32 = 0.8;

/// Who a search reports to: a player, or `None` for a source that is not one (the console, a command block).
pub type Asker = Option<u128>;

/// The reports of the finished searches, waiting for a server tick.
static REPORTS: Mutex<Vec<(Asker, Vec<Reply>)>> = Mutex::new(Vec::new());
/// The stop flag of each asker's running search (a new search of the same asker stops the old one).
static RUNNING: Mutex<Option<HashMap<Asker, Arc<AtomicBool>>>> = Mutex::new(None);

/// `register_commands`: the usages with their operator levels.
pub fn register(event: &mut RegisterCommandsEvent<'_>) {
    for (usage, level) in pure::usages().into_iter().chain(fauna::usage()) {
        event.commands.push(if level == 0 { Command::new(&usage) } else { Command::op(&usage, level) });
    }
}

/// The line the player typed, without its slash: the usage's words, then its arguments in their order (every
/// usage of the mod has its arguments last).
fn line(command: &CommandInvocation) -> String {
    let mut line = command.literals.join(" ");
    for argument in &command.arguments {
        let word = match &argument.value {
            CommandArgumentValue::String(word) => word.clone(),
            CommandArgumentValue::Integer(number) => number.to_string(),
            _ => continue,
        };
        line.push(' ');
        line.push_str(&word);
    }
    line
}

/// The seed and the scale of the server's Overworld when it is a "Poland" level.
fn poland(host: &dyn ServerHost) -> Option<(i64, Scale)> {
    let level = host.level(OVERWORLD)?;
    let (min_y, height) = level.height(host)?;
    Some((level.seed(host)?, mod_preset::scale_of_range(min_y, height)?))
}

/// `run_mod_command`: a line of the mod's command, already allowed to its source.
///
/// In game: the usages register as written (`[radius_km:integer]` optional, the literal `find biome` beside
/// `find <target:word>`), and `feedback` reaches the source of the command being run.
pub fn run(host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
    let command = event.command;
    let words = &command.literals;
    if words.first().map(String::as_str) != Some(ROOT) {
        return Flow::Continue;
    }
    if words.get(1).map(String::as_str) == Some(FAUNA) {
        for reply in fauna::census(&*host, command, &line(command)) {
            let _ = host.commands().feedback(text(&reply));
        }
        return Flow::Cancel;
    }
    if !words.get(1).is_some_and(|word| WORDS.contains(&word.as_str())) {
        return Flow::Continue;
    }
    let asker = match event.source {
        CommandSource::Player { player, .. } => Some(player.uuid()),
        _ => None,
    };
    for reply in answer(&*host, command, asker) {
        let _ = host.commands().feedback(text(&reply));
    }
    Flow::Cancel
}

/// The immediate replies of a command; a search it starts goes on by itself.
fn answer(host: &dyn ServerHost, invocation: &CommandInvocation, asker: Asker) -> Vec<Reply> {
    let command = match pure::parse(&line(invocation)) {
        Ok(command) => command,
        Err(message) => return vec![Reply::fail(message)],
    };
    if command == pure::Command::List {
        return pure::list();
    }
    // The commands describe the Overworld, from where the command runs in it: a "Poland" one, or a vanilla one
    // that holds the mod's biome region.
    let overworld = invocation.dimension == DimensionKey::OVERWORLD;
    let Some((seed, scale)) = poland(host).filter(|_| overworld) else {
        let region = if overworld { regions::region_world_at(host, invocation.position) } else { None };
        return match region {
            Some(world) => region_answer(host, &world, &command, invocation, asker),
            None => vec![Reply::fail(Msg::key("polishforests.command.not_poland"))],
        };
    };
    let started = worlds::with_world(seed, scale, |world| pure::start(world, &command, invocation.position));
    if let Some(search) = started.search {
        let stop = begin(asker);
        let ended = stop.clone();
        let spawned = std::thread::Builder::new().name("polishforests-search".into()).spawn(move || {
            // The thread takes the world for itself (`worlds` keeps one per thread, shared by all).
            let replies = worlds::with_world(seed, scale, |world| search.run(world, &stop));
            if !stop.load(Ordering::Relaxed) {
                REPORTS.lock().unwrap_or_else(|p| p.into_inner()).push((asker, replies));
            }
            end(asker, &stop);
        });
        // No thread to search on: the asker has no running search to stop.
        if spawned.is_err() {
            end(asker, &ended);
        }
    }
    started.replies
}

/// The immediate replies of a command in a vanilla Overworld that holds the mod's biome region (Java: the world
/// type "Default + Polish Forests"); a search it starts goes on with the server's ticks.
///
/// In game: `biome_at` is the level's biome at a block of a loaded chunk (`LevelReader.getBiome`), and
/// `biome_properties` has its base temperature.
fn region_answer(
    host: &dyn ServerHost,
    world: &VanillaForestWorld,
    command: &pure::Command,
    invocation: &CommandInvocation,
    asker: Asker,
) -> Vec<Reply> {
    let at = invocation.position;
    let biome = host.level(OVERWORLD).and_then(|level| {
        let name = level.biome_at(host, at.map(|v| v.floor() as i32))?;
        let temperature = level.biome_properties(host, &name).map_or(UNKNOWN_BASE, |properties| properties.temperature);
        Some(LevelBiome { name, temperature })
    });
    let started = pure::region::start(world, command, at, biome.as_ref());
    if let Some(search) = started.search {
        region_search::start(world, search, asker, begin(asker));
    }
    started.replies
}

/// The stop flag of a new search of an asker; their running search, if any, is stopped.
fn begin(asker: Asker) -> Arc<AtomicBool> {
    let stop = Arc::new(AtomicBool::new(false));
    let mut running = RUNNING.lock().unwrap_or_else(|p| p.into_inner());
    if let Some(old) = running.get_or_insert_with(HashMap::new).insert(asker, stop.clone()) {
        old.store(true, Ordering::Relaxed);
    }
    stop
}

/// The search with this stop flag is over: its asker has no running search to stop, unless a newer one took its
/// place.
pub fn end(asker: Asker, stop: &Arc<AtomicBool>) {
    let mut running = RUNNING.lock().unwrap_or_else(|p| p.into_inner());
    if let Some(searches) = running.as_mut()
        && searches.get(&asker).is_some_and(|mine| Arc::ptr_eq(mine, stop))
    {
        searches.remove(&asker);
    }
}

/// After a server tick: the reports of the searches finished since the last one, each to its player (dropped when
/// they left). A report nobody in the game asked for goes to the server's log.
pub fn deliver(host: &mut dyn ServerHost) {
    let mut reports = std::mem::take(&mut *REPORTS.lock().unwrap_or_else(|p| p.into_inner()));
    // The searches of a world of the region go on with this tick.
    reports.extend(region_search::tick(&*host));
    for (asker, replies) in reports {
        let player = asker.and_then(|uuid| host.player(uuid));
        for reply in &replies {
            match (asker, player) {
                (Some(_), Some(player)) => {
                    let _ = player.tell(host, text(reply));
                }
                (Some(_), None) => {}
                (None, _) => {
                    if let Ok(line) = host.text_string(&text(reply)) {
                        println!("[polishforests] {line}");
                    }
                }
            }
        }
    }
}

/// Stops every search and drops the reports (the world they describe is closing).
pub fn forget() {
    if let Some(searches) = RUNNING.lock().unwrap_or_else(|p| p.into_inner()).take() {
        for stop in searches.values() {
            stop.store(true, Ordering::Relaxed);
        }
    }
    REPORTS.lock().unwrap_or_else(|p| p.into_inner()).clear();
    region_search::forget();
}

// ------------------------------------------------------------------------------------------------------- texts

fn color(rgb: u32) -> String {
    format!("#{:06X}", rgb & 0x00FF_FFFF)
}

/// A reply as a chat line (a failure in red, as `sendFailure`).
fn text(reply: &Reply) -> Text {
    let mut line = Text::literal("").append(message(&reply.msg));
    if reply.failure {
        line.style.color = Some(color(0xFF5555));
    }
    line
}

/// A message tree of the pure code as a text component (the translation keys stay keys: the reader's language
/// resolves them).
pub fn message(msg: &Msg) -> Text {
    match msg {
        Msg::Translate { key, args } => Text::translate(key.clone(), args.iter().map(message).collect()),
        Msg::Literal(text) => Text::literal(text.clone()),
        Msg::Colored(inner, rgb) => {
            let mut text = message(inner);
            text.style.color = Some(color(*rgb));
            text
        }
        Msg::Italic(inner) => {
            let mut text = message(inner);
            text.style.italic = Some(true);
            text
        }
        Msg::Suggest { text, command, hover } => {
            let mut text = message(text);
            text.style.click = Some(TextClick::SuggestCommand(command.clone()));
            text.style.hover = Some(TextHover::Text(Box::new(message(hover))));
            text
        }
        Msg::Teleport { x, y, z } => teleport(*x, *y, *z),
        Msg::Concat(parts) => parts.iter().fold(Text::literal(""), |all, part| all.append(message(part))),
    }
}

/// Coordinates as vanilla's commands print them: green, in square brackets, a click puts the teleport in the chat
/// box (`~` for a height that is not known).
fn teleport(x: i32, y: Option<i32>, z: i32) -> Text {
    let y = y.map_or_else(|| "~".to_owned(), |y| y.to_string());
    let number = |n: String| Text::literal(n);
    let coordinates = Text::translate("chat.coordinates", vec![number(x.to_string()), number(y.clone()), number(z.to_string())]);
    let mut link = Text::translate("chat.square_brackets", vec![coordinates]);
    link.style.color = Some("green".to_owned());
    link.style.click = Some(TextClick::SuggestCommand(format!("/tp @s {x} {y} {z}")));
    link.style.hover = Some(TextHover::Text(Box::new(Text::translate("chat.coordinates.tooltip", Vec::new()))));
    link
}
