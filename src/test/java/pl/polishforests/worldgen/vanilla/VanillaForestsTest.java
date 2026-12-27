package pl.polishforests.worldgen.vanilla;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNotEquals;
import static org.junit.jupiter.api.Assertions.assertNotNull;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import com.google.gson.JsonElement;
import com.google.gson.JsonParser;
import java.io.IOException;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;
import java.util.Arrays;
import java.util.HashSet;
import java.util.LinkedHashSet;
import java.util.Set;
import java.util.TreeSet;
import org.junit.jupiter.api.Test;
import pl.polishforests.worldgen.chunk.ChunkHabitats;
import pl.polishforests.worldgen.feature.plan.Ecotone;
import pl.polishforests.worldgen.feature.plan.SpeciesRamp;
import pl.polishforests.worldgen.habitat.ForestSiteType;
import pl.polishforests.worldgen.habitat.Habitat;
import pl.polishforests.worldgen.habitat.HabitatBiome;
import pl.polishforests.worldgen.habitat.LandCover;
import pl.polishforests.worldgen.habitat.Species;
import pl.polishforests.worldgen.habitat.Zone;

/**
 * The table of the world type "Default + Polish Forests" (step W1, {@link VanillaForests}, docs/00 G.40): every vanilla
 * forest of the game jar is replaced or kept on purpose, every replacement is a forest of the mod with a canonical code,
 * the species ramp is full for its flags, and the foreign columns carry distinct non-forest codes.
 */
class VanillaForestsTest {
	/**
	 * The vanilla paths of a biome tag: the {@code minecraft} values of every copy on the class path (the game jar's and
	 * the mod's additions, which also name the habitat biomes).
	 */
	static Set<String> tag(String name) {
		String path = "data/minecraft/tags/worldgen/biome/" + name + ".json";
		Set<String> out = new LinkedHashSet<>();
		try {
			var urls = VanillaForestsTest.class.getClassLoader().getResources(path);
			while (urls.hasMoreElements()) {
				try (var reader = new InputStreamReader(urls.nextElement().openStream(), StandardCharsets.UTF_8)) {
					for (JsonElement e : JsonParser.parseReader(reader).getAsJsonObject().getAsJsonArray("values")) {
						String id = e.isJsonObject() ? e.getAsJsonObject().get("id").getAsString() : e.getAsString();
						if (id.startsWith("minecraft:")) {
							out.add(id.substring("minecraft:".length()));
						}
					}
				}
			}
		} catch (IOException e) {
			throw new AssertionError(e);
		}
		assertFalse(out.isEmpty(), "vanilla tag " + name);
		return out;
	}

	/**
	 * The vanilla block ids of a block tag, nested tags expanded, every copy on the class path merged (the mod's generated
	 * tags shadow the jar's, as for the biome tags).
	 */
	static Set<String> blockTag(String name) {
		Set<String> out = new LinkedHashSet<>();
		String path = "data/minecraft/tags/block/" + name + ".json";
		try {
			var urls = VanillaForestsTest.class.getClassLoader().getResources(path);
			while (urls.hasMoreElements()) {
				try (var reader = new InputStreamReader(urls.nextElement().openStream(), StandardCharsets.UTF_8)) {
					for (JsonElement e : JsonParser.parseReader(reader).getAsJsonObject().getAsJsonArray("values")) {
						String id = e.isJsonObject() ? e.getAsJsonObject().get("id").getAsString() : e.getAsString();
						if (id.startsWith("#minecraft:")) {
							out.addAll(blockTag(id.substring("#minecraft:".length())));
						} else if (id.startsWith("minecraft:")) {
							out.add(id.substring("minecraft:".length()));
						}
					}
				}
			}
		} catch (IOException e) {
			throw new AssertionError(e);
		}
		assertFalse(out.isEmpty(), "vanilla block tag " + name);
		return out;
	}

