package pl.polishforests.gametest;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import com.google.gson.JsonArray;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import java.io.IOException;
import java.nio.file.Path;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.function.Consumer;
import org.junit.jupiter.api.BeforeAll;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import pl.polishforests.block.GameRegistries;

/**
 * The comparison of the game test {@code old_world} (R-13, {@link OldWorldDiff}): a loss fails with and without a baseline, a
 * changed value of the older version itself is only listed, and only in the same place with the same value.
 */
class OldWorldDiffTest {
	private static final String BUSH = "polishforests:bilberry[berries=true,mossy=false]";
	private static final int BUSH_AT = 5 << 8 | 3 << 4 | 2;
	private static final String BUSH_PLACE = "34 69 -45";
	private static final String ATTRIBUTES = "attributes:[{base:0.25d,id:\"minecraft:movement_speed\"},{base:30.0d,id:\"minecraft:follow_range\","
			+ "modifiers:[{amount:0.02d,id:\"minecraft:random_spawn_bonus\",operation:\"add_multiplied_base\"},"
			+ "{amount:1.0d,id:\"polishforests:old\",operation:\"add_value\"}]}]";

	@BeforeAll
	static void bootstrap() {
		GameRegistries.bootstrap();
	}

	/** A world as the older version writes it down: one section with a bilberry, a chest and a vault, a boar and the player. */
	private static JsonObject world() {
		JsonObject world = JsonParser.parseString("""
				{"settings": {"seed": "20261104", "difficulty": "normal", "game_time": 100, "game_rules": {"minecraft:mob_griefing": "false"},
				 "world_gen": {"dimensions": {"minecraft:overworld": {"generator": {"scale": "gameplay"}}}}},
				 "chunk_x": 2, "chunk_z": -3, "radius": 2,
				 "chunks": [{"x": 2, "z": -3, "sections": [{"y": 4}],
				  "block_entities": {}, "attachments": {"polishforests:chunk_habitats": "{forest:3,cells:[1,2,3]}"}}],
				 "entities": [{"uuid": "86a83039-368a-42b4-9178-13e6b33aaea4", "type": "polishforests:wild_boar", "pos": "34.5 69.0 -44.5"}]}
				""").getAsJsonObject();
		JsonObject section = section(world);
		section.add("blocks", OldWorldManifest.runs(4096, i -> i == BUSH_AT ? BUSH : i < 1280 ? "minecraft:stone" : "minecraft:air"));
		section.add("biomes", OldWorldManifest.runs(64, i -> i < 32 ? "polishforests:oak_hornbeam_forest" : "polishforests:fresh_pine_forest"));
		blockEntities(world).addProperty("33, 70, -46",
				"{Items:[{Slot:0b,count:3,id:\"polishforests:beech_log\"},{Slot:7b,count:1,id:\"polishforests:bilberries\"}],id:\"minecraft:chest\"}");
		blockEntities(world).addProperty("40, 64, -40", "{id:\"minecraft:vault\",server_data:{state_updating_resumes_at:120L,total_ejections_needed:0}}");
		boar(world).addProperty("data", "{CustomName:\"boar\",Health:20.0f,Motion:[0.0d,0.0d,0.0d],OnGround:0b,Pos:[34.5d,69.0d,-44.5d]," + ATTRIBUTES + "}");
		world.addProperty("player", "{Inventory:[{Slot:4b,count:1,id:\"polishforests:beech_trunk\"}],XpLevel:7,XpSeed:0,"
				+ "equipment:{offhand:{count:5,id:\"polishforests:bilberries\"}}," + ATTRIBUTES
				+ ",recipeBook:{recipes:[\"minecraft:barrel\",\"polishforests:beech_planks\"],toBeDisplayed:[\"minecraft:barrel\"]}"
				+ ",warden_spawn_tracker:{ticks_since_last_warning:40,warning_level:0}}");
		return world;
	}

