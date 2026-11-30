package pl.polishforests.worldgen.tree;

import static org.junit.jupiter.api.Assertions.assertEquals;

import java.util.EnumMap;
import java.util.Locale;
import java.util.Map;
import org.junit.jupiter.api.Test;
import pl.polishforests.worldgen.chunk.PolandScale;
import pl.polishforests.worldgen.feature.plan.ForestBlend;
import pl.polishforests.worldgen.habitat.Habitat;
import pl.polishforests.worldgen.habitat.HabitatBiome;
import pl.polishforests.worldgen.habitat.HabitatClassifier;
import pl.polishforests.worldgen.landscape.LandscapeModel;

/**
 * Step DR0 of docs/05-m3-drzewa.md (§6.3 "spis struktury"): the structure of the stand map without the game, on an area
 * of about 50 × 50 km of each scale (seed 20260927, the managed share of the presets, D9 85%): the shares of the natural
 * and the managed stands and of the age classes of each, against the profile ({@link StandProfile#DEFAULT}: natural 15%,
 * managed ages 20/58/22%, natural ages 10/35/55%, V9-b) within ±2 percentage points. The stand map does not depend on the
 * vegetation mode (the mode changes the habitats, not the stands), so one census per scale holds for both modes; from
 * step DR1 the composition types of the stands are added here by mode. A second census reads the stands of the forest
 * columns of the world (the stand profiles of the world's blend, as in the game) and reports them by forest.
 */
class StandStructureCensusTest {
	private static final long SEED = 20260927L;
	private static final double MANAGED_SHARE = 0.85;
	/** Side of the area (blocks) and the step of its lattice. */
	private static final int SIDE = 50_000;
	private static final int STEP = 50;
	private static final double TOLERANCE = 0.02;

	@Test
	void standMapHoldsTheSharesOfTheProfile() {
		for (PolandScale scale : PolandScale.values()) {
			ForestStandMap map = new ForestStandMap(SEED, scale.landscape().local(), MANAGED_SHARE);
			long[] managed = new long[AgeClass.values().length];
			long[] natural = new long[AgeClass.values().length];
			long all = 0;
			for (int x = -SIDE / 2; x < SIDE / 2; x += STEP) {
				for (int z = -SIDE / 2; z < SIDE / 2; z += STEP) {
					ForestStandMap.Stand s = map.stand(x, z);
					(s.natural() ? natural : managed)[s.age().ordinal()]++;
					all++;
				}
			}
			long nat = java.util.Arrays.stream(natural).sum();
			long man = all - nat;
			System.out.printf(Locale.ROOT, "[structure] %s: natural %.1f%% (managed %.1f%%); managed ages %s; natural ages %s%n",
					scale.getSerializedName(), 100.0 * nat / all, 100.0 * man / all, shares(managed, man), shares(natural, nat));
			assertEquals(1 - MANAGED_SHARE, (double) nat / all, TOLERANCE, scale + ": share of the natural stands (D9)");
			for (AgeClass age : AgeClass.values()) {
				int a = age.ordinal();
				if (a < StandProfile.DEFAULT.managedAges().length) {
					assertEquals(StandProfile.DEFAULT.managedAges()[a], (double) managed[a] / man, TOLERANCE, scale + ": managed " + age);
					assertEquals(StandProfile.DEFAULT.naturalAges()[a], (double) natural[a] / nat, TOLERANCE, scale + ": natural " + age);
				}
			}
		}
	}

	/**
	 * The stands of the forest columns of the world (the profiles by forest of the world's blend; the Tatra park natural),
	 * by forest: a report for the docs and for the composition types of DR1 (no assertion: the forests are few and patchy
	 * at this lattice, so their shares spread more than the tolerance of the stand map).
	 */
	@Test
	void reportStandsOfTheForestColumns() {
		for (PolandScale scale : PolandScale.values()) {
			double k = scale.landscape().local();
			LandscapeModel model = new LandscapeModel(SEED, scale.landscape(), 1.0, true);
			HabitatClassifier classifier = new HabitatClassifier(SEED, model, HabitatClassifier.Mode.NATURAL);
			ForestBlend blend = new ForestBlend(SEED, k, (x, z) -> classifier.classify(model.sample(x, z), x, z));
			ForestStandMap map = new ForestStandMap(SEED, k, MANAGED_SHARE, blend.standProfiles());
			Map<HabitatBiome, long[]> by = new EnumMap<>(HabitatBiome.class);
			int step = 4 * STEP;
			for (int x = -SIDE / 2; x < SIDE / 2; x += step) {
				for (int z = -SIDE / 2; z < SIDE / 2; z += step) {
					HabitatBiome b = Habitat.biome(classifier.classify(model.sample(x, z), x, z));
					if (b.group() != HabitatBiome.Group.FOREST) {
						continue;
					}
					ForestStandMap.Stand s = map.stand(x, z);
					long[] c = by.computeIfAbsent(b, key -> new long[2 * AgeClass.values().length]);
					c[(s.natural() ? AgeClass.values().length : 0) + s.age().ordinal()]++;
				}
			}
			StringBuilder sb = new StringBuilder();
			for (Map.Entry<HabitatBiome, long[]> e : by.entrySet()) {
				long[] c = e.getValue();
				int n = AgeClass.values().length;
				long man = 0;
				long nat = 0;
				for (int a = 0; a < n; a++) {
					man += c[a];
					nat += c[n + a];
				}
				sb.append(String.format(Locale.ROOT, "%n    %-22s %6d samples, natural %5.1f%%, managed ages %s", e.getKey().id(), man + nat,
						100.0 * nat / Math.max(1, man + nat), shares(java.util.Arrays.copyOf(c, n), man)));
			}
			System.out.printf(Locale.ROOT, "[structure] %s forest columns by forest (natural mode):%s%n", scale.getSerializedName(), sb);
		}
	}

	private static String shares(long[] counts, long total) {
		StringBuilder sb = new StringBuilder();
		for (int a = 0; a < counts.length; a++) {
			sb.append(a == 0 ? "" : "/").append(String.format(Locale.ROOT, "%.1f", 100.0 * counts[a] / Math.max(1, total)));
		}
		return sb + "%";
	}
}
