package pl.polishforests.worldgen.vanilla;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNotNull;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertTrue;

import com.google.gson.JsonArray;
import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import java.io.IOException;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;
import java.util.HashMap;
import java.util.HashSet;
import java.util.LinkedHashSet;
import java.util.Map;
import java.util.Set;
import java.util.TreeMap;
import java.util.TreeSet;
import org.junit.jupiter.api.Test;
import pl.polishforests.worldgen.habitat.HabitatBiome;

/**
 * Step DR4R (docs/07 §2.1, V11-2 b): the inventory of the vanilla tree features of 26.3, read from the game jar on the class
 * path (the biomes, their placed features and the configured features they place, through every selector). Every placed
 * feature an overworld biome lists that can plant a vanilla tree or fallen tree is skipped in the world type "Default +
 * Polish Forests" ({@link VanillaForests#REPLACED_TREE_FEATURES}), and every vanilla biome that stays and lists one has a
 * decision: trees of the planner ({@link VanillaForests#openLand}) or none ({@link VanillaForests#TREELESS}).
 */
class VanillaTreeFeaturesTest {
	/** The configured feature types that place a tree of vanilla wood. */
	private static final Set<String> TREE_TYPES = Set.of("minecraft:tree", "minecraft:fallen_tree");

	private static JsonObject json(String path) {
		var stream = VanillaTreeFeaturesTest.class.getResourceAsStream("/data/minecraft/worldgen/" + path + ".json");
		assertNotNull(stream, path);
		try (var reader = new InputStreamReader(stream, StandardCharsets.UTF_8)) {
			return JsonParser.parseReader(reader).getAsJsonObject();
		} catch (IOException e) {
			throw new AssertionError(e);
		}
	}

	private static String path(String id) {
		return id.startsWith("minecraft:") ? id.substring("minecraft:".length()) : id;
	}

	private final Map<String, Boolean> configured = new HashMap<>();

	/** Whether a placed feature (an id or an inline {@code {feature, placement}}) can place a vanilla tree. */
	private boolean placedTree(JsonElement placed) {
		if (placed.isJsonPrimitive()) {
			return configuredTree(json("placed_feature/" + path(placed.getAsString())).get("feature"));
		}
		return configuredTree(placed.getAsJsonObject().get("feature"));
	}

	/** Whether a configured feature (an id or an inline object) can place a vanilla tree. */
	private boolean configuredTree(JsonElement feature) {
		if (feature.isJsonPrimitive()) {
			String id = path(feature.getAsString());
			Boolean known = configured.get(id);
			if (known == null) {
				configured.put(id, false);
				known = configuredTree(json("feature/" + id));
				configured.put(id, known);
			}
			return known;
		}
		JsonObject f = feature.getAsJsonObject();
		String type = f.get("type").getAsString();
		JsonObject c = f.has("config") ? f.getAsJsonObject("config") : f;
		if (TREE_TYPES.contains(type)) {
			return true;
		}
		boolean tree = false;
		switch (type) {
			case "minecraft:random_selector" -> {
				tree = placedTree(c.get("default"));
				for (JsonElement e : c.getAsJsonArray("features")) {
					tree |= placedTree(e.getAsJsonObject().get("feature"));
				}
			}
			case "minecraft:simple_random_selector" -> {
				JsonElement fs = c.get("features");
				for (JsonElement e : fs.isJsonArray() ? fs.getAsJsonArray() : single(fs)) {
					tree |= placedTree(e);
				}
			}
			case "minecraft:random_boolean_selector" -> tree = placedTree(c.get("feature_true")) | placedTree(c.get("feature_false"));
			case "minecraft:weighted_random_selector" -> {
				for (JsonElement e : c.getAsJsonArray("features")) {
					tree |= placedTree(e.getAsJsonObject().get("data"));
				}
			}
			case "minecraft:sequence", "minecraft:overlay" -> {
				for (JsonElement e : c.getAsJsonArray("features")) {
					tree |= placedTree(e);
				}
			}
			case "minecraft:root_system" -> tree = placedTree(c.get("feature"));
			case "minecraft:vegetation_patch", "minecraft:waterlogged_vegetation_patch" -> tree = placedTree(c.get("vegetation_feature"));
			default -> tree = inlineTree(c);
		}
		return tree;
	}

	private static JsonArray single(JsonElement e) {
		JsonArray a = new JsonArray();
		a.add(e);
		return a;
	}

	/** A configured feature of another type: whether it holds an inline tree anywhere (a guard for unknown selectors). */
	private static boolean inlineTree(JsonElement e) {
		if (e.isJsonObject()) {
			JsonObject o = e.getAsJsonObject();
			if (o.has("type") && o.get("type").isJsonPrimitive() && TREE_TYPES.contains(o.get("type").getAsString())) {
				return true;
			}
			for (var entry : o.entrySet()) {
				if (inlineTree(entry.getValue())) {
					return true;
				}
			}
		} else if (e.isJsonArray()) {
			for (JsonElement x : e.getAsJsonArray()) {
				if (inlineTree(x)) {
					return true;
				}
			}
		}
		return false;
	}

