package pl.polishforests.item;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertTrue;

import com.google.gson.JsonArray;
import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import java.io.IOException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.TreeSet;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.food.FoodProperties;
import net.minecraft.world.item.Item;
import org.junit.jupiter.api.BeforeAll;
import org.junit.jupiter.api.Test;
import pl.polishforests.block.GameRegistries;
import pl.polishforests.entity.ModEntities;
import pl.polishforests.item.ModFoods.Meat;

/**
 * Step FA-M of the 1.1 plan (docs/07-wersja-1-1.md §2.5): the meat of the game animals. The food values of the six items,
 * the loot tables of the animals (counts, Looting, cooked by fire; the young drop nothing; the jay and the boats have no
 * table), the furnace, smoker and campfire recipes, the tags ({@code #minecraft:meat} for the wolves, the convention tags)
 * and the names in both languages. The loot tables, recipes, tags and language files are read from the output of the data
 * generator ({@code src/main/generated}).
 */
class MeatTest {
	private static final Path GENERATED = Path.of("src/main/generated");
	private static final Path DATA = GENERATED.resolve("data/polishforests");

	/** Item id, nutrition, saturation (docs/07 §2.5). */
	private record Food(String id, int nutrition, float saturation) {
	}

	private static final List<Food> FOODS = List.of(new Food("raw_boar_meat", 3, 1.8F), new Food("cooked_boar_meat", 8, 12.8F),
			new Food("raw_venison", 3, 1.8F), new Food("cooked_venison", 6, 9.6F), new Food("raw_squirrel", 2, 1.2F),
			new Food("cooked_squirrel", 4, 4.8F));

	/** Entity id, meat item, min, max of the meat; leather min and max (-1: none). */
	private record Loot(String entity, String meat, int min, int max, int leatherMin, int leatherMax) {
	}

	private static final List<Loot> LOOT = List.of(new Loot("wild_boar", "raw_boar_meat", 1, 3, -1, -1),
			new Loot("roe_deer", "raw_venison", 1, 2, 0, 1), new Loot("red_squirrel", "raw_squirrel", 0, 1, -1, -1));

	@BeforeAll
	static void registries() {
		GameRegistries.bootstrap();
	}

	@Test
	void foodValuesAreThoseOfThePlan() {
		List<Item> all = ModFoods.all();
		assertEquals(FOODS.size(), all.size());
		for (int i = 0; i < FOODS.size(); i++) {
			Food f = FOODS.get(i);
			Item item = all.get(i);
			assertEquals("polishforests:" + f.id(), BuiltInRegistries.ITEM.getKey(item).toString());
			// The item components are bound only when the game loads its registries, so the values come from the kind of meat
			// the item is registered with (ModFoods.item: Item.Properties.food).
			Meat m = Meat.values()[i / 2];
			FoodProperties food = i % 2 == 0 ? m.rawFood() : m.cookedFood();
			assertEquals(f.id(), i % 2 == 0 ? m.rawId() : m.cookedId());
			assertEquals(f.nutrition(), food.nutrition(), f.id());
			assertEquals(f.saturation(), food.saturation(), 1e-4, f.id());
			assertFalse(food.canAlwaysEat(), f.id());
		}
		// Cooking always feeds more than the raw meat, and the squirrel less than the others.
		for (Meat m : Meat.values()) {
			assertTrue(m.cookedFood().nutrition() > m.rawFood().nutrition() && m.cookedFood().saturation() > m.rawFood().saturation(), m.name());
		}
	}

	@Test
	void animalsHaveLootTablesTheJayAndTheBoatsNone() {
		for (EntityType<?> t : List.of(ModEntities.wildBoar(), ModEntities.roeDeer(), ModEntities.redSquirrel())) {
			assertEquals("polishforests:entities/" + BuiltInRegistries.ENTITY_TYPE.getKey(t).getPath(),
					t.getDefaultLootTable().orElseThrow().identifier().toString());
		}
		assertTrue(ModEntities.eurasianJay().getDefaultLootTable().isEmpty(), "the jay drops nothing");
		for (pl.polishforests.entity.WoodBoats.Set s : pl.polishforests.entity.WoodBoats.all().values()) {
			assertTrue(s.boat().getDefaultLootTable().isEmpty() && s.chestBoat().getDefaultLootTable().isEmpty());
		}
		Set<String> tables = new TreeSet<>();
		try (var files = Files.list(DATA.resolve("loot_table/entities"))) {
			files.forEach(p -> tables.add(p.getFileName().toString()));
		} catch (IOException e) {
			throw new AssertionError(e);
		}
		assertEquals(Set.of("red_squirrel.json", "roe_deer.json", "wild_boar.json"), tables);
	}

	/** The young drop nothing: no animal of the mod overrides vanilla's {@code shouldDropLoot}, which skips babies. */
	@Test
	void theYoungDropNothing() throws ReflectiveOperationException {
		for (Class<?> c : List.of(pl.polishforests.entity.wildboar.WildBoar.class, pl.polishforests.entity.roedeer.RoeDeer.class,
				pl.polishforests.entity.squirrel.RedSquirrel.class)) {
			assertEquals(LivingEntity.class, declaring(c, "shouldDropLoot", ServerLevel.class), c.getSimpleName());
		}
	}

	@Test
	void lootCountsLootingAndCookingByFire() throws IOException {
		List<String> problems = new ArrayList<>();
		for (Loot l : LOOT) {
			JsonObject table = json(DATA.resolve("loot_table/entities/" + l.entity() + ".json"));
			assertEquals("minecraft:entity", table.get("type").getAsString(), l.entity());
			JsonArray pools = table.getAsJsonArray("pools");
			assertEquals(l.leatherMin() < 0 ? 1 : 2, pools.size(), l.entity() + " pools");
			check(problems, l.entity(), pools.get(0).getAsJsonObject(), "polishforests:" + l.meat(), l.min(), l.max(), true);
			if (l.leatherMin() >= 0) {
				check(problems, l.entity(), pools.get(1).getAsJsonObject(), "minecraft:leather", l.leatherMin(), l.leatherMax(), false);
			}
		}
		assertTrue(problems.isEmpty(), String.join("; ", problems));
	}

