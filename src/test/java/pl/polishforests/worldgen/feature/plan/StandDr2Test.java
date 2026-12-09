package pl.polishforests.worldgen.feature.plan;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertTrue;
import static org.junit.jupiter.api.Assertions.fail;

import java.util.Arrays;
import java.util.EnumMap;
import java.util.HashMap;
import java.util.Locale;
import java.util.Map;
import org.junit.jupiter.api.Test;
import pl.polishforests.worldgen.habitat.Association;
import pl.polishforests.worldgen.habitat.ForestSiteType;
import pl.polishforests.worldgen.habitat.Habitat;
import pl.polishforests.worldgen.habitat.HabitatBiome;
import pl.polishforests.worldgen.habitat.LandCover;
import pl.polishforests.worldgen.habitat.Soil;
import pl.polishforests.worldgen.habitat.Species;
import pl.polishforests.worldgen.habitat.Zone;
import pl.polishforests.worldgen.landscape.Noise;
import pl.polishforests.worldgen.tree.AgeClass;
import pl.polishforests.worldgen.tree.CrownLayer;
import pl.polishforests.worldgen.tree.CrownTerritories;
import pl.polishforests.worldgen.tree.StandComposition;
import pl.polishforests.worldgen.tree.StandMap;
import pl.polishforests.worldgen.tree.StandProfile;

/**
 * Step DR2 of docs/05-m3-drzewa.md, stage 2: the clonal groups of the aspen (the field {@code feature.stand.aspen_clone})
 * and the sessile oak's split of the oaks within its range ({@code SpeciesRamp.sessileOak}). In the plans of the generated
 * palette: the aspen 1-5% of the canopy of the mixed pine and mixed forests, groups of at least 3 stems in at least half
 * of the occurrences; the sessile oak at least a third of the oaks of the mixed pine forest within its range, none outside
 * it; the other forests without either.
 */
class StandDr2Test {
	private static final long SEED = 20260927L;
	private static final GeneratedTreePalette GENERATED = GeneratedTreePalette.load();
	private static final float[] RAMP = {1, 1, 1, 1};
	private static final int CHUNKS = 32;

	private static int code(HabitatBiome biome) {
		return Habitat.pack(biome, Zone.NONE, ForestSiteType.NONE, Association.TYPICAL, LandCover.forBiome(biome),
				Species.FLAG_BEECH | Species.FLAG_FIR | Species.FLAG_HORNBEAM, Soil.forBiome(biome, Zone.NONE));
	}

	/** The plan of a square of chunks of one forest (mature stands), packed trees by chunk. */
	private static int[][] plan(HabitatBiome forest, boolean natural, TreeStandPlan.RangeField sessile) {
		StandMap map = SimulatedStands.stand(StandProfile.of(forest, Association.TYPICAL), AgeClass.MATURE, natural,
				StandComposition.BASIC);
		TreeStandPlan.Stand stand = new TreeStandPlan.Stand(RAMP, new Noise(SEED).derive("feature.tree_stand.gaps"), 1, map,
				new CrownTerritories(SEED, map)).withSessileOakRange(sessile);
		int[] codes = new int[256];
		Arrays.fill(codes, code(forest));
		int[][] out = new int[CHUNKS * CHUNKS][];
		for (int a = 0; a < CHUNKS; a++) {
			for (int b = 0; b < CHUNKS; b++) {
				out[a * CHUNKS + b] = TreeStandPlan.of(codes, new int[256], GENERATED.palette, SEED, a, b, stand);
			}
		}
		return out;
	}

	private static EnumMap<Species, Integer> count(int[][] plan, CrownLayer layer) {
		EnumMap<Species, Integer> n = new EnumMap<>(Species.class);
		for (int[] chunk : plan) {
			for (int p : chunk) {
				if (layer == null || TreeStandPlan.layer(p) == layer) {
					n.merge(GENERATED.species.get(TreeStandPlan.tree(p)), 1, Integer::sum);
				}
			}
		}
		return n;
	}

	private static double share(EnumMap<Species, Integer> n, Species s) {
		int all = n.values().stream().mapToInt(Integer::intValue).sum();
		assertTrue(all > 1000, "trees " + all);
		return n.getOrDefault(s, 0) / (double) all;
	}

