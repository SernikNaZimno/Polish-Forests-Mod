package pl.polishforests.item;

import java.util.ArrayList;
import java.util.EnumMap;
import java.util.List;
import java.util.Map;
import net.minecraft.core.Registry;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.ResourceKey;
import net.minecraft.world.food.FoodProperties;
import net.minecraft.world.item.Item;
import pl.polishforests.PolishForests;

/**
 * Step FA-M of the 1.1 plan (docs/07-wersja-1-1.md §2.5, docs/00 I.22): the meat of the mod's game animals, raw and cooked.
 * Hunger and saturation follow vanilla's pattern: the wild boar's as the porkchop's, the roe deer's as the mutton's raw and
 * a little less than the porkchop cooked (vanilla's cooked mutton), the red squirrel's less than the rabbit's. Saturation is
 * {@code nutrition * modifier * 2} as in vanilla ({@link FoodProperties.Builder#saturationModifier}).
 *
 * <p>The ids go into saved worlds (registry snapshot, PW-11), so they are registered after every other item of the mod (the
 * end of {@code ModEntities#registerContent()}, after the boats) in the order of {@link Meat}; enum constants are only
 * appended. The animals drop the raw meat (loot tables from the data generator), cooked when they die burning; furnace,
 * smoker and campfire cook it; both kinds are in {@code #minecraft:meat}, so wolves eat them.
 */
public final class ModFoods {
	/** One kind of meat with its raw and cooked food values (nutrition, saturation modifier). */
	public enum Meat {
		/** The wild boar's: 3 / 1.8 raw, 8 / 12.8 cooked (vanilla's porkchop). */
		BOAR("raw_boar_meat", "cooked_boar_meat", 3, 0.3F, 8, 0.8F),
		/** The roe deer's: 3 / 1.8 raw, 6 / 9.6 cooked (vanilla's cooked mutton). */
		VENISON("raw_venison", "cooked_venison", 3, 0.3F, 6, 0.8F),
		/** The red squirrel's: 2 / 1.2 raw, 4 / 4.8 cooked (less than vanilla's rabbit, 3 / 1.8 and 5 / 6). */
		SQUIRREL("raw_squirrel", "cooked_squirrel", 2, 0.3F, 4, 0.6F);

		private final String rawId;
		private final String cookedId;
		private final FoodProperties raw;
		private final FoodProperties cooked;

		Meat(String rawId, String cookedId, int rawNutrition, float rawModifier, int cookedNutrition, float cookedModifier) {
			this.rawId = rawId;
			this.cookedId = cookedId;
			this.raw = new FoodProperties.Builder().nutrition(rawNutrition).saturationModifier(rawModifier).build();
			this.cooked = new FoodProperties.Builder().nutrition(cookedNutrition).saturationModifier(cookedModifier).build();
		}

		public String rawId() {
			return rawId;
		}

		public String cookedId() {
			return cookedId;
		}

		/** The food values of the raw meat. */
		public FoodProperties rawFood() {
			return raw;
		}

		/** The food values of the cooked meat. */
		public FoodProperties cookedFood() {
			return cooked;
		}
	}

	/** The raw and the cooked item of one kind of meat. */
	public record Pair(Item raw, Item cooked) {
	}

	private static final Map<Meat, Pair> ITEMS = new EnumMap<>(Meat.class);

	private ModFoods() {
	}

	/** Registers the items (raw before cooked, in the order of {@link Meat}); once. */
	public static void registerContent() {
		if (!ITEMS.isEmpty()) {
			throw new IllegalStateException("The foods of " + PolishForests.MOD_ID + " are already registered");
		}
		for (Meat m : Meat.values()) {
			ITEMS.put(m, new Pair(item(m.rawId(), m.rawFood()), item(m.cookedId(), m.cookedFood())));
		}
	}

	/** The raw and cooked item of {@code meat}. */
	public static Pair of(Meat meat) {
		Pair p = ITEMS.get(meat);
		if (p == null) {
			throw new IllegalStateException("The foods are not registered yet");
		}
		return p;
	}

	public static Item raw(Meat meat) {
		return of(meat).raw();
	}

	public static Item cooked(Meat meat) {
		return of(meat).cooked();
	}

	/** Every food item of the mod: per kind of meat the raw, then the cooked one. */
	public static List<Item> all() {
		List<Item> out = new ArrayList<>();
		for (Meat m : Meat.values()) {
			out.add(raw(m));
			out.add(cooked(m));
		}
		return out;
	}

	private static Item item(String path, FoodProperties food) {
		ResourceKey<Item> key = ResourceKey.create(Registries.ITEM, PolishForests.id(path));
		return Registry.register(BuiltInRegistries.ITEM, key, new Item(new Item.Properties().food(food).setId(key)));
	}
}