	/**
	 * The soil tag of the blocked mask holds the tops of the vanilla surface of forests (round 1 of stage 2 of W1: with
	 * {@code #minecraft:dirt}, which in 26.3 no longer holds the grass block, every forest column was blocked).
	 */
	@Test
	void theSoilTagHoldsTheVanillaForestTops() {
		assertEquals("substrate_overworld", VanillaForestWorld.SOIL_TAG.location().getPath());
		Set<String> soil = blockTag(VanillaForestWorld.SOIL_TAG.location().getPath());
		for (String top : java.util.List.of("grass_block", "podzol", "dirt", "coarse_dirt", "rooted_dirt", "mud", "moss_block")) {
			assertTrue(soil.contains(top), top + " in " + soil);
		}
		for (String rock : java.util.List.of("stone", "snow_block", "ice", "packed_ice", "calcite")) {
			assertFalse(soil.contains(rock), rock + " in " + soil);
		}
	}

	/** The carvers of a biome JSON on the class path (the game jar's or the mod's generated one). */
	static Set<String> carvers(String namespace, String path) {
		String file = "/data/" + namespace + "/worldgen/biome/" + path + ".json";
		var url = VanillaForestsTest.class.getResource(file);
		assertNotNull(url, file);
		Set<String> out = new LinkedHashSet<>();
		try (var reader = new InputStreamReader(url.openStream(), StandardCharsets.UTF_8)) {
			JsonElement carvers = JsonParser.parseReader(reader).getAsJsonObject().get("carvers");
			if (carvers != null && carvers.isJsonArray()) {
				carvers.getAsJsonArray().forEach(e -> out.add(e.getAsString()));
			} else if (carvers != null) {
				out.add(carvers.getAsString());
			}
		} catch (IOException e) {
			throw new AssertionError(e);
		}
		return out;
	}

	/**
	 * Why the carver lookup of that world type takes the vanilla biome before the swap (round 1 of the W1 review): every
	 * replaced vanilla forest carries the vanilla caves and canyons, while the habitat biomes carry no carvers (the "Poland"
	 * world has its own list), so with the swapped biome the forests would lose their caves and canyons.
	 */
	@Test
	void theReplacedForestsCarryTheCarversTheHabitatBiomesLack() {
		for (var e : VanillaForests.REPLACEMENTS.entrySet()) {
			Set<String> vanilla = carvers("minecraft", e.getKey());
			assertTrue(vanilla.containsAll(Set.of("minecraft:cave", "minecraft:cave_extra_underground", "minecraft:canyon")),
					e.getKey() + ": " + vanilla);
			assertTrue(carvers("polishforests", e.getValue().id()).isEmpty(), e.getValue().id() + " carries carvers");
		}
	}

	@Test
	void everyVanillaForestIsReplacedOrKeptOnPurpose() {
		Set<String> overworld = tag("is_overworld");
		Set<String> forests = new LinkedHashSet<>(tag("is_forest"));
		forests.addAll(tag("is_taiga"));
		forests.addAll(tag("is_jungle"));
		forests.addAll(Set.of("swamp", "mangrove_swamp", "windswept_forest", "cherry_grove"));
		for (String f : forests) {
			assertTrue(VanillaForests.REPLACEMENTS.containsKey(f) ^ VanillaForests.KEPT.contains(f), f + ": not in the table");
		}
		Set<String> table = new HashSet<>(VanillaForests.REPLACEMENTS.keySet());
		table.addAll(VanillaForests.KEPT);
		assertEquals(VanillaForests.REPLACEMENTS.size() + VanillaForests.KEPT.size(), table.size(), "replaced and kept overlap");
		for (String b : table) {
			assertTrue(overworld.contains(b), b + ": not a vanilla overworld biome");
			assertNotNull(VanillaForestsTest.class.getResource("/data/minecraft/worldgen/biome/" + b + ".json"), b);
		}
	}

