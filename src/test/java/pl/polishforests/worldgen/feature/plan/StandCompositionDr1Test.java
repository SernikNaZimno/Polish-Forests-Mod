package pl.polishforests.worldgen.feature.plan;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertTrue;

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
import pl.polishforests.worldgen.tree.ForestStandMap;
import pl.polishforests.worldgen.tree.StandComposition;
import pl.polishforests.worldgen.tree.StandMap;
import pl.polishforests.worldgen.tree.StandProfile;

/**
 * Step DR1 of docs/05-m3-drzewa.md: the composition types of the managed stands (M3-12) and the larch admixture (M3-11).
 * The bands of the types, their shares by stand within ±2 p.p. of {@link StandComposition#share}, no present-day type in
 * the natural mode, no planted spruce within the spruce range, one type per stand, the natural stands basic; in the plan,
 * the larch of the managed canopy at its share, none in a natural stand outside the larch range, and the birch canopy of a
 * birch stand.
 */
class StandCompositionDr1Test {
	private static final long SEED = 20260927L;
	private static final GeneratedTreePalette GENERATED = GeneratedTreePalette.load();
	private static final float[] RAMP = {1, 1, 1, 1};

	private static int code(HabitatBiome biome, int flags) {
		return Habitat.pack(biome, Zone.NONE, ForestSiteType.NONE, Association.TYPICAL, LandCover.forBiome(biome), flags,
				Soil.forBiome(biome, Zone.NONE));
	}

	@Test
	void bandsFollowTheSharesTheModeAndTheSpruceRange() {
		HabitatBiome mixed = HabitatBiome.MIXED_FOREST;
		assertEquals(StandComposition.BIRCH, StandComposition.of(0.05, mixed, false, false));
		assertEquals(StandComposition.PINE_PLANTED, StandComposition.of(0.20, mixed, true, false));
		assertEquals(StandComposition.BASIC, StandComposition.of(0.20, mixed, false, false));
		assertEquals(StandComposition.SPRUCE_PLANTED, StandComposition.of(0.38, mixed, true, false));
		assertEquals(StandComposition.BASIC, StandComposition.of(0.38, mixed, true, true));
		assertEquals(StandComposition.BASIC, StandComposition.of(0.38, mixed, false, false));
		assertEquals(StandComposition.BASIC, StandComposition.of(0.50, mixed, true, false));
		assertEquals(StandComposition.PINE_PLANTED, StandComposition.of(0.10, HabitatBiome.OAK_HORNBEAM_FOREST, true, false));
		assertEquals(StandComposition.BASIC, StandComposition.of(0.30, HabitatBiome.OAK_HORNBEAM_FOREST, true, false));
		assertEquals(StandComposition.BIRCH, StandComposition.of(0.05, HabitatBiome.FRESH_PINE_FOREST, true, true));
		assertFalse(StandComposition.any(HabitatBiome.UPLAND_FIR_FOREST));
		assertFalse(StandComposition.any(null));
		// The shares of the types over uniform draws are the table's, and a birch stand does not depend on the mode.
		for (HabitatBiome b : HabitatBiome.values()) {
			for (boolean pd : new boolean[] {false, true}) {
				EnumMap<StandComposition, Integer> n = new EnumMap<>(StandComposition.class);
				int steps = 10_000;
				for (int i = 0; i < steps; i++) {
					n.merge(StandComposition.of((i + 0.5) / steps, b, pd, false), 1, Integer::sum);
				}
				for (StandComposition c : StandComposition.values()) {
					if (c == StandComposition.BASIC) {
						continue;
					}
					double want = c.presentDayOnly() && !pd ? 0 : StandComposition.share(b, c);
					assertEquals(want, n.getOrDefault(c, 0) / (double) steps, 1e-3, b + " " + c + " pd=" + pd);
				}
			}
		}
		assertEquals(StandComposition.BIRCH, StandComposition.byId("BIRCH"));
		assertEquals(null, StandComposition.byId("oak"));
	}

	/** The census by stand: one type per stand, the shares ±2 p.p., the natural stands and the natural mode. */
	@Test
	void sharesByStandInBothModes() {
		StringBuilder report = new StringBuilder();
		for (HabitatBiome forest : new HabitatBiome[] {HabitatBiome.MIXED_FOREST, HabitatBiome.MIXED_PINE_FOREST,
				HabitatBiome.OAK_HORNBEAM_FOREST, HabitatBiome.FRESH_PINE_FOREST}) {
			for (boolean pd : new boolean[] {false, true}) {
				ForestStandMap map = new ForestStandMap(SEED, 1, 0.85).withPresentDay(pd);
				assertEquals(pd, map.presentDay());
				int code = code(forest, 0);
				int spruce = code(forest, Species.FLAG_SPRUCE);
				Map<Long, StandComposition> byStand = new HashMap<>();
				EnumMap<StandComposition, Integer> n = new EnumMap<>(StandComposition.class);
				int managed = 0;
				for (int x = -20_000; x < 20_000; x += 24) {
					for (int z = -20_000; z < 20_000; z += 24) {
						ForestStandMap.Stand s = map.stand(x, z);
						StandComposition c = map.composition(x, z, code);
						if (s.natural()) {
							assertEquals(StandComposition.BASIC, c, "natural stand at " + x + " " + z);
							continue;
						}
						if (c == StandComposition.SPRUCE_PLANTED || map.composition(x, z, spruce) == StandComposition.SPRUCE_PLANTED) {
							assertEquals(StandComposition.BASIC, map.composition(x, z, spruce), "planted spruce in its range");
						}
						long key = (long) s.siteX() << 32 | s.siteZ() & 0xFFFF_FFFFL;
						StandComposition was = byStand.putIfAbsent(key, c);
						if (was == null) {
							managed++;
							n.merge(c, 1, Integer::sum);
						} else {
							assertEquals(was, c, "two types in one stand at " + x + " " + z);
						}
					}
				}
				assertTrue(managed > 2_000, forest + ": managed stands " + managed);
				report.append(String.format(Locale.ROOT, "[composition] %s %s: %d managed stands", forest.id(), pd ? "present_day" : "natural",
						managed));
				for (StandComposition c : StandComposition.values()) {
					if (c == StandComposition.BASIC) {
						continue;
					}
					double got = n.getOrDefault(c, 0) / (double) managed;
					double want = c.presentDayOnly() && !pd ? 0 : StandComposition.share(forest, c);
					report.append(String.format(Locale.ROOT, ", %s %.1f%% (want %.1f%%)", c.id(), 100 * got, 100 * want));
					if (want == 0) {
						assertEquals(0, n.getOrDefault(c, 0), forest + " " + c + " pd=" + pd);
					} else {
						assertEquals(want, got, 0.02, forest + " " + c + " pd=" + pd);
					}
				}
				report.append('\n');
			}
		}
		System.out.print(report);
	}

