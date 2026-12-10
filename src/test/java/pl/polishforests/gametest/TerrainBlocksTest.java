package pl.polishforests.gametest;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.io.BufferedReader;
import java.io.IOException;
import java.io.StringReader;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import org.junit.jupiter.api.Test;

/** The report of terrain differences between two mod sets (decision J1-q): counting the blocks, the tolerance, the file. */
class TerrainBlocksTest {
	private static final String HEAD = TerrainBlocks.header("realistic natural 0", 0xABCL, -64, 319);

	private static BufferedReader file(String... lines) {
		return new BufferedReader(new StringReader(String.join("\n", lines)));
	}

	@Test
	void onlyTheOtherModSetsFileGetsTheTolerance() {
		assertTrue(TerrainBlocks.isOtherModSet("plain.txt", "optimization"));
		assertTrue(TerrainBlocks.isOtherModSet("optimization.txt", "plain"));
		// The same mod set, and any file that does not name its mod set, stay exact.
		assertFalse(TerrainBlocks.isOtherModSet("plain.txt", "plain"));
		assertFalse(TerrainBlocks.isOtherModSet("optimization.txt", "optimization"));
		assertFalse(TerrainBlocks.isOtherModSet("base.txt", "optimization"));
	}

	@Test
	void countsSingleBlocksOverDifferentRuns() {
		List<TerrainBlocks.Block> first = new ArrayList<>();
		// The stone run is cut by one air block in one column only (the case of J1: cave density exactly at the limit).
		int n = TerrainBlocks.diffColumn("3 -5 -64:stone 100:air", "3 -5 -64:stone 95:air 96:stone 100:air", 319, first);
		assertEquals(1, n);
		assertEquals(new TerrainBlocks.Block(3, 95, -5, "stone", "air"), first.get(0));
	}

	@Test
	void countsARunThatEndsAtTheTopOfTheColumn() {
		List<TerrainBlocks.Block> first = new ArrayList<>();
		assertEquals(20, TerrainBlocks.diffColumn("0 0 -64:stone 300:air", "0 0 -64:stone 300:water", 319, first));
		assertEquals(TerrainBlocks.REPORTED_BLOCKS, first.size());
		assertEquals(300, first.get(0).y());
	}

	@Test
	void aSoilStepSortsTopSwapsFromOtherChanges() throws IOException {
		// Step C1 (KC-3): coarse dirt and grass on the ranker become scree near the top; a changed block deeper down, or a
		// swap of a block that is not soil, is counted apart.
		Map<String, TerrainBlocks.SoilDiff> r = TerrainBlocks.compareSoil(
				file(HEAD,
						"0 0 -64:Block{minecraft:stone} 98:Block{polishforests:granite_scree} 100:Block{minecraft:air}",
						"0 1 -64:Block{minecraft:stone} 99:Block{minecraft:grass_block} 100:Block{minecraft:air}",
						"0 2 -64:Block{minecraft:stone} 50:Block{minecraft:air} 51:Block{minecraft:stone} 100:Block{minecraft:air}"),
				file(HEAD,
						"0 0 -64:Block{minecraft:stone} 98:Block{minecraft:coarse_dirt} 99:Block{minecraft:grass_block} 100:Block{minecraft:air}",
						"0 1 -64:Block{minecraft:stone} 99:Block{minecraft:grass_block} 100:Block{minecraft:air}",
						"0 2 -64:Block{minecraft:stone} 100:Block{minecraft:air}"));
		TerrainBlocks.SoilDiff d = r.get("realistic natural 0");
		assertEquals(3, d.blocks());
		assertEquals(2, d.columns());
		assertEquals(1, d.outside());
		assertEquals(Map.of("coarse_dirt->granite_scree", 1, "grass_block->granite_scree", 1), d.pairs());
		assertEquals(50, d.firstOutside().get(0).y());
		// A soil block swapped deeper than STEP_SOIL_DEPTH under the top is not a top swap.
		TerrainBlocks.SoilDiff deep = TerrainBlocks.compareSoil(
				file(HEAD, "0 0 -64:Block{minecraft:stone} 90:Block{minecraft:dirt} 91:Block{minecraft:stone} 100:Block{minecraft:air}"),
				file(HEAD, "0 0 -64:Block{minecraft:stone} 90:Block{minecraft:coarse_dirt} 91:Block{minecraft:stone} 100:Block{minecraft:air}"))
				.get("realistic natural 0");
		assertEquals(1, deep.outside());
		assertEquals(99, TerrainBlocks.top("0 0 -64:Block{minecraft:stone} 100:Block{minecraft:air}", 319));
	}