	/** The groups cover about their share of the area; a pure function of the seed and the column; disks of 4-8 blocks. */
	@Test
	void clonalGroupsCoverTheirShare() {
		for (double share : new double[] {0.02, 0.04}) {
			int in = 0;
			int all = 0;
			Map<Long, int[]> extent = new HashMap<>();
			for (int x = 0; x < 4096; x += 2) {
				for (int z = 0; z < 4096; z += 2) {
					long g = TreeStandPlan.cloneOf(SEED, x, z, share);
					all++;
					if (g != TreeStandPlan.NO_CLONE) {
						in++;
						assertEquals(g, TreeStandPlan.cloneOf(SEED, x, z, share), "pure");
						int[] e = extent.computeIfAbsent(g, k -> new int[] {Integer.MAX_VALUE, Integer.MIN_VALUE});
						e[0] = Math.min(e[0], x);
						e[1] = Math.max(e[1], x);
					}
				}
			}
			double got = in / (double) all;
			System.out.printf(Locale.ROOT, "[clones] share %.2f: area %.2f%%, %d groups%n", share, 100 * got, extent.size());
			assertEquals(share, got, share * 0.2, "area of the groups at share " + share);
			for (int[] e : extent.values()) {
				assertTrue(e[1] - e[0] <= 2 * TreeStandPlan.CLONE_RADIUS_MAX + 2, "group wider than its disk: " + (e[1] - e[0]));
			}
		}
		assertEquals(TreeStandPlan.NO_CLONE, TreeStandPlan.cloneOf(SEED, 100, 100, 0));
	}

	/**
	 * The aspen in the plans: 1-5% of the canopy of the natural mixed pine and mixed forests, less in the managed ones,
	 * every one in a group, groups of at least 3 stems (canopy and young trees of the gaps) in at least half of the
	 * occurrences [S]; none in the fresh pine forest and the alder carr (palettes without groups).
	 */
	/** The generated palette is written by datagen; without the DR2 fields these tests cannot say anything. */
	private static void requireGeneratedDr2(HabitatBiome forest, boolean clones) {
		TreeStandPlan.Layers layers = GENERATED.palette.rules().get(GENERATED.palette.ruleFor(code(forest))).layers();
		if (clones ? layers.clones() == null : layers.split() == null) {
			fail("src/main/generated has no DR2 " + (clones ? "clones" : "split") + " for " + forest
					+ ": regenerate it (runDatagen, after deleting src/main/generated/.cache)");
		}
	}

	@Test
	void aspenGrowsInClonalGroups() {
		StringBuilder report = new StringBuilder();
		for (HabitatBiome forest : new HabitatBiome[] {HabitatBiome.MIXED_PINE_FOREST, HabitatBiome.MIXED_FOREST,
				HabitatBiome.OAK_HORNBEAM_FOREST}) {
			for (boolean natural : new boolean[] {true, false}) {
				requireGeneratedDr2(forest, true);
				int[][] plan = plan(forest, natural, null);
				double canopy = share(count(plan, CrownLayer.CANOPY), Species.ASPEN);
				// The stems of each group by its key (the groups whose disk reaches the edge of the square left out).
				Map<Long, Integer> stems = new HashMap<>();
				// The share of the groups in the palette (ModVegetation: 2% and 4%, the oak-hornbeam forest 1% and 3%).
				TreeStandPlan.Clones clones = GENERATED.palette.rules().get(GENERATED.palette.ruleFor(code(forest))).layers().clones();
				double groups = natural ? clones.natural() : clones.managed();
				for (int a = 0; a < CHUNKS; a++) {
					for (int b = 0; b < CHUNKS; b++) {
						for (int p : plan[a * CHUNKS + b]) {
							if (GENERATED.species.get(TreeStandPlan.tree(p)) != Species.ASPEN) {
								continue;
							}
							int column = TreeStandPlan.column(p);
							int x = a * 16 + (column >> 4);
							int z = b * 16 + (column & 15);
							long g = TreeStandPlan.cloneOf(SEED, x, z, groups);
							assertTrue(g != TreeStandPlan.NO_CLONE, "an aspen outside every group at " + x + " " + z);
							int cx = (int) (g >> 32);
							int cz = (int) g;
							int cells = CHUNKS * 16 / TreeStandPlan.CLONE_CELL;
							if (cx >= 1 && cx < cells - 1 && cz >= 1 && cz < cells - 1) {
								stems.merge(g, 1, Integer::sum);
							}
						}
					}
				}
				long three = stems.values().stream().filter(v -> v >= 3).count();
				double mean = stems.values().stream().mapToInt(Integer::intValue).average().orElse(0);
				report.append(String.format(Locale.ROOT, "%s %s: aspen %.1f%% of a1, %d groups, %.0f%% with 3+ stems, %.1f stems each%n",
						forest.id(), natural ? "natural" : "managed", 100 * canopy, stems.size(),
						100.0 * three / Math.max(1, stems.size()), mean));
				assertTrue(stems.size() >= 10, forest + " groups " + stems.size());
				assertTrue(three >= 0.5 * stems.size(), forest + " natural=" + natural + ": groups of 3+ stems " + three + " of " + stems.size());
				if (forest != HabitatBiome.OAK_HORNBEAM_FOREST) {
					assertTrue(canopy >= (natural ? 0.01 : 0.005) && canopy <= 0.05, forest + " natural=" + natural + ": aspen of a1 " + canopy);
				} else {
					assertTrue(canopy > 0 && canopy <= 0.05, forest + " natural=" + natural + ": aspen of a1 " + canopy);
				}
			}
		}
		for (HabitatBiome forest : new HabitatBiome[] {HabitatBiome.FRESH_PINE_FOREST, HabitatBiome.ALDER_CARR,
				HabitatBiome.LOWLAND_BEECH_FOREST}) {
			int[][] plan = plan(forest, true, (x, z) -> 1);
			assertEquals(0, count(plan, null).getOrDefault(Species.ASPEN, 0), forest + ": no aspen");
		}
		System.out.print(report);
	}

