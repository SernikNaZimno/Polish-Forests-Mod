package pl.polishforests.worldgen.feature.plan;

import static org.junit.jupiter.api.Assertions.assertTrue;

import it.unimi.dsi.fastutil.longs.Long2LongOpenHashMap;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;
import java.util.Locale;
import org.junit.jupiter.api.Tag;
import org.junit.jupiter.api.Test;
import pl.polishforests.worldgen.chunk.PolandScale;
import pl.polishforests.worldgen.habitat.Association;
import pl.polishforests.worldgen.habitat.Habitat;
import pl.polishforests.worldgen.habitat.HabitatBiome;
import pl.polishforests.worldgen.habitat.HabitatClassifier;
import pl.polishforests.worldgen.norms.ForestNorms;
import pl.polishforests.worldgen.tree.CrownTerritories;
import pl.polishforests.worldgen.tree.ForestStandMap;
import pl.polishforests.worldgen.tree.StandComposition;

/**
 * Step DR0 of docs/05-m3-drzewa.md (rule ZM-4, after {@code TatraIsolationTest}): a forest switched off changes no tree
 * outside the forest and its transition belt. For each forest of {@link ForestBlend#FORESTS} and the spruce-stone pine
 * forest of the Tatras (an association), in both scales, the tree stand of the game ({@link StandCostHarness}: the stand
 * plan, the vacancies, the crown territories, the tree planner, the roots) is planned on a square of chunks at the
 * forest's edge twice: with the generated palette and with the palette without the forest (its rules lose the forest's
 * biome or association bit; a rule of the forest alone is dropped). Every procedural tree farther than the margin from
 * every column of the forest must be the same tree in both plans (column, territory, voxels, roots).
 *
 * <p>The margin is not chosen by the result: the reach of the blend's belt ({@link ForestBlend#RADIUS} m·k, with the warp
 * of the ecotones {@link Ecotone#WARP}) or of the ecotone ramp ({@link Ecotone#REACH}), whichever is larger, plus the reach
 * of a crown territory ({@link CrownTerritories#MAX_REACH}: a tree's crown asks the vacancies of the candidates within
 * it), plus the step of the lattice on which the forest's columns are found. The test guards the global couplings of the
 * stands: the highest chances of the palette (the ceilings of {@code ChanceCeilingTest}, M3-20), the stand map and the
 * memo tables shared by the forests. Steps DR1-DR8 add their composition types and associations here. Step DR1: each
 * composition type of the managed stands ({@link StandComposition}) switched off (its canopy dropped from every rule, so
 * its stands grow the basic canopy) changes no tree beyond the margin from its stands; the present-day types in a world of
 * the present-day mode.
 */
@Tag("slow")
class ForestIsolationTest {
	private static final GeneratedTreePalette GENERATED = GeneratedTreePalette.load();
	/**
	 * Side of the planned square (chunks): wide enough that, with the forest on a part of it, trees lie beyond the margin
	 * (72 blocks in the realistic scale) on the other part.
	 */
	private static final int SIDE = 21;
	/** Share of the square the forest should cover at the chosen center (the forest's edge, the rest outside the belt). */
	private static final double SHARE_FROM = 0.10;
	private static final double SHARE_TO = 0.35;
	/**
	 * Least share of the square in other forests (trees to compare beyond the belt: the dwarf pine scrub borders the
	 * treeless alpine meadows above and the spruce forest below).
	 */
	private static final double OTHER_FORESTS = 0.25;
	/** Step of the lattice of the forest's columns (blocks). */
	private static final int LATTICE = 2;
	/** The spruce-stone pine forest of the Tatras ({@code ForestPerformance.TATRA_STONE_PINE_SITE}). */
	private static final int[][] STONE_PINE = {{1_161_343, 99_681}, {-23_268, 87_636}};

	/** A forest or association switched off: its name, the test of its columns and the palette without it. */
	record Variant(String name, Columns columns, TreeStandPlan.Palette palette) {
	}

