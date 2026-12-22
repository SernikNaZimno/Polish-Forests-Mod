//! The bodies of the mod's animals in Horizon's world (stage R7-2). Horizon's content mods cannot add a living entity
//! type, so each species is a vanilla mob (its body: movement, collision, physics, saving), silent, that the native mod
//! names and draws with the species' own GeckoLib model ([`super::geo`], `native_mob_submit`).
//!
//! The custom name is the animal's tag, read by the server half (which mob is ours, its lasting traits) and by every
//! client (what to draw: the texture variant, the hidden bones, the action of the animation):
//!
//! ```text
//! polishforests:<species>|<traits>|<variant>|<hidden bones>|<action>
//! polishforests:roe_deer|mg|buck_summer||EAT
//! ```
//!
//! The traits are letters: `m` a male (the buck, the boar), `d` the squirrel's dark morph, `c` a squirrel that eats
//! cones, `e` a buck that casts its antlers early, `g` an animal of the spawn at generation (it never despawns; the
//! others are wanderers of the fauna spawner); digits after them are the rank of a wild boar in its sounder (Java's
//! saved `Seniority`, 0-19; none for 0). The client hides the name tag of such a mob (`fauna_name_tags.rs`).

use super::profile::Species;
use super::{jay, jay_flight, rhythm, roe_deer, squirrel, wild_boar, Action, SubSeason, Vec3};

/// The prefix of the name of every animal of the mod.
pub const PREFIX: &str = "polishforests:";

/// The vanilla mob that carries a species: a body of about the size that moves as the animal does on the ground
/// (the jay's flies), without the vanilla mob's own behaviour that would show (a goat's ramming, a sheep eating the
/// grass, a fox's hunting).
pub fn base_kind(species: Species) -> &'static str {
    match species {
        Species::RoeDeer => "minecraft:cow",
        Species::WildBoar => "minecraft:pig",
        Species::RedSquirrel => "minecraft:rabbit",
        Species::EurasianJay => "minecraft:parrot",
    }
}

/// The species of a spawn egg of the mod (the item `polishforests:<species>_spawn_egg`).
pub fn egg_species(item: &str) -> Option<Species> {
    let species = item.strip_prefix(PREFIX)?.strip_suffix("_spawn_egg")?;
    Species::ALL.into_iter().find(|s| s.id() == species)
}

/// The lasting traits of an animal (Java: its saved fields `Buck`, `Male`, `Dark`, `Cone`, the UUID draw of its
/// antlers, `Wanderer`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Traits {
    pub male: bool,
    pub dark: bool,
    pub cone: bool,
    pub early_shedder: bool,
    /// From the spawn at generation: never despawns.
    pub generation: bool,
    /// The rank of a wild boar in its sounder (Java's saved field `Seniority`: 0-9, a leader 10-19); 0 for the others.
    pub seniority: u8,
}

impl Traits {
    pub fn code(&self) -> String {
        let mut s = String::new();
        for (on, c) in [(self.male, 'm'), (self.dark, 'd'), (self.cone, 'c'), (self.early_shedder, 'e'), (self.generation, 'g')] {
            if on {
                s.push(c);
            }
        }
        if self.seniority > 0 {
            s.push_str(&self.seniority.to_string());
        }
        s
    }

    pub fn parse(s: &str) -> Traits {
        Traits {
            male: s.contains('m'),
            dark: s.contains('d'),
            cone: s.contains('c'),
            early_shedder: s.contains('e'),
            generation: s.contains('g'),
            seniority: s.chars().filter(char::is_ascii_digit).collect::<String>().parse().unwrap_or(0),
        }
    }
}

/// What a client draws of an animal: its texture variant, the bones not drawn and the action of its animation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Look {
    pub variant: String,
    pub hidden: String,
    pub action: Action,
}

/// The tag of an animal (its name).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tag {
    pub species: Species,
    pub traits: Traits,
    pub look: Look,
}

fn action_id(a: Action) -> &'static str {
    match a {
        Action::NONE => "NONE",
        Action::EAT => "EAT",
        Action::REST => "REST",
        Action::ALERT => "ALERT",
        Action::ROOT => "ROOT",
        Action::WALLOW => "WALLOW",
    }
}

