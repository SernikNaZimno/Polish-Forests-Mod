//! What the game side works out for a body where the game's mod API tells less than the mind reads (stage R9): the
//! damage types that make an animal panic, the fall of a body between two ticks, the items its vanilla body would
//! take from a player's hand, and the vanilla goals a body keeps.
//!
//! The lists are vanilla's data as the mod's Java reads it through tags (`#minecraft:panic_causes`, the food tags of
//! the body's type); a data pack that changes those tags is not followed here.

use super::body;
use super::profile::Species;

/// `#minecraft:panic_environmental_causes`.
const PANIC_ENVIRONMENTAL_CAUSES: [&str; 8] =
    ["cactus", "freeze", "hot_floor", "sulfur_cube_hot", "in_fire", "lava", "lightning_bolt", "on_fire"];

/// `#minecraft:panic_causes` without the environmental ones: the attacks of players and mobs (not
/// `mob_attack_no_aggro`), the projectiles, the blasts and the spells.
const PANIC_CAUSES: [&str; 21] = [
    "arrow",
    "dragon_breath",
    "explosion",
    "fireball",
    "fireworks",
    "indirect_magic",
    "mace_smash",
    "magic",
    "mob_attack",
    "mob_projectile",
    "player_attack",
    "player_explosion",
    "sonic_boom",
    "spear",
    "sting",
    "thrown",
    "trident",
    "unattributed_fireball",
    "wind_charge",
    "wither",
    "wither_skull",
];

/// Whether a damage type is one of `#minecraft:panic_causes` (`DamageSource.is(DamageTypeTags.PANIC_CAUSES)`): a blow
/// of it starts the panic of a ground animal ([`super::live::Hurt::panics`]). A type of another namespace is none.
pub fn panic_cause(damage_type: &str) -> bool {
    let path = match damage_type.split_once(':') {
        Some(("minecraft", path)) => path,
        Some(_) => return false,
        None => damage_type,
    };
    PANIC_ENVIRONMENTAL_CAUSES.contains(&path) || PANIC_CAUSES.contains(&path)
}

/// `Entity.fallDistance` after a tick that moved the body from the height `last_y` to `y`, from the distance
/// `fallen` it had before (`Entity.checkFallDamage`: a body on the ground or in water has fallen nothing, one in the
/// air adds the way down; the way up does not take anything back).
pub fn fall_distance(fallen: f64, last_y: f64, y: f64, on_ground: bool, in_water: bool) -> f64 {
    if on_ground || in_water {
        return 0.0;
    }
    let down = last_y - y;
    if down.is_finite() && down > 0.0 { fallen + down } else { fallen }
}

/// The items every body of the mod keeps from itself: the cow's bucket, the pig's saddle, the parrot's taming seeds
/// and its poison, and the name tag (the name of a body is the animal's tag, [`body::Tag`]).
const TAKEN: [&str; 10] = [
    "minecraft:bucket",
    "minecraft:saddle",
    "minecraft:name_tag",
    "minecraft:cookie",
    "minecraft:wheat_seeds",
    "minecraft:melon_seeds",
    "minecraft:pumpkin_seeds",
    "minecraft:beetroot_seeds",
    "minecraft:torchflower_seeds",
    "minecraft:pitcher_pod",
];