	@Test
	void theReplacementsAreForestsWithCanonicalCodes() {
		for (HabitatBiome b : new LinkedHashSet<>(VanillaForests.REPLACEMENTS.values())) {
			assertTrue(VanillaForests.present(b), b.id());
			int code = VanillaForests.code(b);
			assertEquals(b, Habitat.biome(code), b.id());
			assertEquals(Zone.NONE, Habitat.zone(code), b.id());
			assertEquals(LandCover.FOREST, Habitat.cover(code), b.id());
			assertNotEquals(ForestSiteType.NONE, Habitat.siteType(code), b.id());
			assertEquals(VanillaForests.flags(b), Habitat.flags(code), b.id());
			assertTrue(VanillaForestWorld.forest(code), b.id());
		}
		// The four forests of the slice (full planner trees) all grow in that world.
		for (HabitatBiome b : new HabitatBiome[] {HabitatBiome.FRESH_PINE_FOREST, HabitatBiome.MIXED_PINE_FOREST,
				HabitatBiome.MIXED_FOREST, HabitatBiome.OAK_HORNBEAM_FOREST}) {
			assertTrue(VanillaForests.present(b), b.id());
		}
		assertFalse(VanillaForests.present(HabitatBiome.HAY_MEADOW));
		assertEquals(HabitatBiome.OAK_HORNBEAM_FOREST, VanillaForests.replacement("forest"));
		assertEquals(HabitatBiome.FRESH_PINE_FOREST, VanillaForests.replacement("old_growth_pine_taiga"));
		assertEquals(HabitatBiome.ALDER_CARR, VanillaForests.replacement("swamp"));
		assertNull(VanillaForests.replacement("plains"));
		assertNull(VanillaForests.replacement("dappled_forest"));
	}

	@Test
	void theRangeRampIsFullForEveryFlag() {
		for (double shift : new double[] {-1, 0, 1}) {
			float[] f = SpeciesRamp.factors(VanillaForests.OCEANICITY, VanillaForests.MOUNTAIN_INFLUENCE, shift);
			for (int bit = 0; bit < 4; bit++) {
				assertEquals(1F, f[bit], 1e-6F, "flag bit " + bit + " at shift " + shift);
			}
		}
		// No glacial erratics (they need P at most 0.3).
		assertTrue(VanillaForests.MOUNTAIN_INFLUENCE > 0.3F);
		assertEquals(Species.FLAG_SPRUCE | Species.FLAG_FIR, VanillaForests.flags(HabitatBiome.MONTANE_SPRUCE_FOREST));
	}

	@Test
	void foreignColumnsHaveDistinctNonForestCodes() {
		Set<Integer> codes = new HashSet<>();
		for (VanillaForests.Foreign kind : VanillaForests.Foreign.values()) {
			int code = VanillaForests.foreignCode(kind);
			assertEquals(kind.biome(), Habitat.biome(code), kind.name());
			assertNotEquals(LandCover.FOREST, Habitat.cover(code), kind.name());
			assertFalse(VanillaForestWorld.forest(code), kind.name());
			assertTrue(codes.add(code), kind.name() + ": code twice");
		}
		for (HabitatBiome b : VanillaForests.REPLACEMENTS.values()) {
			assertFalse(codes.contains(VanillaForests.code(b)), b.id());
		}
		assertEquals(VanillaForests.Foreign.RIVER, VanillaForests.foreign("frozen_river", false, false, false));
		assertEquals(VanillaForests.Foreign.SEA, VanillaForests.foreign("deep_lukewarm_ocean", false, false, false));
		assertEquals(VanillaForests.Foreign.BEACH, VanillaForests.foreign("snowy_beach", false, false, false));
		assertEquals(VanillaForests.Foreign.BEACH, VanillaForests.foreign("stony_shore", false, false, false));
		assertEquals(VanillaForests.Foreign.LAND, VanillaForests.foreign("plains", false, false, false));
		assertEquals(VanillaForests.Foreign.SEA, VanillaForests.foreign("custom", false, true, false));
		// Every vanilla river, ocean and beach by its path alone.
		for (String b : tag("is_river")) {
			assertEquals(VanillaForests.Foreign.RIVER, VanillaForests.foreign(b, false, false, false), b);
		}
		for (String b : tag("is_ocean")) {
			assertEquals(VanillaForests.Foreign.SEA, VanillaForests.foreign(b, false, false, false), b);
		}
		for (String b : tag("is_beach")) {
			assertEquals(VanillaForests.Foreign.BEACH, VanillaForests.foreign(b, false, false, false), b);
		}
	}