	/** Step DR1: the test of a column of the switched-off part (block x, z and the habitat code). */
	interface Columns {
		boolean test(int x, int z, int code);
	}

	static Variant variant(HabitatBiome forest) {
		long bit = 1L << forest.ordinal();
		List<TreeStandPlan.Rule> rules = new ArrayList<>();
		for (TreeStandPlan.Rule r : GENERATED.palette.rules()) {
			HabitatMatch m = r.match();
			if (m.biomes() != 0 && (m.biomes() & bit) != 0) {
				if (m.biomes() == bit) {
					continue;
				}
				r = with(r, new HabitatMatch(m.biomes() & ~bit, m.zones(), m.siteTypes(), m.associations(), m.soils()));
			}
			rules.add(r);
		}
		return new Variant(forest.id(), (x, z, code) -> Habitat.biome(code) == forest, new TreeStandPlan.Palette(rules));
	}

	static Variant variant(Association association) {
		int bit = 1 << association.ordinal();
		List<TreeStandPlan.Rule> rules = new ArrayList<>();
		for (TreeStandPlan.Rule r : GENERATED.palette.rules()) {
			HabitatMatch m = r.match();
			if (m.associations() != 0 && (m.associations() & bit) != 0) {
				if (m.associations() == bit) {
					continue;
				}
				r = with(r, new HabitatMatch(m.biomes(), m.zones(), m.siteTypes(), m.associations() & ~bit, m.soils()));
			}
			rules.add(r);
		}
		return new Variant(association.name().toLowerCase(Locale.ROOT), (x, z, code) -> Habitat.association(code) == association,
				new TreeStandPlan.Palette(rules));
	}

	/**
	 * Step DR1: a composition type switched off: every rule loses the type's canopy (its stands grow the basic canopy of
	 * the forest); its columns are those of the world's stand map where the type grows.
	 */
	static Variant variant(StandComposition type, StandCostHarness.World w) {
		List<TreeStandPlan.Rule> rules = new ArrayList<>();
		boolean any = false;
		for (TreeStandPlan.Rule r : GENERATED.palette.rules()) {
			TreeStandPlan.Layers l = r.layers();
			if (l != null && l.compositions() != null && l.compositions()[type.ordinal()] != null) {
				TreeStandPlan.Rule[] c = l.compositions().clone();
				c[type.ordinal()] = null;
				r = r.withLayers(l.with(c, l.admixture()));
				any = true;
			}
			rules.add(r);
		}
		assertTrue(any, "no rule has the canopy of " + type.id());
		ForestStandMap stands = new StandCostHarness.Fields(w, StandCostHarness.StandSeed.POLAND).stands;
		return new Variant("stand " + type.id(), (x, z, code) -> stands.composition(x, z, code) == type, new TreeStandPlan.Palette(rules));
	}

	private static TreeStandPlan.Rule with(TreeStandPlan.Rule r, HabitatMatch match) {
		return new TreeStandPlan.Rule(match, r.treesPerChunk(), r.trees(), r.weights(), r.flags(), r.alternatives(), r.alternativeFlags(),
				r.maxWaterDepth(), r.layers());
	}

	static int margin(double k) {
		return (int) Math.ceil(Math.max(ForestBlend.RADIUS * k + Ecotone.WARP, Ecotone.REACH)) + CrownTerritories.MAX_REACH + LATTICE;
	}

