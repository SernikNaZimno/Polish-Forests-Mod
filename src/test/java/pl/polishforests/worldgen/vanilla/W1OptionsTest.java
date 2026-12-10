package pl.polishforests.worldgen.vanilla;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNotNull;
import static org.junit.jupiter.api.Assertions.assertTrue;

import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import com.mojang.serialization.Codec;
import com.mojang.serialization.JsonOps;
import java.io.IOException;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;
import org.junit.jupiter.api.Test;

/**
 * Step W1S: the options of the world type "Default + Polish Forests" saved with its biome source ({@link W1Options}):
 * a world saved before W1S (no field) has the mod soils off, the preset of new worlds turns them on, every field is
 * written, also when off.
 */
class W1OptionsTest {
	private static final Codec<W1Options> CODEC = W1Options.MAP_CODEC.codec();

	private static W1Options decode(JsonElement json) {
		return CODEC.parse(JsonOps.INSTANCE, json).getOrThrow();
	}

	private static JsonObject encode(W1Options options) {
		return CODEC.encodeStart(JsonOps.INSTANCE, options).getOrThrow().getAsJsonObject();
	}

	@Test
	void anOldWorldHasTheModSoilsOff() {
		// The biome source of a world made before W1S, as its level.dat holds it.
		W1Options old = decode(JsonParser.parseString(
				"{\"type\":\"polishforests:vanilla_forests\",\"source\":{\"type\":\"minecraft:multi_noise\",\"preset\":\"minecraft:overworld\"}}"));
		assertEquals(W1Options.OLD_WORLD, old);
		assertFalse(old.modSoils());
	}

	@Test
	void theOptionIsWrittenAndReadBack() {
		for (boolean on : new boolean[] {false, true}) {
			W1Options options = W1Options.NEW_WORLD.withModSoils(on);
			JsonObject saved = encode(options);
			assertTrue(saved.has("mod_soils"), "the field is written also when off: " + saved);
			assertEquals(on, saved.get("mod_soils").getAsBoolean());
			assertEquals(options, decode(saved));
		}
		assertTrue(W1Options.NEW_WORLD.modSoils());
	}

	@Test
	void thePresetOfNewWorldsTurnsTheModSoilsOn() {
		String path = "/data/polishforests/worldgen/world_preset/default_polish_forests.json";
		var stream = W1OptionsTest.class.getResourceAsStream(path);
		assertNotNull(stream, path);
		JsonObject preset;
		try (var reader = new InputStreamReader(stream, StandardCharsets.UTF_8)) {
			preset = JsonParser.parseReader(reader).getAsJsonObject();
		} catch (IOException e) {
			throw new AssertionError(e);
		}
		JsonObject source = preset.getAsJsonObject("dimensions").getAsJsonObject("minecraft:overworld")
				.getAsJsonObject("generator").getAsJsonObject("biome_source");
		assertEquals(W1Options.NEW_WORLD, decode(source));
	}
}
