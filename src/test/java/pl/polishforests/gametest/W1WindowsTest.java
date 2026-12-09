package pl.polishforests.gametest;

import static org.junit.jupiter.api.Assertions.assertArrayEquals;
import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertNotNull;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Set;
import org.junit.jupiter.api.Test;
import pl.polishforests.worldgen.habitat.HabitatBiome;
import pl.polishforests.worldgen.vanilla.VanillaForests;

/**
 * Step DR4a of docs/06-wersja-1-0.md (DP-208): the windows of W1 in the determinism test ({@link W1Windows}) without the
 * game: the table of the windows against the table of W1 ({@link VanillaForests}), the centering and the spacing of the
 * windows with a fake biome search, and the keys that keep them apart from the areas of "Poland".
 */
class W1WindowsTest {
	private static final int SIZE = 8;
	/** A spawn far from every window of the fake searches (the spawn rule is tested on its own). */
	private static final int FAR = 1_000_000;

	@Test
	void tableOfTheWindows() {
		assertEquals(W1Windows.NAMES.length, W1Windows.BIOMES.size());
		assertEquals(W1Windows.NAMES.length, W1Windows.ORIGINS.length);
		assertEquals(W1Windows.NAMES.length, new HashSet<>(List.of(W1Windows.NAMES)).size(), "names are unique");
		// The forest edge window: a vanilla forest that W1 replaces by the oak-hornbeam forest of the mod.
		for (String path : W1Windows.BIOMES.get(0)) {
			assertEquals(HabitatBiome.OAK_HORNBEAM_FOREST, VanillaForests.replacement(path), path);
		}
		// The other windows: vanilla biomes whose decoration DR4-lite changes (zone W of the windows).
		for (int w = 1; w < W1Windows.NAMES.length; w++) {
			for (String path : W1Windows.BIOMES.get(w)) {
				assertTrue(W1Windows.CHANGED.contains(path) || VanillaForests.replacement(path) != null, path);
			}
		}
	}

	@Test
	void keysAreNotOnesOfPoland() {
		for (int w = 0; w < W1Windows.NAMES.length; w++) {
			String key = W1Windows.key(w);
			assertEquals(3, key.split(" ").length, key);
			assertTrue(W1Windows.isW1(key), key);
			// No known terrain of the areas of "Poland" applies to a W1 window: only an entry of the scale w1 under the
			// window's own name (batch P1, DR4a-e: the plains window with C2ME).
			TerrainBlocks.KnownTerrain known = TerrainBlocks.known(key, TerrainBlocks.AREA_NAMES);
			if (known != null) {
				assertEquals(W1Windows.SCALE, known.scale(), key);
				assertEquals(W1Windows.NAMES[w], known.area(), key);
			}
		}
		for (String scale : List.of("realistic", "gameplay")) {
			for (String mode : List.of("natural", "present_day")) {
				assertTrue(!W1Windows.isW1(scale + " " + mode + " 0"), scale);
			}
		}
	}

	@Test
	void windowIsCenteredOnTheChunkOfTheHit() {
		assertArrayEquals(new int[] {-64, -64}, W1Windows.corner(new int[] {0, 0}, SIZE));
		assertArrayEquals(new int[] {-64, -64}, W1Windows.corner(new int[] {15, 15}, SIZE));
		assertArrayEquals(new int[] {-80, 48}, W1Windows.corner(new int[] {-1, 112}, SIZE));
		int[] c = W1Windows.corner(new int[] {1_234, -5_678}, SIZE);
		assertEquals(0, Math.floorMod(c[0], 16));
		assertEquals(0, Math.floorMod(c[1], 16));
		assertTrue(1_234 >= c[0] && 1_234 < c[0] + SIZE * 16);
		assertTrue(-5_678 >= c[1] && -5_678 < c[1] + SIZE * 16);
	}

	@Test
	void retryOriginsMoveAway() {
		Set<String> seen = new HashSet<>();
		for (int t = 0; t < W1Windows.TRIES; t++) {
			int[] o = W1Windows.origin(1, t);
			assertTrue(seen.add(o[0] + "," + o[1]), "try " + t + " repeats an origin");
		}
		assertArrayEquals(W1Windows.ORIGINS[2], W1Windows.origin(2, 0));
		assertArrayEquals(new int[] {W1Windows.ORIGINS[0][0] + W1Windows.RETRY_SHIFT, W1Windows.ORIGINS[0][1]},
				W1Windows.origin(0, 1));
		assertArrayEquals(new int[] {W1Windows.ORIGINS[0][0], W1Windows.ORIGINS[0][1] - 2 * W1Windows.RETRY_SHIFT},
				W1Windows.origin(0, 8));
	}

