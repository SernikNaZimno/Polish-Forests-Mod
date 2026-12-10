package pl.polishforests.worldgen.tree;

import static org.junit.jupiter.api.Assertions.assertEquals;

import java.util.EnumMap;
import java.util.Locale;
import java.util.Map;
import org.junit.jupiter.api.Test;
import pl.polishforests.worldgen.chunk.PolandScale;
import pl.polishforests.worldgen.feature.plan.ForestBlend;
import pl.polishforests.worldgen.habitat.Association;
import pl.polishforests.worldgen.habitat.ForestSiteType;
import pl.polishforests.worldgen.habitat.Habitat;
import pl.polishforests.worldgen.habitat.HabitatBiome;
import pl.polishforests.worldgen.habitat.HabitatClassifier;
import pl.polishforests.worldgen.habitat.LandCover;
import pl.polishforests.worldgen.habitat.Soil;
import pl.polishforests.worldgen.habitat.Species;
import pl.polishforests.worldgen.habitat.Zone;
import pl.polishforests.worldgen.landscape.LandscapeModel;

/**
 * Step DR0 of docs/05-m3-drzewa.md (§6.3 "spis struktury"): the structure of the stand map without the game, on an area
 * of about 50 × 50 km of each scale (seed 20260927, the managed share of the presets, D9 85%): the shares of the natural
 * and the managed stands and of the age classes of each, against the profile ({@link StandProfile#DEFAULT}: natural 15%,
 * managed ages 20/58/22%, natural ages 10/35/55%, V9-b) within ±2 percentage points. The stand map does not depend on the
 * vegetation mode (the mode changes the habitats, not the stands), so one census per scale holds for both modes; step
 * DR1: the composition types of the managed stands by mode ({@link StandComposition}: the share of the area of each type
 * in the managed stands of a forest ±2 p.p. of its share, none of the present-day types in the natural mode, no planted
 * spruce within the spruce range). A second census reads the stands of the forest columns of the world (the stand
 * profiles of the world's blend, as in the game) and reports them by forest, with the composition types in both modes.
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
			for (AgeClass age : AgeClass.grown()) {
				int a = age.ordinal();
				if (a < StandProfile.DEFAULT.managedAges().length) {
					assertEquals(StandProfile.DEFAULT.managedAges()[a], (double) managed[a] / man, TOLERANCE, scale + ": managed " + age);
					assertEquals(StandProfile.DEFAULT.naturalAges()[a], (double) natural[a] / nat, TOLERANCE, scale + ": natural " + age);
				}
			}
		}
	}

	/**
	 * Step DR3 of docs/05-m3-drzewa.md (M3-15): with the young stages ({@link ForestStandMap#withYoungStands}) the managed
	 * stands hold the clearcuts, plantations and thickets at 3 / 4 / 5% and the grown classes at the shares of the profile
	 * times 0.88 (17.6 / 51 / 19.4%), each within ±1 p.p.; the natural stands have no young stage, and every stand keeps its
	 * natural flag and grown class (the young stage is a separate answer).
	 */
	@Test
	void youngStagesHoldTheirShares() {
		for (PolandScale scale : PolandScale.values()) {
			ForestStandMap old = new ForestStandMap(SEED, scale.landscape().local(), MANAGED_SHARE);
			ForestStandMap map = new ForestStandMap(SEED, scale.landscape().local(), MANAGED_SHARE).withYoungStands(true);
			long[] managed = new long[AgeClass.values().length];
			long man = 0;
			long naturalYoung = 0;
			long changed = 0;
			for (int x = -SIDE / 2; x < SIDE / 2; x += STEP) {
				for (int z = -SIDE / 2; z < SIDE / 2; z += STEP) {
					ForestStandMap.Stand s = map.stand(x, z);
					ForestStandMap.Stand o = old.stand(x, z);
					if (s.natural() != o.natural() || s.age() != o.age() || s.siteX() != o.siteX() || s.siteZ() != o.siteZ()) {
						changed++;
					}
					if (s.natural()) {
						naturalYoung += s.young() != null ? 1 : 0;
						continue;
					}
					managed[s.stage().ordinal()]++;
					man++;
				}
			}
			System.out.printf(Locale.ROOT, "[structure] %s young stages: managed stages %s%n", scale.getSerializedName(),
					shares(managed, man));
			assertEquals(0, changed, scale + ": stands whose flag, class or site changed with the young stages");
			assertEquals(0, naturalYoung, scale + ": natural stands with a young stage");
			AgeClass[] young = AgeClass.young();
			for (int a = 0; a < young.length; a++) {
				assertEquals(ForestStandMap.YOUNG_SHARES[a], (double) managed[young[a].ordinal()] / man, 0.01, scale + ": " + young[a]);
			}
			double grown = 1 - java.util.Arrays.stream(ForestStandMap.YOUNG_SHARES).sum();
			for (AgeClass age : AgeClass.grown()) {
				assertEquals(StandProfile.DEFAULT.managedAges()[age.ordinal()] * grown, (double) managed[age.ordinal()] / man, 0.01,
						scale + ": managed " + age);
			}
		}
	}

	/** Step DR1: the composition types by mode, by area of the managed stands of the forests that have them. */
	@Test
	void compositionTypesHoldTheirSharesByMode() {
		for (PolandScale scale : PolandScale.values()) {
			for (boolean presentDay : new boolean[] {false, true}) {
				ForestStandMap map = new ForestStandMap(SEED, scale.landscape().local(), MANAGED_SHARE).withPresentDay(presentDay);
				StringBuilder sb = new StringBuilder();
				for (HabitatBiome forest : HabitatBiome.values()) {
					if (!StandComposition.any(forest)) {
						continue;
					}
					for (int flags : new int[] {0, Species.FLAG_SPRUCE}) {
						int code = Habitat.pack(forest, Zone.NONE, ForestSiteType.NONE, Association.TYPICAL, LandCover.forBiome(forest), flags,
								Soil.forBiome(forest, Zone.NONE));
						long[] n = new long[StandComposition.values().length];
						long managed = 0;
						for (int x = -SIDE / 2; x < SIDE / 2; x += STEP) {
							for (int z = -SIDE / 2; z < SIDE / 2; z += STEP) {
								StandComposition c = map.composition(x, z, code);
								if (map.stand(x, z).natural()) {
									assertEquals(StandComposition.BASIC, c, "a type in a natural stand");
									continue;
								}
								n[c.ordinal()]++;
								managed++;
							}
						}
						boolean spruce = flags != 0;
						sb.append(String.format(Locale.ROOT, "%n    %-20s%s", forest.id(), spruce ? " (spruce range)" : ""));
						for (StandComposition c : StandComposition.values()) {
							if (c == StandComposition.BASIC) {
								continue;
							}
							boolean grows = (!c.presentDayOnly() || presentDay) && (!c.outsideSpruceRange() || !spruce);
							double want = grows ? StandComposition.share(forest, c) : 0;
							double got = (double) n[c.ordinal()] / managed;
							sb.append(String.format(Locale.ROOT, " %s %.1f%%", c.id(), 100 * got));
							if (want == 0) {
								assertEquals(0, n[c.ordinal()], scale + " " + forest + " " + c + " present day " + presentDay + " flags " + flags);
							} else {
								assertEquals(want, got, TOLERANCE, scale + " " + forest + " " + c + " present day " + presentDay);
							}
						}
					}
				}
				System.out.printf(Locale.ROOT, "[structure] %s %s mode: composition types by area of the managed stands:%s%n",
						scale.getSerializedName(), presentDay ? "present-day" : "natural", sb);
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
			for (HabitatClassifier.Mode mode : HabitatClassifier.Mode.values()) {
				report(scale, mode);
			}
		}
	}

	private static void report(PolandScale scale, HabitatClassifier.Mode mode) {
		{
			double k = scale.landscape().local();
			LandscapeModel model = new LandscapeModel(SEED, scale.landscape(), 1.0, true);
			HabitatClassifier classifier = new HabitatClassifier(SEED, model, mode);
			ForestBlend blend = new ForestBlend(SEED, k, (x, z) -> classifier.classify(model.sample(x, z), x, z));
			ForestStandMap map = new ForestStandMap(SEED, k, MANAGED_SHARE, blend.standProfiles())
					.withPresentDay(mode == HabitatClassifier.Mode.PRESENT_DAY);
			Map<HabitatBiome, long[]> by = new EnumMap<>(HabitatBiome.class);
			int n0 = 2 * AgeClass.values().length;
			int step = 4 * STEP;
			for (int x = -SIDE / 2; x < SIDE / 2; x += step) {
				for (int z = -SIDE / 2; z < SIDE / 2; z += step) {
					int code = classifier.classify(model.sample(x, z), x, z);
					HabitatBiome b = Habitat.biome(code);
					if (b.group() != HabitatBiome.Group.FOREST) {
						continue;
					}
					ForestStandMap.Stand s = map.stand(x, z);
					long[] c = by.computeIfAbsent(b, key -> new long[n0 + StandComposition.values().length]);
					c[(s.natural() ? AgeClass.values().length : 0) + s.age().ordinal()]++;
					// Step DR1: the composition type of the column (basic in the natural stands).
					c[n0 + map.composition(x, z, code).ordinal()]++;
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
				StringBuilder types = new StringBuilder();
				for (StandComposition t : StandComposition.values()) {
					long m = c[2 * n + t.ordinal()];
					if (t != StandComposition.BASIC && m > 0) {
						types.append(String.format(Locale.ROOT, ", %s %.1f%% of managed", t.id(), 100.0 * m / Math.max(1, man)));
					}
				}
				sb.append(String.format(Locale.ROOT, "%n    %-22s %6d samples, natural %5.1f%%, managed ages %s%s", e.getKey().id(), man + nat,
						100.0 * nat / Math.max(1, man + nat), shares(java.util.Arrays.copyOf(c, n), man), types));
			}
			System.out.printf(Locale.ROOT, "[structure] %s forest columns by forest (%s mode):%s%n", scale.getSerializedName(),
					mode.name().toLowerCase(Locale.ROOT), sb);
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