	@Test
	void furnaceSmokerAndCampfireCookTheMeat() throws IOException {
		Map<String, Integer> kinds = Map.of("smelting", 200, "smoking", 200, "campfire_cooking", 600);
		for (Meat m : Meat.values()) {
			for (Map.Entry<String, Integer> k : kinds.entrySet()) {
				JsonObject r = json(DATA.resolve("recipe/" + m.cookedId() + "_from_" + k.getKey() + ".json"));
				String what = m.cookedId() + " " + k.getKey();
				assertEquals("minecraft:" + k.getKey(), r.get("type").getAsString(), what);
				assertEquals("polishforests:" + m.rawId(), r.get("ingredient").getAsString(), what);
				assertEquals("polishforests:" + m.cookedId(), r.getAsJsonObject("result").get("id").getAsString(), what);
				assertEquals(k.getValue(), r.get("cookingtime").getAsInt(), what);
				assertEquals(0.35, r.get("experience").getAsDouble(), 1e-6, what);
				assertEquals("food", r.get("category").getAsString(), what);
			}
		}
	}

	@Test
	void meatIsInTheTagsOfMeat() throws IOException {
		Set<String> meat = values(GENERATED.resolve("data/minecraft/tags/item/meat.json"));
		Set<String> raw = values(GENERATED.resolve("data/c/tags/item/foods/raw_meat.json"));
		Set<String> cooked = values(GENERATED.resolve("data/c/tags/item/foods/cooked_meat.json"));
		for (Meat m : Meat.values()) {
			assertTrue(meat.contains("polishforests:" + m.rawId()) && meat.contains("polishforests:" + m.cookedId()), m.name());
			assertTrue(raw.contains("polishforests:" + m.rawId()) && !raw.contains("polishforests:" + m.cookedId()), m.name());
			assertTrue(cooked.contains("polishforests:" + m.cookedId()) && !cooked.contains("polishforests:" + m.rawId()), m.name());
		}
	}

	@Test
	void namedInBothLanguagesWithModels() throws IOException {
		JsonObject en = json(GENERATED.resolve("assets/polishforests/lang/en_us.json"));
		JsonObject pl = json(GENERATED.resolve("assets/polishforests/lang/pl_pl.json"));
		for (Food f : FOODS) {
			String key = "item.polishforests." + f.id();
			assertTrue(en.has(key) && pl.has(key), key);
			assertFalse(en.get(key).getAsString().equals(pl.get(key).getAsString()), key + " is not translated");
			assertTrue(Files.exists(GENERATED.resolve("assets/polishforests/items/" + f.id() + ".json")), f.id() + " item model");
			assertTrue(Files.exists(Path.of("src/main/resources/assets/polishforests/textures/item/" + f.id() + ".png")), f.id() + " texture");
		}
	}

	private static void check(List<String> problems, String entity, JsonObject pool, String item, int min, int max, boolean smelts) {
		JsonObject entry = pool.getAsJsonArray("entries").get(0).getAsJsonObject();
		if (!item.equals(entry.get("name").getAsString())) {
			problems.add(entity + ": drops " + entry.get("name") + " instead of " + item);
		}
		boolean count = false;
		boolean looting = false;
		boolean smelt = false;
		for (JsonElement e : entry.getAsJsonArray("functions") != null ? entry.getAsJsonArray("functions") : entry.getAsJsonArray("modifier")) {
			JsonObject f = e.getAsJsonObject();
			switch (f.get("type").getAsString()) {
				case "minecraft:set_count" -> {
					JsonObject c = f.getAsJsonObject("count");
					count = c.get("min").getAsInt() == min && c.get("max").getAsInt() == max;
				}
				case "minecraft:enchanted_count_increase" -> {
					JsonObject c = f.getAsJsonObject("count");
					looting = "minecraft:looting".equals(f.get("enchantment").getAsString()) && c.get("min").getAsDouble() == 0.0
							&& c.get("max").getAsDouble() == 1.0;
				}
				case "minecraft:furnace_smelt" -> smelt = f.toString().contains("is_on_fire");
				default -> problems.add(entity + ": unexpected function " + f.get("type"));
			}
		}
		if (!count) {
			problems.add(entity + ": " + item + " count is not " + min + "-" + max);
		}
		if (!looting) {
			problems.add(entity + ": " + item + " without 0-1 per level of Looting");
		}
		if (smelt != smelts) {
			problems.add(entity + ": " + item + (smelts ? " is not cooked by fire" : " is cooked by fire"));
		}
	}

	private static Class<?> declaring(Class<?> c, String name, Class<?>... args) throws NoSuchMethodException {
		for (Class<?> k = c; k != null; k = k.getSuperclass()) {
			try {
				Method m = k.getDeclaredMethod(name, args);
				return m.getDeclaringClass();
			} catch (NoSuchMethodException e) {
				// up the hierarchy
			}
		}
		throw new NoSuchMethodException(name);
	}

	private static Set<String> values(Path p) throws IOException {
		Set<String> out = new TreeSet<>();
		json(p).getAsJsonArray("values").forEach(v -> out.add(v.isJsonObject() ? v.getAsJsonObject().get("id").getAsString() : v.getAsString()));
		return out;
	}

	private static JsonObject json(Path p) throws IOException {
		return JsonParser.parseString(Files.readString(p)).getAsJsonObject();
	}
}