fn action_of(s: &str) -> Action {
    match s {
        "EAT" => Action::EAT,
        "REST" => Action::REST,
        "ALERT" => Action::ALERT,
        "ROOT" => Action::ROOT,
        "WALLOW" => Action::WALLOW,
        _ => Action::NONE,
    }
}

impl Tag {
    /// The name of the mob.
    pub fn name(&self) -> String {
        format!(
            "{PREFIX}{}|{}|{}|{}|{}",
            self.species.id(),
            self.traits.code(),
            self.look.variant,
            self.look.hidden,
            action_id(self.look.action)
        )
    }

    /// The tag of a mob's name, `None` for any other name.
    pub fn parse(name: &str) -> Option<Tag> {
        let rest = name.strip_prefix(PREFIX)?;
        let mut parts = rest.split('|');
        let species = Species::by_id(parts.next()?)?;
        let traits = Traits::parse(parts.next().unwrap_or(""));
        let variant = parts.next().unwrap_or("").to_owned();
        let hidden = parts.next().unwrap_or("").to_owned();
        let action = action_of(parts.next().unwrap_or(""));
        let variant = if variant.is_empty() { default_variant(species).to_owned() } else { variant };
        Some(Tag { species, traits, look: Look { variant, hidden, action } })
    }

    /// The atlas sprite of the variant's texture (`polishforests:entity/<species>/<variant>`).
    pub fn sprite(&self) -> String {
        format!("{PREFIX}entity/{}/{}", self.species.id(), self.look.variant)
    }
}

/// Whether a mob's name is one of the mod's animals (cheap, for every mob of a frame).
pub fn is_ours(name: Option<&str>) -> bool {
    name.is_some_and(|n| n.starts_with(PREFIX) && n.contains('|'))
}

/// The species of a mob's name, `None` for any other name (cheap: the game side asks it for every mob of ours, every
/// tick).
pub fn species_of(name: &str) -> Option<Species> {
    let rest = name.strip_prefix(PREFIX)?;
    Species::by_id(&rest[..rest.find('|')?])
}

/// The variant of a species when the name gives none (the renderers' defaults).
pub fn default_variant(species: Species) -> &'static str {
    match species {
        Species::RoeDeer => "doe_summer",
        Species::WildBoar => wild_boar::SOW,
        Species::RedSquirrel => "red_summer",
        Species::EurasianJay => jay::VARIANT,
    }
}

/// An `individual` draw whose early casting of the antlers is `early` (the name keeps only that bit).
fn individual(early: bool) -> i64 {
    (0..64).find(|&i| roe_deer::early_shedder(i) == early).unwrap_or(0)
}

/// The look of an animal in a sub-season (Java `variant()` and `hiddenBones()` of the species; the roe deer's flared
/// rump patch while alarmed; the squirrel's food while eating). The jay's is the one without an acorn: its mind shows
/// the acorn it carries ([`jay::hidden_bones`]).
pub fn look(species: Species, traits: Traits, baby: bool, sub: SubSeason, action: Action, flared: bool) -> Look {
    let winter = rhythm::seasonal(species, sub).winter_coat;
    let (variant, hidden) = match species {
        Species::RoeDeer => {
            let antlers = roe_deer::antlers(sub, traits.male, baby, individual(traits.early_shedder));
            (roe_deer::variant(baby, traits.male, winter, antlers, flared), roe_deer::hidden_bones(traits.male, baby, antlers).to_owned())
        }
        Species::WildBoar => (wild_boar::variant(traits.male, baby).to_owned(), wild_boar::hidden_bones(traits.male, baby).to_owned()),
        Species::RedSquirrel => (squirrel::variant(traits.dark, winter), squirrel::hidden_bones(winter, action == Action::EAT, traits.cone)),
        Species::EurasianJay => (jay::VARIANT.to_owned(), jay::hidden_bones(false).to_owned()),
    };
    Look { variant, hidden, action }
}