	/**
	 * From the first origin of each window every biome lies at the same place (the worst case), from any other origin at the
	 * origin: the windows still keep apart, the later ones found from moved origins.
	 */
	@Test
	void windowsKeepApartWhenTheSearchesMeet() {
		List<int[]> origins = new ArrayList<>();
		Set<Set<String>> first = new HashSet<>();
		int[][] corners = W1Windows.corners((x, z, biomes) -> {
			origins.add(new int[] {x, z});
			return first.add(biomes) ? new int[] {0, 0} : new int[] {x, z};
		}, SIZE, FAR, FAR);
		assertEquals(W1Windows.NAMES.length, corners.length);
		for (int a = 0; a < corners.length; a++) {
			List<int[]> others = new ArrayList<>();
			for (int b = 0; b < corners.length; b++) {
				if (b != a) {
					others.add(corners[b]);
				}
			}
			assertTrue(W1Windows.apart(corners[a], others, SIZE), "window " + W1Windows.NAMES[a] + " meets another");
		}
		assertArrayEquals(new int[] {-64, -64}, corners[0]);
		assertEquals(2 * W1Windows.NAMES.length - 1, origins.size(), "one retry for each window after the first");
		// Deterministic: the same searches give the same corners.
		Set<Set<String>> firstAgain = new HashSet<>();
		int[][] again = W1Windows.corners((x, z, biomes) -> firstAgain.add(biomes) ? new int[] {0, 0} : new int[] {x, z}, SIZE, FAR, FAR);
		for (int a = 0; a < corners.length; a++) {
			assertArrayEquals(corners[a], again[a]);
		}
	}

	@Test
	void eachWindowSearchesItsOwnBiomes() {
		List<Set<String>> asked = new ArrayList<>();
		W1Windows.corners((x, z, biomes) -> {
			asked.add(biomes);
			return new int[] {x, z};
		}, SIZE, FAR, FAR);
		assertEquals(W1Windows.BIOMES, asked, "one search per window when the first origins are apart");
	}

	@Test
	void missingBiomeFailsWithTheWindowName() {
		AssertionError e = assertThrows(AssertionError.class, () -> W1Windows.corners((x, z, biomes) ->
				biomes.contains("meadow") ? null : new int[] {x, z}, SIZE, FAR, FAR));
		assertNotNull(e.getMessage());
		assertTrue(e.getMessage().contains("meadow"), e.getMessage());
	}

	/**
	 * Batch P1: the vanilla forest holds the origin next to the spawn (as with the seed of the determinism test, where the
	 * first window lay at -64, -64 and its chunks were decorated while the world loaded): the window is searched again from
	 * a moved origin and keeps {@value W1Windows#SPAWN_APART} chunks from the spawn chunk.
	 */
	@Test
	void windowsKeepClearOfTheSpawn() {
		int[][] corners = W1Windows.corners((x, z, biomes) -> new int[] {x, z}, SIZE, 8, -8);
		for (int[] c : corners) {
			assertTrue(W1Windows.clearOfSpawn(c, SIZE, 8, -8), c[0] + " " + c[1]);
		}
		assertArrayEquals(new int[] {W1Windows.RETRY_SHIFT - SIZE / 2 * 16, -SIZE / 2 * 16}, corners[0],
				"the forest window is searched again from the origin moved east");
		assertArrayEquals(corners[1], W1Windows.corners((x, z, biomes) -> new int[] {x, z}, SIZE, FAR, FAR)[1],
				"windows far from the spawn do not move");
	}

	@Test
	void clearOfSpawnMeasuresTheGapInChunks() {
		int n = W1Windows.SPAWN_APART;
		assertTrue(!W1Windows.clearOfSpawn(new int[] {-64, -64}, SIZE, 0, 0));
		assertTrue(W1Windows.clearOfSpawn(new int[] {(n + 1) * 16, 0}, SIZE, 0, 0));
		assertTrue(!W1Windows.clearOfSpawn(new int[] {n * 16, 0}, SIZE, 0, 0));
		assertTrue(W1Windows.clearOfSpawn(new int[] {-(n + SIZE) * 16, 0}, SIZE, 0, 0));
		assertTrue(!W1Windows.clearOfSpawn(new int[] {-(n + SIZE - 1) * 16, 0}, SIZE, 0, 0));
		assertTrue(W1Windows.clearOfSpawn(new int[] {0, 0}, SIZE, FAR, FAR));
	}

	@Test
	void apartMeasuresTheGapInChunks() {
		List<int[]> one = List.of(new int[] {0, 0});
		assertTrue(!W1Windows.apart(new int[] {(SIZE + W1Windows.APART - 1) * 16, 0}, one, SIZE));
		assertTrue(W1Windows.apart(new int[] {(SIZE + W1Windows.APART) * 16, 0}, one, SIZE));
		assertTrue(W1Windows.apart(new int[] {0, -(SIZE + W1Windows.APART) * 16}, one, SIZE));
		assertTrue(!W1Windows.apart(new int[] {0, 0}, one, SIZE));
	}
}