	/** The tree features of each overworld biome of the game jar (paths), sorted. */
	private Map<String, Set<String>> inventory() {
		Map<String, Set<String>> out = new TreeMap<>();
		for (String biome : VanillaForestsTest.tag("is_overworld")) {
			Set<String> trees = new TreeSet<>();
			for (JsonElement step : json("biome/" + biome).getAsJsonArray("features")) {
				for (JsonElement f : step.getAsJsonArray()) {
					if (placedTree(f)) {
						trees.add(path(f.getAsString()));
					}
				}
			}
			out.put(biome, trees);
		}
		return out;
	}

	@Test
	void everyVanillaTreeFeatureIsSkipped() {
		Map<String, Set<String>> inventory = inventory();
		Set<String> all = new HashSet<>();
		inventory.values().forEach(all::addAll);
		for (var e : inventory.entrySet()) {
			for (String f : e.getValue()) {
				assertTrue(VanillaForests.REPLACED_TREE_FEATURES.contains(f), e.getKey() + ": tree feature " + f + " is not skipped");
			}
		}
		assertEquals(all, VanillaForests.REPLACED_TREE_FEATURES, "the skipped features are exactly the vanilla tree features");
		// Spot checks of the inventory: the selectors of 26.3 and the trees hidden in them.
		assertEquals(Set.of("trees_dappled_forest"), inventory.get("dappled_forest"), "weighted_random_selector of poplars");
		assertEquals(Set.of("bamboo_vegetation"), inventory.get("bamboo_jungle"));
		assertEquals(Set.of("rooted_azalea_tree"), inventory.get("lush_caves"), "root_system with the azalea tree");
		assertEquals(Set.of("trees_water"), inventory.get("river"), "the oaks on the dry columns of a river");
		assertEquals(Set.of("trees_plains"), inventory.get("deep_dark"));
		// The giant mushrooms are no trees.
		assertTrue(inventory.get("mushroom_fields").isEmpty(), "mushroom fields: " + inventory.get("mushroom_fields"));
		for (String treeless : new String[] {"desert", "badlands", "eroded_badlands", "beach", "stony_peaks", "snowy_slopes"}) {
			assertTrue(inventory.get(treeless).isEmpty(), treeless + ": " + inventory.get(treeless));
		}
	}

	@Test
	void everyVanillaBiomeWithTreesThatStaysHasADecision() {
		Map<String, Set<String>> inventory = inventory();
		Set<String> treeBiomes = new LinkedHashSet<>();
		for (var e : inventory.entrySet()) {
			if (!e.getValue().isEmpty() && !VanillaForests.REPLACEMENTS.containsKey(e.getKey())) {
				treeBiomes.add(e.getKey());
			}
		}
		assertEquals(treeBiomes, VanillaForests.TREE_BIOMES, "the vanilla biomes that stay and list a tree feature");
		for (String b : VanillaForests.TREE_BIOMES) {
			assertTrue(VanillaForests.openLand(b) != null ^ VanillaForests.TREELESS.contains(b), b + ": planner trees or none");
		}
		assertTrue(VanillaForests.TREE_BIOMES.containsAll(VanillaForests.TREELESS));
		// The replaced forests are no open land: their columns are forests of the mod.
		for (String b : VanillaForests.REPLACEMENTS.keySet()) {
			assertNull(VanillaForests.openLand(b), b);
			assertFalse(VanillaForests.TREE_BIOMES.contains(b), b);
		}
		// Every vanilla biome kept on purpose (W1-a) has the planner's trees now (V11-2 b).
		for (String b : VanillaForests.KEPT) {
			assertNotNull(VanillaForests.openLand(b), b);
		}
	}

	@Test
	void theStandsAreForestsOfTheModOnTheWoodedBiomesWithoutACounterpart() {
		assertEquals(Set.of("jungle", "bamboo_jungle", "mangrove_swamp", "cherry_grove", "pale_garden", "dappled_forest",
				"wooded_badlands"), VanillaForests.STANDS.keySet());
		for (var e : VanillaForests.STANDS.entrySet()) {
			assertEquals(VanillaForests.OpenLand.STAND, VanillaForests.openLand(e.getKey()), e.getKey());
			assertTrue(e.getValue().isForest(), e.getKey());
			assertTrue(java.util.Arrays.asList(pl.polishforests.worldgen.feature.plan.ForestBlend.FORESTS).contains(e.getValue()),
					e.getKey() + ": a forest of the tree planner");
			assertNull(VanillaForests.replacement(e.getKey()), e.getKey() + " stays a vanilla biome (terrain and surface)");
		}
		assertEquals(HabitatBiome.ELM_ASH_FOREST, VanillaForests.standForest("jungle"));
		assertEquals(HabitatBiome.ALDER_CARR, VanillaForests.standForest("mangrove_swamp"));
		assertEquals(HabitatBiome.WILLOW_POPLAR_FOREST, VanillaForests.standForest("dappled_forest"));
		assertEquals(HabitatBiome.DRY_PINE_FOREST, VanillaForests.standForest("wooded_badlands"));
		assertNull(VanillaForests.standForest("plains"));
		assertEquals(VanillaForests.OpenLand.HEATH, VanillaForests.openLand("savanna"));
		assertEquals(VanillaForests.OpenLand.HEATH, VanillaForests.openLand("snowy_plains"));
		assertEquals(VanillaForests.OpenLand.MEADOW, VanillaForests.openLand("sparse_jungle"));
		assertEquals(VanillaForests.OpenLand.MEADOW, VanillaForests.openLand("windswept_hills"));
		assertNull(VanillaForests.openLand("ice_spikes"));
		assertNull(VanillaForests.openLand("river"));
	}
}