	private static JsonObject chunk(JsonObject world) {
		return world.getAsJsonArray("chunks").get(0).getAsJsonObject();
	}

	private static JsonObject section(JsonObject world) {
		return chunk(world).getAsJsonArray("sections").get(0).getAsJsonObject();
	}

	private static JsonObject blockEntities(JsonObject world) {
		return chunk(world).getAsJsonObject("block_entities");
	}

	private static JsonObject boar(JsonObject world) {
		return world.getAsJsonArray("entities").get(0).getAsJsonObject();
	}

	private static Consumer<JsonObject> block(int at, String state) {
		return world -> {
			String[] states = OldWorldManifest.expand(section(world).getAsJsonObject("blocks"), 4096);
			states[at] = state;
			section(world).add("blocks", OldWorldManifest.runs(4096, i -> states[i]));
		};
	}

	/** Replaces a part of the saved text of an object, which must be there. */
	private static void replace(JsonObject object, String key, String from, String to) {
		String text = object.get(key).getAsString();
		assertTrue(text.contains(from), () -> from + " is not in " + text);
		object.addProperty(key, text.replace(from, to));
	}

	private static Consumer<JsonObject> inBoar(String from, String to) {
		return world -> replace(boar(world), "data", from, to);
	}

	private static Consumer<JsonObject> inPlayer(String from, String to) {
		return world -> replace(world, "player", from, to);
	}

	private static Consumer<JsonObject> inBlockEntity(String place, String from, String to) {
		return world -> replace(blockEntities(world), place, from, to);
	}

	@SafeVarargs
	private static JsonObject after(Consumer<JsonObject>... changes) {
		JsonObject world = world();
		for (Consumer<JsonObject> change : changes) {
			change.accept(world);
		}
		return world;
	}

	private static List<String> failures(JsonObject now, JsonObject baseline) {
		return OldWorldDiff.compare(world(), now, baseline).failures("opened");
	}

	private static void assertLoss(String name, String part, JsonObject now, JsonObject baseline) {
		List<String> failures = failures(now, baseline);
		assertTrue(failures.stream().anyMatch(f -> f.contains(" " + part + " differ")), name + ": expected a loss of " + part + ", got " + failures);
	}

	@Test
	void theSameWorldLosesNothing() {
		for (JsonObject baseline : new JsonObject[] {null, world()}) {
			OldWorldDiff.Result result = OldWorldDiff.compare(world(), world(), baseline);
			assertEquals(List.of(), result.failures("opened"));
			assertTrue(result.text("").contains("blocks          compared     4096, different 0"), result.text(""));
			assertTrue(result.text("").contains("item stacks     compared        3, different 0"), result.text(""));
		}
	}