	@Test
	void aForestSwitchedOffChangesNoTreeOutsideItsBelt() {
		List<String> failures = Collections.synchronizedList(new ArrayList<>());
		List<String> report = Collections.synchronizedList(new ArrayList<>());
		for (PolandScale scale : PolandScale.values()) {
			StandCostHarness.World w = new StandCostHarness.World(scale);
			StandCostHarness.World present = new StandCostHarness.World(scale, HabitatClassifier.Mode.PRESENT_DAY);
			List<Object[]> cases = new ArrayList<>();
			for (HabitatBiome f : ForestBlend.FORESTS) {
				ForestAnchors.Anchor a = ForestAnchors.of(f, scale);
				cases.add(new Object[] {variant(f), new int[] {a.x(), a.z()}, w});
			}
			cases.add(new Object[] {variant(Association.PINO_CEMBRAE_PICEETUM), STONE_PINE[scale.ordinal()], w});
			// Step DR1: the composition types at the anchor of the forest of their column of the card.
			for (StandComposition type : StandComposition.values()) {
				if (type == StandComposition.BASIC) {
					continue;
				}
				StandCostHarness.World tw = type.presentDayOnly() ? present : w;
				ForestAnchors.Anchor a = ForestAnchors.of(ForestNorms.Forest.of(HabitatBiome.MIXED_FOREST, false, type).biome(), scale);
				cases.add(new Object[] {variant(type, tw), new int[] {a.x(), a.z()}, tw});
			}
			cases.parallelStream().forEach(c -> {
				String line = check((StandCostHarness.World) c[2], scale, (Variant) c[0], (int[]) c[1], failures);
				report.add(line);
			});
		}
		report.stream().sorted().forEach(System.out::println);
		assertTrue(failures.isEmpty(), String.join("\n", failures));
	}

	/** Plans the square at the forest's edge near the anchor with and without the forest; compares the trees outside. */
	private static String check(StandCostHarness.World w, PolandScale scale, Variant v, int[] anchor, List<String> failures) {
		int margin = margin(w.k);
		int[] center = edge(w, v.columns(), anchor);
		StandCostHarness.Site site = new StandCostHarness.Site(v.name(), scale, center[0], center[1]);
		w.prepare(site, SIDE);
		// The columns of the forest within the square and the margin around it, on the lattice.
		int half = SIDE / 2 * 16 + 8;
		int x0 = (center[0] >> 4 << 4) + 8 - half - margin;
		int z0 = (center[1] >> 4 << 4) + 8 - half - margin;
		int n = (2 * half + 2 * margin) / LATTICE + 1;
		boolean[] in = new boolean[n * n];
		int inCount = 0;
		for (int i = 0; i < n; i++) {
			for (int j = 0; j < n; j++) {
				int x = x0 + i * LATTICE;
				int z = z0 + j * LATTICE;
				in[i * n + j] = v.columns().test(x, z, w.classifier.classify(w.model.sample(x, z), x, z));
				inCount += in[i * n + j] ? 1 : 0;
			}
		}
		Long2LongOpenHashMap full = plan(w, site, GENERATED.palette);
		Long2LongOpenHashMap off = plan(w, site, v.palette());
		int compared = 0;
		int differing = 0;
		int changedInside = 0;
		String first = null;
		int reach = margin / LATTICE;
		for (long key : full.keySet()) {
			int x = (int) (key >> 32);
			int z = (int) key;
			int ci = Math.floorDiv(x - x0, LATTICE);
			int cj = Math.floorDiv(z - z0, LATTICE);
			boolean near = false;
			for (int i = Math.max(0, ci - reach); i <= Math.min(n - 1, ci + reach) && !near; i++) {
				for (int j = Math.max(0, cj - reach); j <= Math.min(n - 1, cj + reach); j++) {
					if (in[i * n + j]) {
						near = true;
						break;
					}
				}
			}
			boolean same = off.containsKey(key) && off.get(key) == full.get(key);
			if (near) {
				changedInside += same ? 0 : 1;
				continue;
			}
			compared++;
			if (!same) {
				differing++;
				if (first == null) {
					first = x + ", " + z;
				}
			}
		}
		for (long key : off.keySet()) {
			if (!full.containsKey(key)) {
				int x = (int) (key >> 32);
				int z = (int) key;
				int ci = Math.floorDiv(x - x0, LATTICE);
				int cj = Math.floorDiv(z - z0, LATTICE);
				boolean near = false;
				for (int i = Math.max(0, ci - reach); i <= Math.min(n - 1, ci + reach) && !near; i++) {
					for (int j = Math.max(0, cj - reach); j <= Math.min(n - 1, cj + reach); j++) {
						near |= in[i * n + j];
					}
				}
				if (!near) {
					differing++;
					first = first == null ? x + ", " + z + " (only without the forest)" : first;
				}
			}
		}
		double share = (double) inCount / (n * n);
		String line = String.format(Locale.ROOT, "[isolation] %s %s at %d, %d: forest %.0f%% of the area, margin %d blocks; %d trees "
				+ "compared outside, %d differ; %d changed inside the belt", scale.getSerializedName(), v.name(), center[0], center[1],
				100 * share, margin, compared, differing, changedInside);
		if (differing > 0) {
			failures.add(line + " (first at " + first + ")");
		}
		if (compared == 0) {
			failures.add(line + ": no tree outside the belt to compare");
		}
		if (changedInside == 0) {
			failures.add(line + ": switching the forest off changed no tree (the variant does nothing)");
		}
		return line;
	}

