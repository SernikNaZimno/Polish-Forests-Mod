package pl.polishforests.block;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertTrue;

import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.stream.Stream;
import org.junit.jupiter.api.Test;
import pl.polishforests.season.FoliageCurve;
import pl.polishforests.worldgen.habitat.Species;
import pl.polishforests.worldgen.tree.SpeciesShape;

/**
 * Step DR0 of docs/05-m3-drzewa.md (item 5, DP-199): every species the tree planner draws ({@link SpeciesShape#species()})
 * is complete: a thin trunk ({@link TreeTrunk}), a stripped trunk ({@link StrippedTrunk}), a root flare ({@link RootFlare}),
 * a leaf block and a sapling ({@link TreeFoliage}), a phenology curve ({@link FoliageCurve}), and for each of its blocks a
 * blockstate whose models name existing textures (the textures of {@code tools/art}), an English and a Polish name, a loot
 * table and a block tag. A species without a part is listed in {@link #WITHOUT} with the reason (none at DR0: the shrubs
 * without a stripped trunk or a flare, the osier, the bird cherry and the dwarf mountain pine, are not species of the
 * planner); a new species of steps DR1-DR8 (the larch, the sessile oak, the yew) fails here until all of it is there.
 */
class SpeciesCompletenessTest {
	private static final Path GENERATED = Path.of("src/main/generated");
	private static final Path RESOURCES = Path.of("src/main/resources");
	private static final String NS = "polishforests";

	/** Parts a species of the planner may lack, by "species part", with the reason. */
	static final Map<String, String> WITHOUT = Map.of();

	@Test
	void everySpeciesOfThePlannerIsComplete() throws IOException {
		Map<String, String> en = lang("en_us");
		Map<String, String> pl = lang("pl_pl");
		Set<String> tagged = tagged();
		List<String> problems = new ArrayList<>();
		Set<String> excused = new HashSet<>();
		for (Species s : SpeciesShape.species()) {
			String name = s.name().toLowerCase(java.util.Locale.ROOT);
			List<String> blocks = new ArrayList<>();
			TreeTrunk trunk = Stream.of(TreeTrunk.values()).filter(t -> t.species() == s).findFirst().orElse(null);
			StrippedTrunk stripped = Stream.of(StrippedTrunk.values()).filter(t -> t.species() == s).findFirst().orElse(null);
			RootFlare flare = RootFlare.of(s);
			TreeFoliage foliage = TreeFoliage.of(s);
			check(problems, excused, name, "trunk", trunk != null);
			check(problems, excused, name, "stripped", stripped != null);
			check(problems, excused, name, "flare", flare != null);
			check(problems, excused, name, "leaves", foliage != null);
			check(problems, excused, name, "curve", FoliageCurve.species().contains(s));
			if (trunk != null) {
				blocks.add(trunk.id());
			}
			if (stripped != null) {
				blocks.add(stripped.id());
			}
			if (flare != null) {
				blocks.add(flare.id());
			}
			if (foliage != null) {
				blocks.add(foliage.leavesId());
				blocks.add(foliage.saplingId());
			}
			for (String id : blocks) {
				String key = "block." + NS + "." + id;
				if (!en.containsKey(key)) {
					problems.add(name + ": no English name of " + id);
				}
				if (!pl.containsKey(key)) {
					problems.add(name + ": no Polish name of " + id);
				}
				if (!Files.exists(GENERATED.resolve("data/" + NS + "/loot_table/blocks/" + id + ".json"))) {
					problems.add(name + ": no loot table of " + id);
				}
				if (!tagged.contains(NS + ":" + id)) {
					problems.add(name + ": " + id + " in no block tag");
				}
				String textures = textures(id);
				if (textures != null) {
					problems.add(name + ": " + id + " " + textures);
				}
			}
		}
		System.out.println("[completeness] " + SpeciesShape.species().size() + " species of the planner checked: " + SpeciesShape.species());
		for (String k : WITHOUT.keySet()) {
			if (!excused.contains(k)) {
				problems.add("WITHOUT lists " + k + ", which is there or not a species of the planner (remove the entry)");
			}
		}
		assertTrue(problems.isEmpty(), String.join("\n", problems));
	}

	private static void check(List<String> problems, Set<String> excused, String species, String part, boolean present) {
		String key = species + " " + part;
		if (present) {
			return;
		}
		if (WITHOUT.containsKey(key)) {
			excused.add(key);
			return;
		}
		problems.add(species + ": no " + part);
	}