	@Test
	void steepColumnsDifferByTheThresholdFromANeighbor() {
		short[] tops = new short[256];
		Arrays.fill(tops, (short) 80);
		int i = 5 << 4 | 5;
		int east = 6 << 4 | 5;
		assertFalse(VanillaForestWorld.steep(tops, i));
		tops[east] = (short) (80 + VanillaForestWorld.STEEP - 1);
		assertFalse(VanillaForestWorld.steep(tops, i));
		tops[east] = (short) (80 + VanillaForestWorld.STEEP);
		assertTrue(VanillaForestWorld.steep(tops, i));
		assertTrue(VanillaForestWorld.steep(tops, east));
		assertFalse(VanillaForestWorld.steep(tops, 0));
	}

	/**
	 * Step F7 (W1-f): a forest of the mod next to a foreign land column (vanilla plains) has a forest edge as next to a
	 * meadow: the mantle on the forest's side (and the first meter of the land, whose shrub code is the forest's) and the
	 * fringe on the land, in both scales; next to a foreign river, sea or beach column the forest has no mantle (no open
	 * land). The foreign columns themselves stay blocked in the world (the gametest {@code vanilla_forests} counts mod blocks
	 * on them far from the forests).
	 */
	@Test
	void aForestNextToForeignLandHasAMantleAndAFringe() {
		int land = VanillaForests.foreignCode(VanillaForests.Foreign.LAND);
		assertTrue(Ecotone.openLand(land), "foreign land is open land at the edges");
		for (HabitatBiome forest : new HabitatBiome[] {HabitatBiome.OAK_HORNBEAM_FOREST, HabitatBiome.FRESH_PINE_FOREST,
				HabitatBiome.MONTANE_SPRUCE_FOREST}) {
			int f = VanillaForests.code(forest);
			for (double k : new double[] {1, 0.5}) {
				int[] mantle = new int[2];
				int[] fringe = new int[2];
				for (VanillaForests.Foreign kind : new VanillaForests.Foreign[] {VanillaForests.Foreign.LAND, VanillaForests.Foreign.RIVER}) {
					int other = VanillaForests.foreignCode(kind);
					int[][] chunks = new int[9][];
					for (int c = 0; c < 9; c++) {
						int dx = c / 3 - 1;
						chunks[c] = new int[256];
						for (int i = 0; i < 256; i++) {
							int x = (dx << 4) + (i >> 4);
							chunks[c][i] = x < 8 ? f : other;
						}
					}
					Ecotone.Region r = Ecotone.Region.of(0, 0, chunks, k);
					int[] shrubCodes = r.own();
					int[] groundCodes = r.own();
					Ecotone.Edges edges = Ecotone.edges(r, null, shrubCodes, groundCodes);
					int at = kind == VanillaForests.Foreign.LAND ? 0 : 1;
					for (int i = 0; i < 256; i++) {
						mantle[at] += edges.shrubs()[i] == Ecotone.Edge.MANTLE.ordinal() ? 1 : 0;
						fringe[at] += edges.ground()[i] == Ecotone.Edge.FRINGE.ordinal() ? 1 : 0;
						if (kind == VanillaForests.Foreign.LAND && edges.shrubs()[i] == Ecotone.Edge.MANTLE.ordinal()) {
							assertEquals(f, shrubCodes[i], forest.id() + ": a mantle column takes the forest's code");
						}
					}
				}
				String at = forest.id() + " k " + k;
				assertTrue(mantle[0] >= 16 * Math.max(Ecotone.MANTLE_MIN, Ecotone.MANTLE * k), at + ": mantle " + mantle[0]);
				assertTrue(fringe[0] >= 16 * Math.max(Ecotone.FRINGE_MIN, Ecotone.FRINGE * k), at + ": fringe " + fringe[0]);
				assertEquals(0, mantle[1], at + ": no mantle at a foreign river");
			}
		}
	}