	@Test
	void identicalAreasHaveNoDifferences() throws IOException {
		Map<String, TerrainBlocks.AreaDiff> r = TerrainBlocks.compare(file(HEAD, "0 0 -64:stone"), file(HEAD, "0 0 -64:stone"));
		assertEquals(0, r.get("realistic natural 0").blocks());
		assertEquals("abc", r.get("realistic natural 0").referenceHash());
		assertTrue(r.get("realistic natural 0").withinTolerance());
	}

	@Test
	void theToleranceIsInBlocksPerArea() throws IOException {
		int limit = TerrainBlocks.TERRAIN_TOLERANCE_BLOCKS;
		String top = 319 - limit + 1 + ":air";
		TerrainBlocks.AreaDiff atLimit = TerrainBlocks.compare(file(HEAD, "0 0 -64:stone " + top), file(HEAD, "0 0 -64:stone")).get(
				"realistic natural 0");
		assertEquals(limit, atLimit.blocks());
		assertEquals(1, atLimit.columns());
		assertTrue(atLimit.withinTolerance());
		String over = 319 - limit + ":air";
		assertFalse(TerrainBlocks.compare(file(HEAD, "0 0 -64:stone " + over), file(HEAD, "0 0 -64:stone"))
				.get("realistic natural 0").withinTolerance());
	}

	@Test
	void comparesAreasByTheirKeysAndSkipsTheOnesOfOtherScales() throws IOException {
		String other = TerrainBlocks.header("gameplay natural 0", 1, -64, 319);
		Map<String, TerrainBlocks.AreaDiff> r = TerrainBlocks.compare(file(other, "0 0 -64:stone"),
				file(HEAD, "9 9 -64:air", other, "0 0 -64:stone 0:air"));
		assertEquals(1, r.size());
		assertEquals(320, r.get("gameplay natural 0").blocks());
		// An area the reference does not have gets no entry (the caller reports it, it is not "no differences").
		assertTrue(TerrainBlocks.compare(file(other, "0 0 -64:stone"), file(HEAD, "9 9 -64:air")).isEmpty());
	}

