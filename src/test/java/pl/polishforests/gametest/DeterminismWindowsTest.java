package pl.polishforests.gametest;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.condition.EnabledIfSystemProperty;
import pl.polishforests.command.HabitatTargets;
import pl.polishforests.worldgen.chunk.PolandScale;
import pl.polishforests.worldgen.feature.plan.ForestAnchors;
import pl.polishforests.worldgen.habitat.Habitat;
import pl.polishforests.worldgen.habitat.HabitatBiome;
import pl.polishforests.worldgen.habitat.HabitatClassifier;
import pl.polishforests.worldgen.landscape.LandscapeModel;

/**
 * Step DR0 of docs/05-m3-drzewa.md (item 8): the areas of the determinism test ({@link TerrainBlocks#AREAS_REAL},
 * {@link TerrainBlocks#AREAS_GAMEPLAY}) of the forest groups that had none: the dry, the moist and the coastal pine forest
 * (step F4), the Carpathian beech forest (with the fir, step F3) and the gray alder forest (step F6). Each new area holds
 * its forest on at least {@value #MIN_SHARE} of a lattice of 8 blocks in the natural mode (the pine forests of F4 are
 * mosaics in the fresh pine forest; in the present-day mode the share is reported, the moist hollows are often meadows
 * or fields there); every area of a scale keeps {@value #APART} chunks from the others (the full chunks
 * of an area decorate their neighbors 2 chunks out); the new realistic areas lie within {@value #REALISTIC_REACH} blocks of
 * the origin. {@code -PfindDeterminismWindows} searches the corners again around the places of {@link ForestAnchors}
 * and prints them (the nearest corner of a share of at least {@value #FIND_SHARE}, else the best one).
 */
class DeterminismWindowsTest {
	private static final long SEED = 20260927L;
	/** Side of an area (chunks), as {@code DeterminismClientGameTest.SIZE}. */
	private static final int SIZE = 8;
	/** Least natural share of a new area (the moist pine forest of the realistic scale: 19%, a belt of the hollows). */
	private static final double MIN_SHARE = 0.15;
	private static final double FIND_SHARE = 0.60;
	private static final int APART = 5;
	private static final int REALISTIC_REACH = 300_000;
	/** The first new area (index in {@link TerrainBlocks#AREA_NAMES}). */
	static final int FIRST_DR0 = 12;
	/** The forests of the new areas, in the order of their names. */
	static final List<HabitatBiome> FORESTS = List.of(HabitatBiome.DRY_PINE_FOREST, HabitatBiome.MOIST_PINE_FOREST,
			HabitatBiome.COASTAL_PINE_FOREST, HabitatBiome.MONTANE_BEECH_FOREST, HabitatBiome.GRAY_ALDER_FOREST);

	static HabitatTargets.World world(PolandScale scale, HabitatClassifier.Mode mode) {
		LandscapeModel m = new LandscapeModel(SEED, scale.landscape(), 1.0, true);
		return new HabitatTargets.World(m, new HabitatClassifier(SEED, m, mode));
	}

	/** The share of the forest in the area with the north-west corner (x, z), on a lattice of 8 blocks. */
	static double share(HabitatTargets.World w, HabitatBiome forest, int x, int z) {
		int hit = 0;
		int all = 0;
		for (int dx = 4; dx < SIZE * 16; dx += 8) {
			for (int dz = 4; dz < SIZE * 16; dz += 8) {
				hit += Habitat.biome(w.code(x + dx, z + dz)) == forest ? 1 : 0;
				all++;
			}
		}
		return (double) hit / all;
	}

	/** Whether the area at (x, z) keeps {@value #APART} chunks from each of the areas. */
	static boolean apart(int x, int z, List<int[]> areas) {
		for (int[] a : areas) {
			int gapX = Math.max(Math.floorDiv(a[0], 16) - Math.floorDiv(x, 16) - SIZE, Math.floorDiv(x, 16) - Math.floorDiv(a[0], 16) - SIZE);
			int gapZ = Math.max(Math.floorDiv(a[1], 16) - Math.floorDiv(z, 16) - SIZE, Math.floorDiv(z, 16) - Math.floorDiv(a[1], 16) - SIZE);
			if (Math.max(gapX, gapZ) < APART) {
				return false;
			}
		}
		return true;
	}

	@Test
	void areasHaveNamesAndKeepApart() {
		assertEquals(TerrainBlocks.AREA_NAMES.length, TerrainBlocks.AREAS_REAL.length);
		assertEquals(TerrainBlocks.AREA_NAMES.length, TerrainBlocks.AREAS_GAMEPLAY.length);
		assertEquals(FIRST_DR0 + FORESTS.size(), TerrainBlocks.AREA_NAMES.length, "the areas of step DR0 come last");
		for (PolandScale scale : PolandScale.values()) {
			int[][] areas = scale == PolandScale.REALISTIC ? TerrainBlocks.AREAS_REAL : TerrainBlocks.AREAS_GAMEPLAY;
			for (int i = 0; i < areas.length; i++) {
				List<int[]> others = new ArrayList<>();
				for (int j = 0; j < areas.length; j++) {
					if (j != i) {
						others.add(areas[j]);
					}
				}
				// Two old areas of the gameplay scale are closer (bog_woodland 3 chunks from oak_hornbeam, step F4).
				if (i >= FIRST_DR0) {
					assertTrue(apart(areas[i][0], areas[i][1], others), scale + " " + TerrainBlocks.AREA_NAMES[i] + " too close to another area");
				}
			}
		}
	}

