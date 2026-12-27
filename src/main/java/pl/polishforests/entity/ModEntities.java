package pl.polishforests.entity;

import java.util.List;
import net.fabricmc.fabric.api.creativetab.v1.CreativeModeTabEvents;
import net.fabricmc.fabric.api.object.builder.v1.entity.FabricDefaultAttributeRegistry;
import net.minecraft.core.Registry;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.ResourceKey;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.MobCategory;
import net.minecraft.world.item.CreativeModeTabs;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.Items;
import net.minecraft.world.item.SpawnEggItem;
import org.jspecify.annotations.Nullable;
import pl.polishforests.PolishForests;
import pl.polishforests.entity.roedeer.RoeDeer;
import pl.polishforests.entity.jay.EurasianJay;
import pl.polishforests.entity.spawn.FaunaSpawner;
import pl.polishforests.entity.squirrel.RedSquirrel;
import pl.polishforests.entity.wildboar.WildBoar;

/**
 * Entity types of the mod and their spawn eggs (vertical slice: from step V8 the roe deer, for rendering only). The ids
 * go into saved worlds, so {@code RegistrySnapshotTest} compares them with {@code src/test/resources/registry_snapshot.txt}
 * like the blocks and items (frozen after checkpoint CP-B, PW-11). From step FA1 the animals spawn in the world types of the
 * mod ({@link #fauna()}, {@code spawn/FaunaSpawner}). Step FA3: the wild boar (new ids appended, PW-11); step FA5 the red
 * squirrel (appended); step FA6 the Eurasian jay (appended); step FA8 the boats and chest boats of the wood sets
 * ({@link WoodBoats}, appended; vanilla's boat classes, no saved field of the mod). Step FA-M of 1.1: the roe deer, the wild
 * boar and the red squirrel get loot tables (their meat, {@code pl.polishforests.item.ModFoods}, registered last); the young
 * drop nothing (vanilla's {@code LivingEntity#shouldDropLoot} skips babies), the jay and the boats keep no loot table.
 */
public final class ModEntities {
	private static @Nullable EntityType<RoeDeer> roeDeer;
	private static @Nullable Item roeDeerSpawnEgg;
	private static @Nullable EntityType<WildBoar> wildBoar;
	private static @Nullable Item wildBoarSpawnEgg;
	private static @Nullable EntityType<RedSquirrel> redSquirrel;
	private static @Nullable Item redSquirrelSpawnEgg;
	private static @Nullable EntityType<EurasianJay> eurasianJay;
	private static @Nullable Item eurasianJaySpawnEgg;

	private ModEntities() {
	}

	/** Registers the entity types, spawn eggs and attributes, and puts the spawn eggs in the creative tab. */
	public static void register() {
		registerContent();
		FaunaSpawner.register();
		FabricDefaultAttributeRegistry.register(roeDeer(), RoeDeer.createAttributes());
		FabricDefaultAttributeRegistry.register(wildBoar(), WildBoar.createAttributes());
		FabricDefaultAttributeRegistry.register(redSquirrel(), RedSquirrel.createAttributes());
		FabricDefaultAttributeRegistry.register(eurasianJay(), EurasianJay.createAttributes());
		CreativeModeTabEvents.modifyOutputEvent(CreativeModeTabs.SPAWN_EGGS).register(out -> {
			out.insertAfter(Items.RAVAGER_SPAWN_EGG, roeDeerSpawnEgg());
			out.insertAfter(roeDeerSpawnEgg(), wildBoarSpawnEgg());
			out.insertAfter(wildBoarSpawnEgg(), redSquirrelSpawnEgg());
			out.insertAfter(redSquirrelSpawnEgg(), eurasianJaySpawnEgg());
		});
		// Step FA-M of 1.1: the meat in the food tab after vanilla's rabbit (raw, cooked), in the order of the kinds.
		CreativeModeTabEvents.modifyOutputEvent(CreativeModeTabs.FOOD_AND_DRINKS).register(out -> {
			Item previous = Items.COOKED_RABBIT;
			for (Item food : pl.polishforests.item.ModFoods.all()) {
				out.insertAfter(previous, food);
				previous = food;
			}
		});
		// Step FA8: the boats and chest boats of the wood sets in the tools tab after vanilla's poplar chest boat (the last
		// boat of wood before the bamboo rafts), in the order of the sets; the dispensers place them as vanilla's boats.
		WoodBoats.registerBehavior();
		CreativeModeTabEvents.modifyOutputEvent(CreativeModeTabs.TOOLS_AND_UTILITIES).register(out -> {
			Item previous = Items.POPLAR_CHEST_BOAT;
			for (WoodBoats.Set s : WoodBoats.all().values()) {
				out.insertAfter(previous, s.boatItem());
				out.insertAfter(s.boatItem(), s.chestBoatItem());
				previous = s.chestBoatItem();
			}
		});
	}