	/** Step PD1 (B3-1 (a)): the known areas of the terrain differences between two mod sets, on made-up numbers. */
	@Test
	void knownTerrainAreasHaveTheirOwnLimitAndNewAreasStillFail() throws IOException {
		String[] names = TerrainBlocks.AREA_NAMES;
		// Every known area is an area of the test (by name, in its scale).
		for (TerrainBlocks.KnownTerrain k : TerrainBlocks.KNOWN_TERRAIN) {
			boolean w1 = k.scale().equals(W1Windows.SCALE);
			assertTrue(List.of(w1 ? W1Windows.NAMES : names).contains(k.area()), k.area());
			assertTrue(w1 || k.scale().equals("realistic") || k.scale().equals("gameplay"), k.scale());
			assertTrue(k.observed() > TerrainBlocks.TERRAIN_TOLERANCE_BLOCKS, k + " is within J1-q anyway");
		}
		int beech = List.of(names).indexOf("lowland_beech");
		int spruce = List.of(names).indexOf("montane_spruce");
		// The cave of DP-128: in both modes of GAMEPLAY the observed 3259 blocks pass, a clearly larger count fails.
		int caveLimit = TerrainBlocks.terrainLimit("gameplay natural " + beech, names);
		assertEquals(caveLimit, TerrainBlocks.terrainLimit("gameplay present_day " + beech, names));
		assertTrue(caveLimit >= 3259 && caveLimit <= 3259 * 13 / 10, "limit " + caveLimit);
		assertTrue(diff(3259).withinTolerance(caveLimit));
		assertFalse(diff(4500).withinTolerance(caveLimit));
		// DP-144: 23 blocks pass in REAL, 50 do not.
		int spruceLimit = TerrainBlocks.terrainLimit("realistic natural " + spruce, names);
		assertTrue(diff(23).withinTolerance(spruceLimit));
		assertFalse(diff(50).withinTolerance(spruceLimit));
		// Step DR0 (DR0-l): the cave under the gray alder area of GAMEPLAY, 16 824 blocks pass, a clearly larger count fails;
		// the gray alder area of REAL keeps the limit of J1-q.
		int alder = List.of(names).indexOf("gray_alder");
		int alderLimit = TerrainBlocks.terrainLimit("gameplay present_day " + alder, names);
		assertEquals(alderLimit, TerrainBlocks.terrainLimit("gameplay natural " + alder, names));
		assertTrue(diff(16_824).withinTolerance(alderLimit));
		assertFalse(diff(16_824 * 13 / 10).withinTolerance(alderLimit));
		assertEquals(TerrainBlocks.TERRAIN_TOLERANCE_BLOCKS, TerrainBlocks.terrainLimit("realistic natural " + alder, names));
		// Batch P1 (DR4a-e): the W1 plains window (index 1 of W1Windows.NAMES) has its own limit, the other W1 windows and
		// the area of "Poland" with the same index keep the limit of J1-q.
		int plains = List.of(W1Windows.NAMES).indexOf("plains");
		int plainsLimit = TerrainBlocks.terrainLimit(W1Windows.key(plains), names);
		assertTrue(diff(10_883).withinTolerance(plainsLimit));
		assertFalse(diff(10_883 * 13 / 10).withinTolerance(plainsLimit));
		assertEquals(TerrainBlocks.TERRAIN_TOLERANCE_BLOCKS, TerrainBlocks.terrainLimit(W1Windows.key(0), names));
		// Batch Q2 (Q2-m): the W1 taiga window with C2ME, 2050 blocks pass, a clearly larger count fails.
		int taigaLimit = TerrainBlocks.terrainLimit(W1Windows.key(List.of(W1Windows.NAMES).indexOf("taiga")), names);
		assertTrue(diff(2050).withinTolerance(taigaLimit));
		assertFalse(diff(2050 * 13 / 10).withinTolerance(taigaLimit));
		assertEquals(TerrainBlocks.TERRAIN_TOLERANCE_BLOCKS, TerrainBlocks.terrainLimit("gameplay natural " + plains, names));
		assertEquals(TerrainBlocks.TERRAIN_TOLERANCE_BLOCKS, TerrainBlocks.terrainLimit(W1Windows.SCALE + " default 9", names));
		// The same names in the other scale, any other area and a key that is not an area keep the limit of J1-q.
		assertEquals(TerrainBlocks.TERRAIN_TOLERANCE_BLOCKS, TerrainBlocks.terrainLimit("realistic natural " + beech, names));
		assertEquals(TerrainBlocks.TERRAIN_TOLERANCE_BLOCKS, TerrainBlocks.terrainLimit("gameplay natural " + spruce, names));
		assertEquals(TerrainBlocks.TERRAIN_TOLERANCE_BLOCKS, TerrainBlocks.terrainLimit("gameplay natural 0", names));
		assertEquals(TerrainBlocks.TERRAIN_TOLERANCE_BLOCKS, TerrainBlocks.terrainLimit("gameplay natural 99", names));
		assertEquals(TerrainBlocks.TERRAIN_TOLERANCE_BLOCKS, TerrainBlocks.terrainLimit("gameplay natural x", names));
		assertFalse(diff(TerrainBlocks.TERRAIN_TOLERANCE_BLOCKS + 1).withinTolerance(TerrainBlocks.terrainLimit("realistic natural 0",
				names)));
		// Counted from the block-by-block files as before: 320 blocks in a new area fail, in the known cave area they pass.
		TerrainBlocks.AreaDiff big = TerrainBlocks.compare(file(HEAD, "0 0 -64:stone"), file(HEAD, "0 0 -64:stone 0:air"))
				.get("realistic natural 0");
		assertFalse(big.withinTolerance(TerrainBlocks.terrainLimit("realistic natural 0", names)));
		assertTrue(big.withinTolerance(caveLimit));
		assertTrue(big.report(caveLimit).contains("(limit " + caveLimit + ")"));
	}