	/** Things that are gone or replaced by something else: a loss, also when the older version loses them in its own world. */
	private static Map<String, Map.Entry<String, Consumer<JsonObject>>> gone() {
		Map<String, Map.Entry<String, Consumer<JsonObject>>> out = new LinkedHashMap<>();
		out.put("a block", Map.entry("blocks", block(BUSH_AT, "minecraft:air")));
		out.put("a section", Map.entry("blocks", w -> chunk(w).add("sections", new JsonArray())));
		out.put("a chunk", Map.entry("blocks", w -> w.add("chunks", new JsonArray())));
		out.put("a biome", Map.entry("biome cells", w -> section(w).add("biomes", OldWorldManifest.runs(64, i -> "polishforests:fresh_pine_forest"))));
		out.put("a block entity", Map.entry("block entities", w -> blockEntities(w).remove("33, 70, -46")));
		out.put("an item in a chest", Map.entry("item stacks",
				inBlockEntity("33, 70, -46", ",{Slot:7b,count:1,id:\"polishforests:bilberries\"}", "")));
		out.put("one of three items", Map.entry("item stacks", inBlockEntity("33, 70, -46", "count:3", "count:2")));
		out.put("an item of the player", Map.entry("item stacks", inPlayer("{Slot:4b,count:1,id:\"polishforests:beech_trunk\"}", "")));
		out.put("another item in the hand", Map.entry("player fields", inPlayer("id:\"polishforests:bilberries\"", "id:\"minecraft:dirt\"")));
		out.put("the habitats of a chunk", Map.entry("chunk data", w -> chunk(w).add("attachments", new JsonObject())));
		out.put("a shorter list", Map.entry("chunk data", w -> replace(chunk(w).getAsJsonObject("attachments"), "polishforests:chunk_habitats", "1,2,3", "1,3")));
		out.put("an animal", Map.entry("entities", w -> w.add("entities", new JsonArray())));
		out.put("another animal in its place", Map.entry("entities", w -> boar(w).addProperty("type", "polishforests:roe_deer")));
		out.put("the name of an animal", Map.entry("entities", inBoar("CustomName:\"boar\",", "")));
		out.put("an attribute of an animal", Map.entry("entities", inBoar("{base:0.25d,id:\"minecraft:movement_speed\"},", "")));
		out.put("a modifier of an animal", Map.entry("entities", inBoar(",{amount:1.0d,id:\"polishforests:old\",operation:\"add_value\"}", "")));
		out.put("a field of the player", Map.entry("player fields", inPlayer("XpLevel:7,", "")));
		out.put("a recipe of the player", Map.entry("player fields", inPlayer(",\"polishforests:beech_planks\"", "")));
		out.put("a game rule", Map.entry("settings", w -> w.getAsJsonObject("settings").getAsJsonObject("game_rules").remove("minecraft:mob_griefing")));
		return out;
	}

	/** Things that are still there with another value: a loss unless the older version changes them in the same way. */
	private static Map<String, Map.Entry<String, Consumer<JsonObject>>> changed() {
		Map<String, Map.Entry<String, Consumer<JsonObject>>> out = new LinkedHashMap<>();
		out.put("the state of a block", Map.entry("blocks", block(BUSH_AT, BUSH.replace("berries=true", "berries=false"))));
		out.put("a field of a block entity", Map.entry("block entities", inBlockEntity("40, 64, -40", "needed:0", "needed:2")));
		out.put("a value of a chunk", Map.entry("chunk data", w -> replace(chunk(w).getAsJsonObject("attachments"), "polishforests:chunk_habitats", "forest:3", "forest:4")));
		out.put("the place of an animal", Map.entry("entities", w -> boar(w).addProperty("pos", "34.5 68.0 -44.5")));
		out.put("the base of an attribute", Map.entry("entities", inBoar("base:0.25d", "base:0.2d")));
		out.put("the amount of a modifier", Map.entry("entities", inBoar("amount:0.02d", "amount:0.03d")));
		out.put("the levels of the player", Map.entry("player fields", inPlayer("XpLevel:7", "XpLevel:0")));
		out.put("the difficulty", Map.entry("settings", w -> w.getAsJsonObject("settings").addProperty("difficulty", "easy")));
		out.put("the scale of the world", Map.entry("settings", w -> w.getAsJsonObject("settings").getAsJsonObject("world_gen").getAsJsonObject("dimensions")
				.getAsJsonObject("minecraft:overworld").getAsJsonObject("generator").addProperty("scale", "realistic")));
		return out;
	}

	@Test
	void everyLossFails() {
		gone().forEach((name, c) -> {
			JsonObject now = after(c.getValue());
			assertLoss(name, c.getKey(), now, null);
			assertLoss(name, c.getKey(), now, world());
			if (!name.equals("an animal")) {
				// A baseline without any animal of the world cannot be told from one of another world, see below.
				assertLoss(name + ", also in the older version", c.getKey(), now, now);
			}
		});
	}