/// The look keys of the fauna report (`looks()` of the species: `young`, then the coat, the antlers, the sex or the
/// morph), in the sub-season `sub`.
pub fn looks(species: Species, traits: Traits, baby: bool, sub: SubSeason) -> Vec<String> {
    let winter = rhythm::seasonal(species, sub).winter_coat;
    let mut out: Vec<String> = if baby && species != Species::RoeDeer { vec!["young".to_owned()] } else { Vec::new() };
    match species {
        Species::RoeDeer => {
            let antlers = roe_deer::antlers(sub, traits.male, baby, individual(traits.early_shedder));
            out.extend(roe_deer::looks(baby, traits.male, winter, antlers));
        }
        Species::WildBoar if !baby => out.extend(wild_boar::looks(traits.male, false).into_iter().map(String::from)),
        Species::RedSquirrel => out.extend(squirrel::looks(traits.dark, winter).into_iter().map(String::from)),
        Species::WildBoar | Species::EurasianJay => {}
    }
    out
}

/// The animation a client plays for an animal: the species' `animate` from the frame's walk speed (vanilla's
/// `walkAnimationSpeed`, four times the blocks per tick, at most 1; GeckoLib's `isMoving` is above 0.015), whether it
/// stands on the ground, its action and the move of its body in the last tick (`motion`, blocks; only the jay's
/// matters).
///
/// Java synchronizes the kind of the jay's flight (`JayFlight.Kind`); here a client tells it from what it sees: off
/// the ground the jay flies, and it glides on a descent steeper than [`jay_flight::GLIDE_SLOPE`] faster than six
/// tenths of its cruise speed, which is the rule of `JayFlight.tick` on the velocity the body moves by. A jay that
/// drops without a route flaps too (Java plays its ground animation then).
pub fn animation(species: Species, walk_speed: f32, on_ground: bool, action: Action, motion: Vec3) -> &'static str {
    let speed = f64::from(walk_speed) / 4.0;
    let moving = walk_speed > 0.015;
    match species {
        Species::RoeDeer => roe_deer::animation(moving, speed, action),
        Species::WildBoar => wild_boar::animation(moving, speed, action),
        Species::RedSquirrel => squirrel::animation(squirrel::MotionKind::GROUND, moving, speed, action),
        Species::EurasianJay => {
            let flight = if on_ground {
                jay::FlightKind::GROUND
            } else if jay::glides(motion, jay_flight::GLIDE_SLOPE) && motion.length() > jay::CRUISE_SPEED * 0.6 {
                jay::FlightKind::GLIDE
            } else {
                jay::FlightKind::FLY
            };
            jay::animation(flight, moving, speed, action)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_round_trip_and_other_names_are_not_ours() {
        let t = Tag {
            species: Species::RoeDeer,
            traits: Traits { male: true, generation: true, ..Default::default() },
            look: Look { variant: "buck_summer".into(), hidden: String::new(), action: Action::EAT },
        };
        assert_eq!(t.name(), "polishforests:roe_deer|mg|buck_summer||EAT");
        assert_eq!(Tag::parse(&t.name()), Some(t.clone()));
        assert_eq!(t.sprite(), "polishforests:entity/roe_deer/buck_summer");
        assert!(is_ours(Some(&t.name())));
        assert!(!is_ours(Some("Bessie")) && !is_ours(None) && !is_ours(Some("polishforests:roe_deer")));
        assert_eq!(Tag::parse("Bessie"), None);
        assert_eq!(Tag::parse("polishforests:wolf|||"), None);
        // A bare name of a species draws its default look.
        let bare = Tag::parse("polishforests:wild_boar|").unwrap();
        assert_eq!((bare.look.variant.as_str(), bare.look.action), ("sow", Action::NONE));
        // The rank of a sow in her sounder.
        let sow = Tag { species: Species::WildBoar, traits: Traits { generation: true, seniority: 14, ..Default::default() }, look: bare.look.clone() };
        assert_eq!(sow.name(), "polishforests:wild_boar|g14|sow||NONE");
        assert_eq!(Tag::parse(&sow.name()), Some(sow));
    }

    #[test]
    fn the_look_follows_the_species_rules() {
        use SubSeason::*;
        let buck = Traits { male: true, ..Default::default() };
        let l = look(Species::RoeDeer, buck, false, MID_SUMMER, Action::NONE, false);
        assert_eq!((l.variant.as_str(), l.hidden.as_str()), ("buck_summer", ""));
        let l = look(Species::RoeDeer, buck, false, MID_WINTER, Action::NONE, true);
        assert_eq!((l.variant.as_str(), l.hidden.as_str()), ("buck_winter_flared", ""));
        let l = look(Species::RoeDeer, buck, false, LATE_AUTUMN, Action::NONE, false);
        assert_eq!(l.hidden, roe_deer::ANTLER_BONES, "cast antlers");
        let early = Traits { early_shedder: true, ..buck };
        assert_eq!(look(Species::RoeDeer, early, false, MID_AUTUMN, Action::NONE, false).hidden, roe_deer::ANTLER_BONES);
        assert_eq!(look(Species::RoeDeer, buck, false, MID_AUTUMN, Action::NONE, false).hidden, "");
        assert_eq!(look(Species::RoeDeer, Traits::default(), true, MID_SUMMER, Action::NONE, false).variant, "kid");
        assert_eq!(look(Species::WildBoar, buck, false, MID_SUMMER, Action::ROOT, false).variant, "boar");
        assert_eq!(look(Species::WildBoar, Traits::default(), false, MID_SUMMER, Action::NONE, false).hidden, wild_boar::TUSKS);
        let sq = Traits { dark: true, cone: true, ..Default::default() };
        let l = look(Species::RedSquirrel, sq, false, MID_WINTER, Action::EAT, false);
        assert_eq!((l.variant.as_str(), l.hidden.as_str()), ("dark_winter", "food_nut"));
        assert_eq!(look(Species::EurasianJay, Traits::default(), false, MID_SUMMER, Action::NONE, false).hidden, jay::ACORN);
        for s in Species::ALL {
            // Every variant is a texture of the mod.
            let v = look(s, Traits::default(), false, MID_SUMMER, Action::NONE, false).variant;
            let path = format!("{}/../../../src/main/resources/assets/polishforests/textures/entity/{}/{v}.png", env!("CARGO_MANIFEST_DIR"), s.id());
            assert!(std::path::Path::new(&path).exists(), "{path}");
        }
    }

    #[test]
    fn the_animation_reads_the_walk_speed() {
        let still = Vec3::ZERO;
        assert_eq!(animation(Species::RoeDeer, 0.0, true, Action::EAT, still), "misc.eat");
        assert_eq!(animation(Species::RoeDeer, 0.3, true, Action::EAT, still), "move.walk");
        assert_eq!(animation(Species::RoeDeer, 0.9, true, Action::NONE, still), "move.run");
        assert_eq!(animation(Species::WildBoar, 0.0, true, Action::ROOT, still), "misc.root");
        // The jay: off the ground it flies, level or up or slowly; down a slope of one in four at speed it glides.
        let jay = |on_ground: bool, walk: f32, action: Action, motion: Vec3| animation(Species::EurasianJay, walk, on_ground, action, motion);
        assert_eq!(jay(false, 0.0, Action::NONE, still), "move.fly");
        assert_eq!(jay(false, 0.0, Action::NONE, Vec3::new(0.3, 0.0, 0.0)), "move.fly");
        assert_eq!(jay(false, 0.0, Action::NONE, Vec3::new(0.25, 0.1, 0.0)), "move.fly");
        assert_eq!(jay(false, 0.0, Action::NONE, Vec3::new(0.25, -0.1, 0.1)), "move.glide");
        assert_eq!(jay(false, 0.0, Action::NONE, Vec3::new(0.25, -0.05, 0.0)), "move.fly");
        assert_eq!(jay(false, 0.0, Action::NONE, Vec3::new(0.1, -0.05, 0.0)), "move.fly");
        // On the ground it hops when it moves, else its action.
        assert_eq!(jay(true, 0.4, Action::NONE, Vec3::new(0.1, 0.0, 0.0)), "move.hop");
        assert_eq!(jay(true, 0.0, Action::EAT, still), "misc.eat");
        assert_eq!(jay(true, 0.0, Action::ALERT, Vec3::new(0.0, -0.3, 0.0)), "misc.alert");
    }
}