	/** The trees of the square planned with a palette: column key to the hash of the tree. */
	private static Long2LongOpenHashMap plan(StandCostHarness.World w, StandCostHarness.Site site, TreeStandPlan.Palette palette) {
		StandCostHarness.Fields f = new StandCostHarness.Fields(w, StandCostHarness.StandSeed.POLAND);
		StandCostHarness.Session s = new StandCostHarness.Session(f);
		StandCostHarness.Timers t = new StandCostHarness.Timers(false);
		Long2LongOpenHashMap trees = new Long2LongOpenHashMap();
		for (int[] c : StandCostHarness.chunks(site, SIDE)) {
			StandCostHarness.plant(f, s, c[0], c[1], t, palette, (x, z, hash) -> trees.put((long) x << 32 | z & 0xFFFF_FFFFL, hash));
		}
		return trees;
	}

	/**
	 * A center near the anchor whose square holds the forest on {@value #SHARE_FROM}–{@value #SHARE_TO} of a lattice of 32
	 * blocks (the forest's edge, most of the square beyond the belt) and other forests on at least {@value #OTHER_FORESTS}:
	 * the nearest such chunk in rings of 2 chunks, else the one nearest to both.
	 */
	private static int[] edge(StandCostHarness.World w, Columns columns, int[] anchor) {
		int half = SIDE / 2 * 16;
		int[] best = anchor;
		double bestScore = -1;
		for (int r = 0; r <= 24; r++) {
			for (int a = -r; a <= r; a++) {
				for (int b = -r; b <= r; b++) {
					if (Math.max(Math.abs(a), Math.abs(b)) != r) {
						continue;
					}
					int cx = anchor[0] + 32 * a;
					int cz = anchor[1] + 32 * b;
					int hit = 0;
					int other = 0;
					int all = 0;
					for (int x = cx - half; x <= cx + half; x += 32) {
						for (int z = cz - half; z <= cz + half; z += 32) {
							int code = w.classifier.classify(w.model.sample(x, z), x, z);
							boolean in = columns.test(x, z, code);
							hit += in ? 1 : 0;
							other += !in && Habitat.biome(code).group() == HabitatBiome.Group.FOREST ? 1 : 0;
							all++;
						}
					}
					double share = (double) hit / all;
					double others = (double) other / all;
					if (share >= SHARE_FROM && share <= SHARE_TO && others >= OTHER_FORESTS) {
						return new int[] {cx, cz};
					}
					double score = -Math.max(Math.max(SHARE_FROM - share, share - SHARE_TO), OTHER_FORESTS - others);
					if (score > bestScore) {
						bestScore = score;
						best = new int[] {cx, cz};
					}
				}
			}
		}
		return best;
	}
}