/// The food tag of the vanilla mob that carries a species (`Animal.isFood`), with its vanilla items.
pub fn body_food(species: Species) -> (&'static str, &'static [&'static str]) {
    match species {
        Species::RoeDeer => ("minecraft:cow_food", &["minecraft:wheat"]),
        Species::WildBoar => ("minecraft:pig_food", &["minecraft:carrot", "minecraft:potato", "minecraft:beetroot"]),
        Species::RedSquirrel => ("minecraft:rabbit_food", &["minecraft:carrot", "minecraft:golden_carrot", "minecraft:dandelion"]),
        Species::EurasianJay => (
            "minecraft:parrot_food",
            &[
                "minecraft:wheat_seeds",
                "minecraft:melon_seeds",
                "minecraft:pumpkin_seeds",
                "minecraft:beetroot_seeds",
                "minecraft:torchflower_seeds",
                "minecraft:pitcher_pod",
            ],
        ),
    }
}

/// Whether the vanilla body of an animal would take the item from a player's hand in a way the animal does not
/// (Java `PolishAnimal`: no food, no offspring, plain `Animal.mobInteract`): milking, a saddle, breeding, taming or
/// poisoning, a young one out of the body's own spawn egg, a name over the animal's tag. Everything else is left to
/// the game: an empty hand, the lead, the golden dandelion that keeps a young one young.
pub fn taken_item(species: Species, item: &str) -> bool {
    TAKEN.contains(&item) || body_food(species).1.contains(&item) || item.strip_suffix("_spawn_egg") == Some(body::base_kind(species))
}

/// The vanilla goal a body keeps when the others are taken away (the kind id of the game's goal list): the floating
/// in water (Java: `FloatToSurfaceOfFluid` of the animals' brain). Everything else the vanilla mob does by itself
/// (panic, breeding, following food or a parent, strolling, looking around, a rabbit's raids, a parrot's flights) is
/// the mind's or not the animal's at all.
pub fn kept_goal(id: &str) -> bool {
    id == "float"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panic_causes_are_vanillas_tag() {
        for cause in ["minecraft:player_attack", "minecraft:arrow", "minecraft:lava", "minecraft:on_fire", "mob_attack", "minecraft:lightning_bolt", "minecraft:sulfur_cube_hot"] {
            assert!(panic_cause(cause), "{cause}");
        }
        for other in ["minecraft:fall", "minecraft:drown", "minecraft:in_wall", "minecraft:starve", "minecraft:generic", "minecraft:mob_attack_no_aggro", "othermod:arrow", ""] {
            assert!(!panic_cause(other), "{other}");
        }
    }

    #[test]
    fn a_body_in_the_air_adds_its_way_down() {
        assert_eq!(fall_distance(0.0, 70.0, 69.5, false, false), 0.5);
        assert_eq!(fall_distance(0.5, 69.5, 68.0, false, false), 2.0);
        // The way up of a jump takes nothing back, the ground and water forget the fall.
        assert_eq!(fall_distance(2.0, 68.0, 68.4, false, false), 2.0);
        assert_eq!(fall_distance(2.0, 68.0, 66.0, true, false), 0.0);
        assert_eq!(fall_distance(2.0, 68.0, 66.0, false, true), 0.0);
        assert_eq!(fall_distance(1.0, f64::NAN, 66.0, false, false), 1.0);
    }

    #[test]
    fn the_body_takes_none_of_its_vanilla_items() {
        assert!(taken_item(Species::RoeDeer, "minecraft:wheat"));
        assert!(taken_item(Species::RoeDeer, "minecraft:bucket"));
        assert!(taken_item(Species::RoeDeer, "minecraft:cow_spawn_egg"));
        assert!(taken_item(Species::WildBoar, "minecraft:carrot"));
        assert!(taken_item(Species::WildBoar, "minecraft:saddle"));
        assert!(taken_item(Species::RedSquirrel, "minecraft:dandelion"));
        assert!(taken_item(Species::EurasianJay, "minecraft:cookie"));
        assert!(taken_item(Species::EurasianJay, "minecraft:parrot_spawn_egg"));
        for species in Species::ALL {
            assert!(taken_item(species, "minecraft:name_tag"));
            for left in ["minecraft:lead", "minecraft:golden_dandelion", "minecraft:stick", "polishforests:roe_deer_spawn_egg"] {
                assert!(!taken_item(species, left), "{species:?} {left}");
            }
            // The foods are those of the tag named with them.
            let (tag, foods) = body_food(species);
            assert_eq!(tag, format!("{}_food", body::base_kind(species)));
            assert!(foods.iter().all(|food| taken_item(species, food)));
        }
        assert!(!taken_item(Species::RoeDeer, "minecraft:pig_spawn_egg"));
    }

    #[test]
    fn only_the_floating_stays() {
        assert!(kept_goal("float"));
        for id in ["panic", "breed", "tempt", "follow_parent", "stroll", "look_at_player", "random_look_around", "avoid_entity", ""] {
            assert!(!kept_goal(id), "{id}");
        }
    }
}