	/**
	 * DP-225: a chunk saved with its terrain only keeps the codes of its columns until its decoration. A change of this table
	 * goes with a new {@link ChunkHabitats#VERSION}, or the edge of the explored land in the players' worlds gets the trees of
	 * the old table, or none.
	 */
	@Test
	void anotherTableOfTheForestsNeedsANewVersionOfTheSavedHabitats() {
		TreeSet<String> paths = new TreeSet<>(VanillaForests.REPLACEMENTS.keySet());
		paths.addAll(VanillaForests.KEPT);
		paths.addAll(VanillaForests.TREE_BIOMES);
		paths.addAll(VanillaForests.TREELESS);
		StringBuilder table = new StringBuilder();
		for (String path : paths) {
			HabitatBiome own = VanillaForests.replacement(path);
			HabitatBiome stand = VanillaForests.standForest(path);
			int code = own == null ? 0 : VanillaForests.code(own);
			int standCode = stand == null ? 0 : VanillaForests.standCode(stand);
			table.append(path).append(' ').append(VanillaForests.columnCode(VanillaForests.openLand(path), false, code, standCode))
					.append(' ').append(VanillaForests.columnCode(VanillaForests.openLand(path), true, code, standCode)).append('\n');
		}
		for (HabitatBiome forest : VanillaForests.presentBiomes()) {
			table.append(forest.id()).append(VanillaForests.site(forest) ? " site " : " ").append(VanillaForests.code(forest)).append('\n');
		}
		assertEquals("version 1: 540f04e5", "version " + ChunkHabitats.VERSION + ": " + Integer.toHexString(table.toString().hashCode()),
				() -> "raise ChunkHabitats.VERSION and write the new pair here; the table now:\n" + table);
	}

	// ------------------------------------------------------------------ step DR4-lite

	@Test
	void theOpenLandWithTreesIsThePlainsTheMeadowAndTheGrove() {
		assertEquals(VanillaForests.OpenLand.MEADOW, VanillaForests.openLand("plains"));
		assertEquals(VanillaForests.OpenLand.MEADOW, VanillaForests.openLand("sunflower_plains"));
		assertEquals(VanillaForests.OpenLand.MEADOW, VanillaForests.openLand("meadow"));
		assertEquals(VanillaForests.OpenLand.GROVE, VanillaForests.openLand("grove"));
		// Step DR4R: the other kinds (VanillaTreeFeaturesTest); no trees of the planner on the treeless and replaced biomes.
		for (String other : new String[] {"desert", "forest", "river", "beach", "ice_spikes", "stony_peaks", "lush_caves"}) {
			assertNull(VanillaForests.openLand(other), other);
		}
		for (String path : new String[] {"plains", "sunflower_plains", "meadow", "grove"}) {
			assertNull(VanillaForests.replacement(path), path + " stays a vanilla biome (terrain and surface unchanged)");
		}
		assertTrue(VanillaForests.KEPT.contains("grove"), "the grove stays as a biome");
		assertFalse(VanillaForests.REPLACED_TREE_FEATURES.contains("patch_bush"), "a bush patch is no tree");
	}