	/** Canopy trees of a plan of a square of chunks by species. */
	private static EnumMap<Species, Integer> canopy(HabitatBiome forest, boolean natural, StandComposition composition,
			TreeStandPlan.RangeField larch, int chunks) {
		int code = code(forest, Species.FLAG_BEECH | Species.FLAG_FIR | Species.FLAG_HORNBEAM);
		StandMap map = SimulatedStands.stand(StandProfile.of(forest, Association.TYPICAL), AgeClass.MATURE, natural, composition);
		TreeStandPlan.Stand stand = new TreeStandPlan.Stand(RAMP, new Noise(SEED).derive("feature.tree_stand.gaps"), 1, map,
				new CrownTerritories(SEED, map)).withLarchRange(larch);
		int[] codes = new int[256];
		Arrays.fill(codes, code);
		EnumMap<Species, Integer> n = new EnumMap<>(Species.class);
		for (int a = 0; a < chunks; a++) {
			for (int b = 0; b < chunks; b++) {
				for (int p : TreeStandPlan.of(codes, new int[256], GENERATED.palette, SEED, a, b, stand)) {
					int t = TreeStandPlan.tree(p);
					if (t < 0 || TreeStandPlan.layer(p) != CrownLayer.CANOPY) {
						continue;
					}
					n.merge(GENERATED.species.get(t), 1, Integer::sum);
				}
			}
		}
		return n;
	}

	private static double share(EnumMap<Species, Integer> n, Species s) {
		int all = n.values().stream().mapToInt(Integer::intValue).sum();
		assertTrue(all > 500, "canopy trees " + all);
		return n.getOrDefault(s, 0) / (double) all;
	}

	@Test
	void larchAdmixtureAndBirchCanopyInThePlan() {
		HabitatBiome mixed = HabitatBiome.MIXED_FOREST;
		// The admixture draw of the simulated stands is 0.5: the share times 0.75.
		double managed = share(canopy(mixed, false, StandComposition.BASIC, null, 24), Species.LARCH);
		double outside = share(canopy(mixed, true, StandComposition.BASIC, (x, z) -> 0, 24), Species.LARCH);
		double unset = share(canopy(mixed, true, StandComposition.BASIC, null, 24), Species.LARCH);
		double inside = share(canopy(mixed, true, StandComposition.BASIC, (x, z) -> 1, 24), Species.LARCH);
		double birch = share(canopy(mixed, false, StandComposition.BIRCH, null, 24), Species.BIRCH);
		double birchLarch = share(canopy(mixed, false, StandComposition.BIRCH, null, 24), Species.LARCH);
		System.out.printf(Locale.ROOT, "[larch] mixed forest canopy: managed %.1f%%, natural outside the range %.1f%%, within it %.1f%%;"
				+ " birch stand: birch %.1f%%, larch %.1f%%%n", 100 * managed, 100 * outside, 100 * inside, 100 * birch, 100 * birchLarch);
		assertEquals(0.20 * 0.75, managed, 0.04, "larch of the managed canopy");
		assertEquals(0, outside, "larch of a natural stand outside the larch range");
		assertEquals(0, unset, "larch of a natural stand without the range field (W1)");
		assertEquals(0.15 * 0.75, inside, 0.04, "larch of a natural stand within the larch range");
		assertTrue(birch >= 0.5 && birch <= 0.8, "birch of a birch stand's canopy " + birch);
		assertEquals(0, birchLarch, "no admixture in a composition stand");
	}

	/** The range field of a chunk: the O and P part times the H part of each column, 0 outside the chunk. */
	@Test
	void larchFieldByColumn() {
		short[] top = new short[256];
		for (int i = 0; i < 256; i++) {
			top[i] = (short) (200 + i * 2);
		}
		TreeStandPlan.RangeField f = SpeciesRamp.larchField(0.5, top, y -> y, 32, -16);
		assertEquals(0.5 * SpeciesRamp.larchHeight(200), f.at(32, -16), 1e-12);
		assertEquals(0.5 * SpeciesRamp.larchHeight(200 + 255 * 2), f.at(47, -1), 1e-12);
		assertEquals(0, f.at(31, -16));
		assertEquals(0, f.at(48, -16));
		assertEquals(0, SpeciesRamp.larchField(0, top, y -> y, 32, -16).at(40, -10));
	}
}