	@Test
	void aChangedValueFailsUnlessTheOlderVersionChangesItInTheSameWay() {
		changed().forEach((name, c) -> {
			JsonObject now = after(c.getValue());
			assertLoss(name, c.getKey(), now, null);
			assertLoss(name, c.getKey(), now, world());
			OldWorldDiff.Result result = OldWorldDiff.compare(world(), now, now);
			assertEquals(List.of(), result.failures("opened"), name);
			assertEquals(1, result.part(c.getKey()).older(), name);
			assertTrue(result.text("").contains("as in the older version: "), name);
		});
	}

	@Test
	void aChangeInAnotherPlaceOrToAnotherValueIsALoss() {
		JsonObject now = after(block(BUSH_AT, BUSH.replace("berries=true", "berries=false")));
		assertLoss("another value in the older version", "blocks", now, after(block(BUSH_AT, BUSH.replace("mossy=false", "mossy=true"))));
		Consumer<JsonObject> second = block(BUSH_AT + 1, BUSH);
		JsonObject old = after(second);
		JsonObject elsewhere = after(second, block(BUSH_AT + 1, BUSH.replace("berries=true", "berries=false")));
		JsonObject here = after(second, block(BUSH_AT, BUSH.replace("berries=true", "berries=false")));
		List<String> failures = OldWorldDiff.compare(old, here, elsewhere).failures("opened");
		assertEquals(1, failures.size(), failures.toString());
		assertTrue(failures.getFirst().contains(BUSH_PLACE + ": " + BUSH), failures.toString());
	}

	/** The game writes these lists from maps and sets without an order. */
	@Test
	void theOrderOfAttributesModifiersAndRecipesIsNoDifference() {
		String turned = "attributes:[{base:30.0d,id:\"minecraft:follow_range\",modifiers:[{amount:1.0d,id:\"polishforests:old\",operation:\"add_value\"},"
				+ "{amount:0.02d,id:\"minecraft:random_spawn_bonus\",operation:\"add_multiplied_base\"}]},{base:0.25d,id:\"minecraft:movement_speed\"}]";
		JsonObject now = after(inBoar(ATTRIBUTES, turned), inPlayer(ATTRIBUTES, turned),
				inPlayer("[\"minecraft:barrel\",\"polishforests:beech_planks\"]", "[\"polishforests:beech_planks\",\"minecraft:barrel\"]"));
		OldWorldDiff.Result result = OldWorldDiff.compare(world(), now, null);
		assertEquals(List.of(), result.failures("opened"));
		assertEquals(OldWorldDiff.compare(world(), world(), null).text(""), result.text(""));
	}

	@Test
	void clocksMayOnlyGoOn() {
		Consumer<JsonObject> time = w -> w.getAsJsonObject("settings").addProperty("game_time", 340);
		JsonObject now = after(time, inBlockEntity("40, 64, -40", "at:120L", "at:360L"), inPlayer("warning:40", "warning:7"),
				inPlayer("XpSeed:0", "XpSeed:-1234"), inBoar("Motion:[0.0d,0.0d", "Motion:[0.0d,-0.08d"));
		OldWorldDiff.Result result = OldWorldDiff.compare(world(), now, null);
		assertEquals(List.of(), result.failures("opened"));
		for (String listed : List.of("clock: game_time: 100 -> 340", "clock: 40, 64, -40: server_data.state_updating_resumes_at: 120L -> 360L",
				"counter: warden_spawn_tracker.ticks_since_last_warning: 40 -> 7", "drawn by the game at the first load: XpSeed: 0 -> -1234",
				"movement: polishforests:wild_boar 86a83039-368a-42b4-9178-13e6b33aaea4: Motion[1]: 0.0d -> -0.08d")) {
			assertTrue(result.text("").contains(listed), () -> listed + " is not in\n" + result.text(""));
		}

		Map<String, Map.Entry<String, Consumer<JsonObject>>> losses = new LinkedHashMap<>();
		losses.put("time goes back", Map.entry("settings", w -> w.getAsJsonObject("settings").addProperty("game_time", 99)));
		losses.put("no time", Map.entry("settings", w -> w.getAsJsonObject("settings").remove("game_time")));
		losses.put("the vault goes back", Map.entry("block entities", inBlockEntity("40, 64, -40", "at:120L", "at:20L")));
		losses.put("the vault forgets", Map.entry("block entities", inBlockEntity("40, 64, -40", "state_updating_resumes_at:120L,", "")));
		losses.put("no counter", Map.entry("player fields", inPlayer("ticks_since_last_warning:40,", "")));
		losses.put("another counter", Map.entry("player fields", inPlayer("warning_level:0", "warning_level:1")));
		losses.forEach((name, c) -> assertLoss(name, c.getKey(), after(c.getValue()), null));
		JsonObject seeded = after(inPlayer("XpSeed:0", "XpSeed:5"));
		assertEquals(1, OldWorldDiff.compare(seeded, after(inPlayer("XpSeed:0", "XpSeed:6")), null).failures("opened").size(), "a drawn seed stays");
	}