	/** Why the blockstate of a block or a texture of its models is missing, or null. */
	private static String textures(String id) throws IOException {
		Path state = find("assets/" + NS + "/blockstates/" + id + ".json");
		if (state == null) {
			return "has no blockstate";
		}
		JsonElement json = JsonParser.parseString(Files.readString(state));
		Set<String> trunk = new HashSet<>();
		trunkTextures(json, trunk);
		for (String t : trunk) {
			if (missingTexture(t)) {
				return "names the missing texture " + t;
			}
		}
		Set<String> models = new HashSet<>();
		collect(json, "model", models);
		if (models.isEmpty() && trunk.isEmpty()) {
			return "names no model";
		}
		for (String model : models) {
			String missing = modelTextures(model, 0);
			if (missing != null) {
				return missing;
			}
		}
		return null;
	}

	/** The textures of the thin trunks and root flares, which the code draws without a model file (decision I.50 of docs/00). */
	private static void trunkTextures(JsonElement e, Set<String> out) {
		if (e.isJsonArray()) {
			e.getAsJsonArray().forEach(f -> trunkTextures(f, out));
		} else if (e.isJsonObject() && !e.getAsJsonObject().has("fabric:type")) {
			e.getAsJsonObject().asMap().values().forEach(f -> trunkTextures(f, out));
		} else if (e.isJsonObject()) {
			JsonObject trunk = e.getAsJsonObject();
			assertEquals("polishforests:trunk", trunk.get("fabric:type").getAsString());
			out.add(trunk.get("end").getAsString());
			for (String barks : List.of("bark", "thick_bark")) {
				if (trunk.has(barks)) {
					trunk.getAsJsonArray(barks).forEach(t -> out.add(t.getAsString()));
				}
			}
		}
	}

	private static boolean missingTexture(String t) {
		return t.startsWith(NS + ":") && find("assets/" + NS + "/textures/" + t.substring(NS.length() + 1) + ".png") == null;
	}

	private static String modelTextures(String model, int depth) throws IOException {
		if (!model.startsWith(NS + ":") || depth > 4) {
			return null;
		}
		Path file = find("assets/" + NS + "/models/" + model.substring(NS.length() + 1) + ".json");
		if (file == null) {
			return "names the missing model " + model;
		}
		JsonObject json = JsonParser.parseString(Files.readString(file)).getAsJsonObject();
		if (json.has("textures")) {
			for (Map.Entry<String, JsonElement> e : json.getAsJsonObject("textures").entrySet()) {
				String t = e.getValue().getAsString();
				if (missingTexture(t)) {
					return "names the missing texture " + t + " (model " + model + ")";
				}
			}
		}
		return json.has("parent") ? modelTextures(json.get("parent").getAsString(), depth + 1) : null;
	}

	private static Path find(String path) {
		for (Path root : List.of(GENERATED, RESOURCES)) {
			if (Files.exists(root.resolve(path))) {
				return root.resolve(path);
			}
		}
		return null;
	}

	private static void collect(JsonElement e, String key, Set<String> out) {
		if (e.isJsonObject()) {
			for (Map.Entry<String, JsonElement> f : e.getAsJsonObject().entrySet()) {
				if (f.getKey().equals(key) && f.getValue().isJsonPrimitive()) {
					out.add(f.getValue().getAsString());
				} else {
					collect(f.getValue(), key, out);
				}
			}
		} else if (e.isJsonArray()) {
			for (JsonElement f : e.getAsJsonArray()) {
				collect(f, key, out);
			}
		}
	}

	private static Map<String, String> lang(String code) throws IOException {
		Map<String, String> out = new java.util.HashMap<>();
		for (Path root : List.of(GENERATED, RESOURCES)) {
			Path p = root.resolve("assets/" + NS + "/lang/" + code + ".json");
			if (Files.exists(p)) {
				for (Map.Entry<String, JsonElement> e : JsonParser.parseString(Files.readString(p)).getAsJsonObject().entrySet()) {
					out.put(e.getKey(), e.getValue().getAsString());
				}
			}
		}
		return out;
	}

	/** The block ids named by any block tag of the generated data or the resources. */
	private static Set<String> tagged() throws IOException {
		Set<String> out = new HashSet<>();
		for (Path root : List.of(GENERATED, RESOURCES)) {
			Path data = root.resolve("data");
			if (!Files.isDirectory(data)) {
				continue;
			}
			try (Stream<Path> files = Files.walk(data)) {
				for (Path p : files.filter(f -> f.toString().replace('\\', '/').contains("/tags/block/") && f.toString().endsWith(".json")).toList()) {
					JsonObject json = JsonParser.parseString(Files.readString(p)).getAsJsonObject();
					if (json.has("values")) {
						for (JsonElement v : json.getAsJsonArray("values")) {
							out.add(v.isJsonObject() ? v.getAsJsonObject().get("id").getAsString() : v.getAsString());
						}
					}
				}
			}
		}
		return out;
	}
}