	@Test
	void theCopseAndGroveCodesAreOpenLandOfTheirOwn() {
		int land = VanillaForests.foreignCode(VanillaForests.Foreign.LAND);
		int[] codes = {land, VanillaForests.COPSE_CODE, VanillaForests.GROVE_CODE};
		assertEquals(3, Arrays.stream(codes).distinct().count());
		for (int code : codes) {
			assertEquals(HabitatBiome.HAY_MEADOW, Habitat.biome(code));
			assertFalse(VanillaForestWorld.forest(code), "an open-land code is no forest of the mod (blocked, no dispatchers)");
			assertTrue(VanillaForests.openLandCode(code));
			assertEquals(Zone.NONE, Habitat.zone(code));
			assertEquals(ForestSiteType.NONE, Habitat.siteType(code));
		}
		assertEquals(pl.polishforests.worldgen.habitat.Association.FIELD_COPSE, Habitat.association(VanillaForests.COPSE_CODE));
		assertEquals(pl.polishforests.worldgen.habitat.Association.GROVE_SPRUCES, Habitat.association(VanillaForests.GROVE_CODE));
		assertTrue(Habitat.has(VanillaForests.GROVE_CODE, Species.SPRUCE));
		assertTrue(Habitat.has(VanillaForests.COPSE_CODE, Species.HORNBEAM));
		for (VanillaForests.Foreign kind : new VanillaForests.Foreign[] {VanillaForests.Foreign.RIVER, VanillaForests.Foreign.SEA,
				VanillaForests.Foreign.BEACH}) {
			assertFalse(VanillaForests.openLandCode(VanillaForests.foreignCode(kind)), kind.name());
		}
		for (HabitatBiome b : VanillaForests.REPLACEMENTS.values()) {
			assertFalse(VanillaForests.openLandCode(VanillaForests.code(b)), b.id() + ": a forest code that an ecotone gives");
		}
		assertEquals(VanillaForests.GROVE_CODE, VanillaForests.columnCode(VanillaForests.OpenLand.GROVE, false, land, 0));
		assertEquals(VanillaForests.GROVE_CODE, VanillaForests.columnCode(VanillaForests.OpenLand.GROVE, true, land, 0));
		assertEquals(VanillaForests.COPSE_CODE, VanillaForests.columnCode(VanillaForests.OpenLand.MEADOW, true, land, 0));
		assertEquals(land, VanillaForests.columnCode(VanillaForests.OpenLand.MEADOW, false, land, 0));
		assertEquals(land, VanillaForests.columnCode(null, true, land, 0));
		assertEquals(VanillaForests.HEATH_CODE, VanillaForests.columnCode(VanillaForests.OpenLand.HEATH, true, land, 0));
		int stand = VanillaForests.standCode(HabitatBiome.ELM_ASH_FOREST);
		assertEquals(stand, VanillaForests.columnCode(VanillaForests.OpenLand.STAND, true, land, stand));
	}

	@Test
	void theHeathCodeIsOpenLandOfItsOwn() {
		int heath = VanillaForests.HEATH_CODE;
		assertEquals(HabitatBiome.HEATH, Habitat.biome(heath));
		assertEquals(LandCover.OPEN, Habitat.cover(heath));
		assertEquals(0, Habitat.flags(heath));
		assertTrue(VanillaForests.openLandCode(heath));
		assertFalse(VanillaForestWorld.forest(heath));
		assertFalse(VanillaForests.standCode(heath));
		int land = VanillaForests.foreignCode(VanillaForests.Foreign.LAND);
		assertEquals(4, Arrays.stream(new int[] {land, VanillaForests.COPSE_CODE, VanillaForests.GROVE_CODE, heath}).distinct().count());
	}