	/** An item that lies on the ground. */
	private static Consumer<JsonObject> dropped(String age, String item) {
		return world -> {
			JsonObject entity = new JsonObject();
			entity.addProperty("uuid", "27e678f3-cef2-4a0d-915d-ebbd17c0f60a");
			entity.addProperty("type", "minecraft:item");
			entity.addProperty("pos", "20.4 141.0 -75.6");
			entity.addProperty("data", "{Age:" + age + ",Item:{count:1,id:\"" + item + "\"},Motion:[0.0d,-0.04d,0.0d],PickupDelay:0s}");
			world.getAsJsonArray("entities").add(entity);
		};
	}

	@Test
	void aDroppedItemOnlyGetsOlder() {
		JsonObject old = after(dropped("2157s", "minecraft:azalea"));
		OldWorldDiff.Result result = OldWorldDiff.compare(old, after(dropped("2277s", "minecraft:azalea")), null);
		assertEquals(List.of(), result.failures("opened"));
		assertTrue(result.text("").contains("clock: minecraft:item 27e678f3-cef2-4a0d-915d-ebbd17c0f60a: Age: 2157s -> 2277s"), () -> result.text(""));

		Map<String, JsonObject> losses = new LinkedHashMap<>();
		losses.put("it gets younger", after(dropped("2100s", "minecraft:azalea")));
		losses.put("another item", after(dropped("2277s", "minecraft:moss_carpet")));
		losses.put("it is gone", world());
		losses.forEach((name, now) -> assertFalse(OldWorldDiff.compare(old, now, null).failures("opened").isEmpty(), name));
		// The game never removes an item with this age, and counts it no further.
		JsonObject lasting = after(dropped("-32768s", "minecraft:azalea"));
		assertFalse(OldWorldDiff.compare(lasting, after(dropped("5s", "minecraft:azalea")), null).failures("opened").isEmpty(), "a lasting item");
		// The age of an animal says whether it is a young one.
		JsonObject young = after(inBoar("CustomName:", "Age:-24000,CustomName:"));
		assertFalse(OldWorldDiff.compare(young, after(inBoar("CustomName:", "Age:0,CustomName:")), null).failures("opened").isEmpty(), "a young animal");
	}