	private static TerrainBlocks.AreaDiff diff(int blocks) {
		return new TerrainBlocks.AreaDiff(blocks, Math.min(blocks, 256), List.of(), "0");
	}

	/** Step PD1 (B3-1 (b)): the decorated columns between two mod sets, the surface window and the whole column. */
	@Test
	void theDecorationLimitHoldsInTheSurfaceWindowOnly() {
		// The window starts 8 blocks under the lowest surface: the ocean floor under water, else the ground.
		assertEquals(92, TerrainBlocks.surfaceWindowBottom(100, 100));
		assertEquals(52, TerrainBlocks.surfaceWindowBottom(63, 60));
		int n = 1000;
		long[] whole = new long[n];
		long[] surface = new long[n];
		long[] wholeOther = whole.clone();
		long[] surfaceOther = surface.clone();
		// 900 columns differ only under the window (sculk, ores, a trial chamber deep down): a report, within the limit.
		for (int i = 0; i < 900; i++) {
			wholeOther[i] = 1;
		}
		TerrainBlocks.DecorationSplit deep = TerrainBlocks.splitDecoration(whole, wholeOther, surface, surfaceOther);
		assertEquals(900, deep.whole());
		assertEquals(0, deep.surface());
		assertEquals(900, deep.belowOnly());
		assertTrue(deep.withinTolerance());
		// Up to the limit of differing columns in the window it passes, one more fails.
		for (int i = 0; i < TerrainBlocks.DECORATED_TOLERANCE_COLUMNS; i++) {
			surfaceOther[950 + i - 40] = 1;
			wholeOther[950 + i - 40] = 1;
		}
		TerrainBlocks.DecorationSplit atLimit = TerrainBlocks.splitDecoration(whole, wholeOther, surface, surfaceOther);
		assertEquals(TerrainBlocks.DECORATED_TOLERANCE_COLUMNS, atLimit.surface());
		assertEquals(900 + TerrainBlocks.DECORATED_TOLERANCE_COLUMNS, atLimit.whole());
		assertTrue(atLimit.withinTolerance());
		surfaceOther[999] = 1;
		wholeOther[999] = 1;
		TerrainBlocks.DecorationSplit over = TerrainBlocks.splitDecoration(whole, wholeOther, surface, surfaceOther);
		assertFalse(over.withinTolerance());
		assertTrue(over.report().contains("only under the window"));
		assertThrows(IllegalArgumentException.class, () -> TerrainBlocks.splitDecoration(whole, new long[n - 1], surface, surfaceOther));
	}

	@Test
	void aReferenceWithOtherColumnsIsAnError() {
		assertThrows(IOException.class, () -> TerrainBlocks.compare(file(HEAD, "0 0 -64:stone", "0 1 -64:stone"),
				file(HEAD, "0 0 -64:stone")));
		assertThrows(IOException.class, () -> TerrainBlocks.compare(file(HEAD, "0 0 -64:stone"),
				file(HEAD, "0 0 -64:stone", "0 1 -64:stone")));
		assertThrows(IllegalArgumentException.class, () -> TerrainBlocks.compare(file(HEAD, "0 0 -64:stone"),
				file(HEAD, "0 1 -64:stone")));
	}
}