	/** DP-283: a misspelled name in {@code -Psites} is found, so that a narrow run never compares fewer areas than ordered. */
	@Test
	void aSiteThatIsNoAreaIsFound() {
		assertEquals(List.of(), TerrainBlocks.unknownAreas(""), "no -Psites: every area");
		assertEquals(List.of(), TerrainBlocks.unknownAreas("oak_hornbeam,river,taiga"), "an area, a name of both sets, a W1 window");
		assertEquals(List.of("oak_hornbem", "Taiga"), TerrainBlocks.unknownAreas("oak_hornbem,plains,Taiga"));
	}

	@Test
	void newAreasHoldTheirForests() {
		StringBuilder report = new StringBuilder();
		List<String> problems = new ArrayList<>();
		for (PolandScale scale : PolandScale.values()) {
			int[][] areas = scale == PolandScale.REALISTIC ? TerrainBlocks.AREAS_REAL : TerrainBlocks.AREAS_GAMEPLAY;
			for (HabitatClassifier.Mode mode : HabitatClassifier.Mode.values()) {
				HabitatTargets.World w = world(scale, mode);
				for (int i = 0; i < FORESTS.size(); i++) {
					int[] a = areas[FIRST_DR0 + i];
					double s = share(w, FORESTS.get(i), a[0], a[1]);
					String line = String.format(Locale.ROOT, "%s %s %s at %d, %d: %.0f%% %s", scale.getSerializedName(), mode, TerrainBlocks.AREA_NAMES[FIRST_DR0 + i],
							a[0], a[1], 100 * s, FORESTS.get(i).id());
					report.append("[windows] ").append(line).append('\n');
					if (s < (mode == HabitatClassifier.Mode.NATURAL ? MIN_SHARE : 0)) {
						problems.add(line);
					}
					if (scale == PolandScale.REALISTIC && Math.max(Math.abs(a[0]), Math.abs(a[1])) > REALISTIC_REACH) {
						problems.add(line + ": farther than " + REALISTIC_REACH + " blocks from the origin");
					}
				}
			}
		}
		System.out.print(report);
		assertTrue(problems.isEmpty(), String.join("\n", problems));
	}

	/** Searches the corners of the new areas around the places of {@link ForestAnchors} (rings of 2 chunks). */
	@Test
	@EnabledIfSystemProperty(named = "polishforests.determinismWindows.find", matches = "true")
	void findWindows() {
		for (PolandScale scale : PolandScale.values()) {
			int[][] old = scale == PolandScale.REALISTIC ? TerrainBlocks.AREAS_REAL : TerrainBlocks.AREAS_GAMEPLAY;
			List<int[]> taken = new ArrayList<>();
			for (int i = 0; i < Math.min(old.length, FIRST_DR0); i++) {
				taken.add(old[i]);
			}
			HabitatTargets.World natural = world(scale, HabitatClassifier.Mode.NATURAL);
			HabitatTargets.World presentDay = world(scale, HabitatClassifier.Mode.PRESENT_DAY);
			for (HabitatBiome forest : FORESTS) {
				ForestAnchors.Anchor anchor = ForestAnchors.of(forest, scale);
				int ax = Math.floorDiv(anchor.x() - SIZE * 8, 16) * 16;
				int az = Math.floorDiv(anchor.z() - SIZE * 8, 16) * 16;
				double best = -1;
				int[] bestAt = null;
				search:
				for (int r = 0; r <= 60; r++) {
					for (int a = -r; a <= r; a++) {
						for (int b = -r; b <= r; b++) {
							if (Math.max(Math.abs(a), Math.abs(b)) != r) {
								continue;
							}
							int x = ax + 32 * a;
							int z = az + 32 * b;
							if (!apart(x, z, taken)) {
								continue;
							}
							// The natural share decides (the moist pine forest of the hollows is often a meadow or a field
							// in the present-day mode); a corner with the forest in both modes wins a tie.
							double s = share(natural, forest, x, z) + 0.001 * share(presentDay, forest, x, z);
							if (s > best) {
								best = s;
								bestAt = new int[] {x, z};
							}
							if (s >= FIND_SHARE) {
								break search;
							}
						}
					}
				}
				taken.add(bestAt);
				System.out.printf(Locale.ROOT, "[windows] %s %s: corner {%d, %d}, %.0f%% natural, %.0f%% present-day%n", scale.getSerializedName(),
						forest.id(), bestAt[0], bestAt[1], 100 * share(natural, forest, bestAt[0], bestAt[1]),
						100 * share(presentDay, forest, bestAt[0], bestAt[1]));
			}
		}
	}
}