	@Test
	void newThingsAreOnlyReported() {
		Consumer<JsonObject> rule = w -> w.getAsJsonObject("settings").getAsJsonObject("game_rules").addProperty("polishforests:boar_aggression", "true");
		Consumer<JsonObject> stamp = w -> chunk(w).getAsJsonObject("attachments").addProperty("polishforests:berry_season", "4");
		Consumer<JsonObject> animal = w -> {
			JsonObject second = boar(w).deepCopy();
			second.addProperty("uuid", "00000000-0000-0000-0000-000000000001");
			w.getAsJsonArray("entities").add(second);
		};
		JsonObject now = after(rule, stamp, animal, inBoar("Health:20.0f", "Health:20.0f,Angry:0b"));
		OldWorldDiff.Result result = OldWorldDiff.compare(world(), now, after(stamp));
		assertEquals(List.of(), result.failures("opened"));
		for (String listed : List.of("new: game_rules.polishforests:boar_aggression = true\n",
				"new: chunk 2 -3 polishforests:berry_season = 4 (the older version adds it too)\n",
				"new: polishforests:wild_boar 86a83039-368a-42b4-9178-13e6b33aaea4: Angry = 0b\n", "new: entity polishforests:wild_boar: pos = 34.5 69.0 -44.5\n")) {
			assertTrue(result.text("").contains(listed), () -> listed + " is not in\n" + result.text(""));
		}
	}

	/** A block may get a new property as long as an old block has the default value of it. */
	@Test
	void aNewBlockPropertyIsReportedOnlyWithItsDefaultValue() {
		JsonObject old = after(block(0, "minecraft:oak_log"));
		OldWorldDiff.Result result = OldWorldDiff.compare(old, after(block(0, "minecraft:oak_log[axis=y]")), null);
		assertEquals(List.of(), result.failures("opened"));
		assertTrue(result.text("").contains("new: block property with its default value: minecraft:oak_log {axis=y} at 1 places"), result.text(""));
		assertEquals(1, OldWorldDiff.compare(old, after(block(0, "minecraft:oak_log[axis=x]")), null).failures("opened").size());
	}

	@Test
	void aBaselineOfAnotherWorldIsRefused() {
		JsonObject otherPlace = after(w -> w.addProperty("chunk_x", 3));
		JsonObject madeAnew = after(w -> boar(w).addProperty("uuid", "00000000-0000-0000-0000-000000000001"));
		for (JsonObject baseline : List.of(otherPlace, madeAnew)) {
			assertThrows(IllegalArgumentException.class, () -> OldWorldDiff.compare(world(), world(), baseline));
		}
	}

	/** The tool without the game: the same verdict from the files of a run. */
	@Test
	void savedCapturesAreJudgedWithoutTheGame(@TempDir Path folder) throws IOException {
		Path made = folder.resolve("made");
		Path opened = folder.resolve("opened");
		Path base = folder.resolve("base");
		OldWorldManifest.write(made.resolve("forest/manifest.json.gz"), world());
		JsonObject ripe = after(block(BUSH_AT, BUSH.replace("berries=true", "berries=false")));
		for (int i = 1; i <= 3; i++) {
			OldWorldManifest.write(opened.resolve("forest_" + i + ".json.gz"), ripe);
			OldWorldManifest.write(base.resolve("forest_" + i + ".json.gz"), ripe);
		}
		OldWorldCompare.Verdict verdict = OldWorldCompare.judge(made, opened, base);
		assertEquals(List.of(), verdict.failures(), verdict.report());
		assertTrue(verdict.report().contains("PASS forest"), verdict.report());
		assertEquals(3, OldWorldCompare.judge(made, opened, null).failures().size());

		OldWorldManifest.write(opened.resolve("forest_3.json.gz"), after(inPlayer("{Slot:4b,count:1,id:\"polishforests:beech_trunk\"}", "")));
		List<String> failures = OldWorldCompare.judge(made, opened, base).failures();
		assertTrue(failures.stream().allMatch(f -> f.startsWith("forest: second opening: ")), failures.toString());
		assertTrue(failures.stream().anyMatch(f -> f.contains("1 of 3 item stacks differ")), failures.toString());

		OldWorldManifest.write(made.resolve("meadow/manifest.json.gz"), world());
		assertTrue(OldWorldCompare.judge(made, opened, base).failures().contains("meadow: first opening: meadow_1.json.gz is missing in " + opened));
	}
}