	/**
	 * Only the registry entries (entity types and spawn eggs): {@link #register()} in the game, alone in the unit tests that
	 * compare the registry with the snapshot.
	 */
	public static void registerContent() {
		if (roeDeer != null) {
			throw new IllegalStateException("The entity types of " + PolishForests.MOD_ID + " are already registered");
		}
		// Roe deer: 0.7 x 1.1 blocks (docs/04 §0.3, C2), creature category; step FA-M of 1.1: the loot table
		// polishforests:entities/roe_deer (venison and leather, data generator; before it no loot, C8).
		roeDeer = type("roe_deer", EntityType.Builder.of(RoeDeer::new, MobCategory.CREATURE).sized(0.7F, 1.1F).eyeHeight(1.0F)
				.clientTrackingRange(10));
		roeDeerSpawnEgg = spawnEgg("roe_deer_spawn_egg", roeDeer);
		// Step FA3: the wild boar, 0.9 x 0.9375 blocks (the young at vanilla's baby scale), creature category; step FA-M: the
		// loot table polishforests:entities/wild_boar (boar meat). DP-294: 15 px, so that it goes under leaves one block above
		// the ground also over a moss carpet of 1 px (0.95 before).
		wildBoar = type("wild_boar", EntityType.Builder.of(WildBoar::new, MobCategory.CREATURE).sized(0.9F, 0.9375F).eyeHeight(0.7F)
				.clientTrackingRange(10));
		wildBoarSpawnEgg = spawnEgg("wild_boar_spawn_egg", wildBoar);
		// Step FA5: the red squirrel, 0.4 x 0.45 blocks, ambient category (outside vanilla's counts like the others, its own
		// limit of the fauna spawner); position updates every 2 ticks for the climbing; step FA-M: the loot table
		// polishforests:entities/red_squirrel (squirrel meat).
		redSquirrel = type("red_squirrel", EntityType.Builder.of(RedSquirrel::new, MobCategory.AMBIENT).sized(0.4F, 0.45F).eyeHeight(0.35F)
				.clientTrackingRange(8).updateInterval(2));
		redSquirrelSpawnEgg = spawnEgg("red_squirrel_spawn_egg", redSquirrel);
		// Step FA6: the Eurasian jay, 0.4 x 0.3 blocks, ambient category (G.62-j: outside vanilla's counts, its own limit of
		// the fauna spawner); position updates every 2 ticks for the flight; no loot (C8).
		eurasianJay = type("eurasian_jay", EntityType.Builder.of(EurasianJay::new, MobCategory.AMBIENT).sized(0.4F, 0.3F).eyeHeight(0.25F)
				.clientTrackingRange(8).updateInterval(2).noLootTable());
		eurasianJaySpawnEgg = spawnEgg("eurasian_jay_spawn_egg", eurasianJay);
		// Step FA8, registered last: the boats and chest boats of every wood set (entity types and items, WoodBoats).
		WoodBoats.registerContent();
		// Step FA-M of 1.1, appended after the boats: the meat of the game animals (raw and cooked items).
		pl.polishforests.item.ModFoods.registerContent();
	}