	@Test
	void standCodesPlantTheirForestButAreNoForestColumns() {
		Set<Integer> canonical = new HashSet<>();
		for (HabitatBiome b : VanillaForests.REPLACEMENTS.values()) {
			canonical.add(VanillaForests.code(b));
		}
		for (HabitatBiome b : pl.polishforests.worldgen.feature.plan.ForestBlend.FORESTS) {
			int stand = VanillaForests.standCode(b);
			assertEquals(b, Habitat.biome(stand), b.id());
			assertEquals(LandCover.OPEN, Habitat.cover(stand), b.id());
			assertEquals(Zone.NONE, Habitat.zone(stand), b.id());
			assertNotEquals(ForestSiteType.NONE, Habitat.siteType(stand), b.id() + ": the forest's site type");
			assertEquals(pl.polishforests.worldgen.habitat.Association.TYPICAL, Habitat.association(stand), b.id());
			assertTrue(VanillaForests.standCode(stand), b.id());
			assertFalse(VanillaForests.forestCode(stand), b.id() + ": blocked, no dispatchers, no column climate");
			assertFalse(VanillaForestWorld.forest(stand), b.id());
			assertFalse(VanillaForests.openLandCode(stand), b.id());
			assertFalse(canonical.contains(stand), b.id() + ": told from a forest column of the mod");
			assertTrue(pl.polishforests.worldgen.feature.plan.ForestBlend.member(stand) > 0, b.id() + ": blends with the forests");
			// A stand column plants its own stand and the forest it blends with; the lone trees of the open land too.
			assertTrue(VanillaForests.openTreeCode(stand, stand), b.id());
			assertTrue(VanillaForests.openTreeCode(stand, VanillaForests.code(HabitatBiome.MIXED_FOREST)), b.id());
			assertTrue(VanillaForests.openTreeCode(stand, VanillaForests.foreignCode(VanillaForests.Foreign.LAND)), b.id());
			assertFalse(VanillaForests.openTreeCode(stand, VanillaForests.foreignCode(VanillaForests.Foreign.RIVER)), b.id());
		}
		// The canonical codes of the forest columns stay forest columns.
		for (int code : canonical) {
			assertTrue(VanillaForests.forestCode(code));
			assertFalse(VanillaForests.standCode(code));
		}
		// On the plain open land a forest code from an ecotone still plants nothing (the forest edge, DR4-lite).
		int land = VanillaForests.foreignCode(VanillaForests.Foreign.LAND);
		assertFalse(VanillaForests.openTreeCode(land, VanillaForests.code(HabitatBiome.OAK_HORNBEAM_FOREST)));
		assertFalse(VanillaForests.openTreeCode(land, VanillaForests.standCode(HabitatBiome.ELM_ASH_FOREST)));
		assertTrue(VanillaForests.openTreeCode(land, land));
		assertThrows(IllegalArgumentException.class, () -> VanillaForests.standCode(HabitatBiome.HAY_MEADOW));
	}

	@Test
	void copsesAreRoundedPatchesOfAFewPercentOfTheOpenLand() {
		for (long seed : new long[] {20261104L, 1L, -42L}) {
			pl.polishforests.worldgen.landscape.Noise copses = new pl.polishforests.worldgen.landscape.Noise(seed)
					.derive(VanillaForests.COPSE_SALT);
			int in = 0;
			int n = 0;
			for (int x = -4000; x < 4000; x += 4) {
				for (int z = -4000; z < 4000; z += 4) {
					in += VanillaForests.copse(copses, x, z) ? 1 : 0;
					n++;
				}
			}
			double share = (double) in / n;
			assertTrue(share > 0.015 && share < 0.05, "seed " + seed + ": copse share " + share);
			// Patches, not scattered columns: the mean run of copse columns along x.
			int columns = 0;
			int runs = 0;
			for (int z = 0; z < 1000; z++) {
				boolean last = false;
				for (int x = 0; x < 1000; x++) {
					boolean c = VanillaForests.copse(copses, x, z);
					columns += c ? 1 : 0;
					runs += c && !last ? 1 : 0;
					last = c;
				}
			}
			double run = runs == 0 ? 0 : (double) columns / runs;
			assertTrue(run >= 5 && run <= 20, "seed " + seed + ": mean copse run " + run + " blocks");
			assertEquals(VanillaForests.copse(copses, 123, -456), VanillaForests.copse(
					new pl.polishforests.worldgen.landscape.Noise(seed).derive(VanillaForests.COPSE_SALT), 123, -456));
		}
	}
}