	/**
	 * The sessile oak: within its range at least a third of the oaks of the mixed pine forest's canopy (both stands), and of
	 * its younger layers; none outside the range or without the range field; in the mixed, oak-hornbeam and beech forests
	 * a share of the oaks; none in the forests without the split.
	 */
	@Test
	void sessileOakSplitsTheOaksWithinItsRange() {
		StringBuilder report = new StringBuilder();
		for (HabitatBiome forest : new HabitatBiome[] {HabitatBiome.MIXED_PINE_FOREST, HabitatBiome.MIXED_FOREST,
				HabitatBiome.OAK_HORNBEAM_FOREST, HabitatBiome.LOWLAND_BEECH_FOREST}) {
			requireGeneratedDr2(forest, false);
			for (boolean natural : new boolean[] {true, false}) {
				EnumMap<Species, Integer> in = count(plan(forest, natural, (x, z) -> 1), null);
				EnumMap<Species, Integer> out = count(plan(forest, natural, (x, z) -> 0), null);
				EnumMap<Species, Integer> none = count(plan(forest, natural, null), null);
				int oaks = in.getOrDefault(Species.OAK, 0) + in.getOrDefault(Species.SESSILE_OAK, 0);
				double of = in.getOrDefault(Species.SESSILE_OAK, 0) / (double) Math.max(1, oaks);
				report.append(String.format(Locale.ROOT, "%s %s: sessile oak %.0f%% of %d oaks within the range%n", forest.id(),
						natural ? "natural" : "managed", 100 * of, oaks));
				assertTrue(oaks > 50, forest + " oaks " + oaks);
				assertEquals(0, out.getOrDefault(Species.SESSILE_OAK, 0), forest + ": no sessile oak outside its range");
				assertEquals(0, none.getOrDefault(Species.SESSILE_OAK, 0), forest + ": no sessile oak without the range field");
				// The split changes the species of a tree, never whether it grows.
				assertEquals(out.values().stream().mapToInt(Integer::intValue).sum(), in.values().stream().mapToInt(Integer::intValue).sum(),
						forest + ": as many trees within the range as outside it");
				assertEquals(out.getOrDefault(Species.OAK, 0), oaks, forest + ": the oaks of both species where the oaks were");
				if (forest == HabitatBiome.MIXED_PINE_FOREST) {
					assertTrue(of >= 1.0 / 3, forest + ": sessile oak " + of + " of the oaks (at least a third)");
				}
				assertTrue(of > 0.25 && of < 0.95, forest + ": sessile oak " + of + " of the oaks");
			}
		}
		for (HabitatBiome forest : new HabitatBiome[] {HabitatBiome.FRESH_PINE_FOREST, HabitatBiome.ELM_ASH_FOREST}) {
			assertEquals(0, count(plan(forest, true, (x, z) -> 1), null).getOrDefault(Species.SESSILE_OAK, 0), forest + ": no split");
		}
		System.out.print(report);
	}

	/** The range field by column: the O and P part times the H part of each column; the O and P part alone in W1. */
	@Test
	void sessileOakRangeField() {
		short[] top = new short[256];
		for (int i = 0; i < 256; i++) {
			top[i] = (short) (400 + i * 2);
		}
		TreeStandPlan.RangeField f = SpeciesRamp.sessileOakField(0.5, top, y -> y, 32, -16);
		assertEquals(0.5 * SpeciesRamp.sessileOakHeight(400), f.at(32, -16), 1e-12);
		assertEquals(0.5, f.at(32, -16), 1e-12, "below 550 m the full O and P part");
		assertEquals(0, f.at(47, -1), 1e-12, "above 650 m none");
		assertEquals(0, f.at(31, -16));
		TreeStandPlan.RangeField w1 = SpeciesRamp.sessileOakField(0.7, top, null, 0, 0);
		assertEquals(0.7, w1.at(15, 15), 1e-12);
		assertEquals(0, SpeciesRamp.sessileOakField(0, top, y -> y, 0, 0).at(3, 3));
		// O ≥ 0.35 or P ≥ 0.40, ramped over 0.10 and shifted by ±0.05.
		assertEquals(0, SpeciesRamp.sessileOak(0.25, 0.2, 0), 1e-12);
		assertEquals(1, SpeciesRamp.sessileOak(0.45, 0.2, 0), 1e-12);
		assertEquals(1, SpeciesRamp.sessileOak(0.2, 0.55, 0), 1e-12);
		assertTrue(SpeciesRamp.sessileOak(0.40, 0.2, 0) > 0.3 && SpeciesRamp.sessileOak(0.40, 0.2, 0) < 0.7);
	}
}