	public static EntityType<EurasianJay> eurasianJay() {
		if (eurasianJay == null) {
			throw new IllegalStateException("The entity types are not registered yet");
		}
		return eurasianJay;
	}

	public static Item eurasianJaySpawnEgg() {
		if (eurasianJaySpawnEgg == null) {
			throw new IllegalStateException("The spawn eggs are not registered yet");
		}
		return eurasianJaySpawnEgg;
	}

	public static EntityType<RedSquirrel> redSquirrel() {
		if (redSquirrel == null) {
			throw new IllegalStateException("The entity types are not registered yet");
		}
		return redSquirrel;
	}

	public static Item redSquirrelSpawnEgg() {
		if (redSquirrelSpawnEgg == null) {
			throw new IllegalStateException("The spawn eggs are not registered yet");
		}
		return redSquirrelSpawnEgg;
	}

	public static EntityType<WildBoar> wildBoar() {
		if (wildBoar == null) {
			throw new IllegalStateException("The entity types are not registered yet");
		}
		return wildBoar;
	}

	public static Item wildBoarSpawnEgg() {
		if (wildBoarSpawnEgg == null) {
			throw new IllegalStateException("The spawn eggs are not registered yet");
		}
		return wildBoarSpawnEgg;
	}

	public static EntityType<RoeDeer> roeDeer() {
		if (roeDeer == null) {
			throw new IllegalStateException("The entity types are not registered yet");
		}
		return roeDeer;
	}

	/**
	 * The names of the fields an entity type of the mod adds to the saved entity data (in the order it writes them); the
	 * registry snapshot lists them, so renaming a field, which breaks saved worlds after CP-B, fails its test.
	 */
	public static List<String> savedFields(EntityType<?> type) {
		if (type == roeDeer) {
			return RoeDeer.SAVED_FIELDS;
		}
		if (type == redSquirrel) {
			return RedSquirrel.SAVED_FIELDS;
		}
		if (type == eurasianJay) {
			return EurasianJay.SAVED_FIELDS;
		}
		return type == wildBoar ? WildBoar.SAVED_FIELDS : List.of();
	}

	/**
	 * The species the fauna spawners place, with their profiles (step FA1; step FA3 the wild boar after the roe deer, so the
	 * draws of the roe deer at generation stay those of FA2; step FA5 the red squirrel last, so those of the roe deer and the
	 * wild boar stay those of FA3; step FA6 the Eurasian jay last again).
	 */
	public static List<FaunaSpawner.Species> fauna() {
		return List.of(new FaunaSpawner.Species(roeDeer(), RoeDeer.PROFILE), new FaunaSpawner.Species(wildBoar(), WildBoar.PROFILE),
				new FaunaSpawner.Species(redSquirrel(), RedSquirrel.PROFILE), new FaunaSpawner.Species(eurasianJay(), EurasianJay.PROFILE));
	}

	public static Item roeDeerSpawnEgg() {
		if (roeDeerSpawnEgg == null) {
			throw new IllegalStateException("The spawn eggs are not registered yet");
		}
		return roeDeerSpawnEgg;
	}

	private static <T extends Entity> EntityType<T> type(String path, EntityType.Builder<T> builder) {
		ResourceKey<EntityType<?>> key = ResourceKey.create(Registries.ENTITY_TYPE, PolishForests.id(path));
		return Registry.register(BuiltInRegistries.ENTITY_TYPE, key, builder.build(key));
	}

	private static Item spawnEgg(String path, EntityType<?> type) {
		ResourceKey<Item> key = ResourceKey.create(Registries.ITEM, PolishForests.id(path));
		return Registry.register(BuiltInRegistries.ITEM, key, new SpawnEggItem(new Item.Properties().spawnEgg(type).setId(key)));
	}
}
