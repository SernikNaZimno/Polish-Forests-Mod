package pl.polishforests.command;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.io.IOException;
import java.io.InputStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import org.junit.jupiter.api.Tag;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.condition.EnabledIfSystemProperty;
import pl.polishforests.worldgen.habitat.Association;
import pl.polishforests.worldgen.habitat.Habitat;
import pl.polishforests.worldgen.habitat.HabitatBiome;
import pl.polishforests.worldgen.habitat.HabitatClassifier;
import pl.polishforests.worldgen.habitat.Zone;
import pl.polishforests.worldgen.landscape.LandscapeScale;
import pl.polishforests.worldgen.norms.ForestNorms;
import pl.polishforests.worldgen.tree.AgeClass;
import pl.polishforests.worldgen.tree.ForestStandMap;

/**
 * Sample plots of the norms card by stand (step V9 of docs/04-pionowy-wycinek.md §6): the card has columns for managed
 * and natural forests, and the stand map ({@link ForestStandMap}) decides which a place is, so the in-game census also
 * counts plots chosen in stands of each kind: per scale two natural and two managed oak-hornbeam forests, two natural
 * fresh pine forests and a managed fresh pine forest of each age class (its trunks per chunk have a norm by age class).
 * Step F1 (docs/04, "Kroki F"): each forest of the tree planner beyond the slice gets two natural and two managed plots
 * ({@link #F_FORESTS}, the lowland beech forest), searched around the nearest place of the forest from the first oak-hornbeam
 * and the first fresh pine site of the scale and appended after the plots of the slice, so these keep their places.
 * The table lives in {@code src/test/resources/slice_plots.txt}; {@code -Pgametest=slice} reads it.
 * Step TT4: two natural plots of the spruce-stone pine forest of the Tatras ({@link #TATRA_PREFIX}) in the gameplay
 * scale, searched in a world with the Tatras and appended last; step TT5: two more in the realistic scale, after them.
 *
 * <p>A plot is the center of a 100 × 100 block square that holds its biome as a slice site does
 * ({@link SliceSitesTest#siteProblem} in both vegetation modes, the biome on at least {@value #MIN_BIOME} of the lattice) and lies in stands of its kind on at least
 * {@value #MIN_STAND} of a lattice of 5 blocks (a managed plot of a given age class: of that age class; a managed plot
 * wholly in managed stands), with the default managed share of 85%. {@code ./gradlew test --tests '*SlicePlotsTest*' -PfindSlicePlots} searches the plots again
 * around the slice sites and writes the file; the usual run checks the table.
 */
@Tag("slow")
class SlicePlotsTest {
	static final String RESOURCE = "/slice_plots.txt";
	/**
	 * Least share of the plot's lattice in stands of its kind (and age class, for a managed plot with one); a managed plot
	 * has no natural stand at all (its canopy gaps would count in a plot of a managed forest, which has none).
	 */
	static final double MIN_STAND = 0.85;
	/**
	 * Least share of the plot's lattice in its biome, in each vegetation mode: a sample plot lies inside the forest (the
	 * slice sites allow 5% of other habitats, whose edges would open the canopy of a plot).
	 */
	static final double MIN_BIOME = 0.98;
	/** Least distance between two plots, blocks. */
	static final int MIN_APART = 130;
	static final double MANAGED_SHARE = 0.85;
	/**
	 * The forests of the planner of the steps F with plots of their own (step F1: the lowland beech forest; step F2: the
	 * alder carr and the ash-alder forest; step F3: the upland fir forest and the Carpathian beech forest; step F4: the dry,
	 * the moist, the bog and the coastal pine forest; step F5: the elm-ash and the willow-poplar floodplain forest; step F6: the
	 * montane spruce forest and the gray alder forest; the dwarf pine scrub has no managed column and its card is checked
	 * by StandCensusSimulationTest).
	 */
	static final List<HabitatBiome> F_FORESTS = List.of(HabitatBiome.LOWLAND_BEECH_FOREST, HabitatBiome.ALDER_CARR,
			HabitatBiome.ASH_ALDER_FOREST, HabitatBiome.UPLAND_FIR_FOREST, HabitatBiome.MONTANE_BEECH_FOREST,
			HabitatBiome.DRY_PINE_FOREST, HabitatBiome.MOIST_PINE_FOREST, HabitatBiome.BOG_WOODLAND, HabitatBiome.COASTAL_PINE_FOREST,
			HabitatBiome.ELM_ASH_FOREST, HabitatBiome.WILLOW_POPLAR_FOREST,
			HabitatBiome.MONTANE_SPRUCE_FOREST, HabitatBiome.GRAY_ALDER_FOREST);
	/**
	 * Step DR0 of docs/05-m3-drzewa.md (§6.2): the mixed pine-oak forest (BMśw) and the mixed forest (LMśw) get plots of
	 * their own (the columns of the card of DR0), searched after the forests of the steps F (so those keep their plots) as
	 * they are: two natural and two managed plots each, named {@code mixed_pine_*} and {@code mixed_forest_*}.
	 */
	static final List<HabitatBiome> M3_FORESTS = List.of(HabitatBiome.MIXED_PINE_FOREST, HabitatBiome.MIXED_FOREST);

	/** The forests with plots of their own beyond the slice: those of the steps F and of M3 ({@link #M3_FORESTS}). */
	static boolean planned(HabitatBiome biome) {
		return F_FORESTS.contains(biome) || M3_FORESTS.contains(biome);
	}

	/** The prefix of the plots of a forest beyond the slice (the mixed forest keeps "_forest": "mixed" alone is ambiguous). */
	static String prefix(HabitatBiome biome) {
		return biome == HabitatBiome.MIXED_FOREST ? "mixed_forest" : biome.id().replace("_forest", "");
	}

	/**
	 * The forests of {@link #F_FORESTS} whose origins of the search ring their nearest place to the center (step F3; step
	 * F4: the four pine forests, whose rings around the center took over an hour for the dry pine forest of the realistic
	 * scale alone).
	 */
	static final java.util.Set<HabitatBiome> AROUND_FIRST_HIT = java.util.EnumSet.of(HabitatBiome.UPLAND_FIR_FOREST,
			HabitatBiome.MONTANE_BEECH_FOREST, HabitatBiome.DRY_PINE_FOREST, HabitatBiome.MOIST_PINE_FOREST, HabitatBiome.BOG_WOODLAND,
			HabitatBiome.COASTAL_PINE_FOREST, HabitatBiome.ELM_ASH_FOREST, HabitatBiome.WILLOW_POPLAR_FOREST,
			HabitatBiome.MONTANE_SPRUCE_FOREST, HabitatBiome.GRAY_ALDER_FOREST, HabitatBiome.MIXED_PINE_FOREST, HabitatBiome.MIXED_FOREST);
	/**
	 * The kinds of plots of the forests of the steps F of which the search finds one plot only (step F3): in the gameplay
	 * scale the natural stands of the upland fir forest around its 5 places hold one square of 98% of the forest.
	 */
	static final java.util.Set<String> F_SINGLE = java.util.Set.of("gameplay upland_fir_forest natural",
			// Step F4: one square of 98% of the bog woodland in natural stands around its 6 places of the gameplay scale.
			"gameplay bog_woodland natural");
	/**
	 * The kinds of plots of the forests of the steps F that the search does not find ("scale biome natural|managed"; step
	 * F2). In the gameplay scale the alder carr is a mosaic of small patches along the streams and the hollows: of 32
	 * places of the forest (61 × 61 grid points of 20 blocks around each) no point with 80% of the carr in its square in
	 * both modes lies in natural stands. The ash-alder forest there is a belt of the stream valleys narrower than a plot:
	 * no square of 33 places holds 90% of it. The card shows these in the realistic scale only.
	 */
	static final java.util.Set<String> F_MISSING = java.util.Set.of("gameplay alder_carr natural", "gameplay ash_alder_forest natural",
			"gameplay ash_alder_forest managed",
			// Step F4: the moist pine forest is a belt of the moist hollows and the edges of the bogs narrower than a plot in
			// both scales (no square of 90% around 40 and 5 places); the gameplay dry pine forest has no natural square of 90%
			// and the gameplay bog woodland no managed one. The card shows these by StandCensusSimulationTest only.
			"realistic moist_pine_forest natural", "realistic moist_pine_forest managed", "gameplay moist_pine_forest natural",
			"gameplay moist_pine_forest managed", "gameplay dry_pine_forest natural", "gameplay bog_woodland managed",
			// Step F5: the floodplain forests are belts along the rivers; in the gameplay scale no square of 90% of either lies
			// around their 3 and 5 places (the willow-poplar and the elm-ash forest share the floodplain there, 44% and 46% of
			// the best square), and the natural willow-poplar forest of the realistic scale, the narrowest belt at the water,
			// has none around 13 places. The card shows these by StandCensusSimulationTest only.
			"realistic willow_poplar_forest natural", "gameplay elm_ash_forest natural", "gameplay elm_ash_forest managed",
			"gameplay willow_poplar_forest natural", "gameplay willow_poplar_forest managed",
			// Step F6: the montane spruce forest is a belt of the highest Beskid ridges broken by the gullies, the beech forest
			// and the timberline (no square of 98% around its 8 places of the realistic scale; in the gameplay scale two managed
			// plots around its 2 places, no natural one); the gray alder forest is a belt of the mountain streams narrower than
			// a plot (none around 47 and 6 places). The card shows these by StandCensusSimulationTest only.
			"realistic montane_spruce_forest natural", "realistic montane_spruce_forest managed",
			"gameplay montane_spruce_forest natural", "realistic gray_alder_forest natural", "realistic gray_alder_forest managed",
			"gameplay gray_alder_forest natural", "gameplay gray_alder_forest managed",
			// Step DR0: the gameplay mixed forest has no natural square of 90% around its 11 places (a mosaic with the mixed
			// pine-oak and the oak-hornbeam forest); its natural column is shown by StandCensusSimulationTest only.
			"gameplay mixed_forest natural");
	/**
	 * Least share of the plot's lattice in its biome for the managed alder carr of the gameplay scale (step F2), whose
	 * largest patches hold 90-99% of a square of 100 blocks (no square of 98% in managed stands).
	 */
	static final double MIN_BIOME_PATCHY = 0.90;

	/**
	 * Least share of the plot's lattice in its biome, in each vegetation mode (step F3: also the Carpathian beech forest of
	 * the realistic scale, a belt of the slopes broken by the cold aspects of the spruce forest and the gullies, whose
	 * squares of 98% the search does not find).
	 */
	static double minBiome(LandscapeScale scale, HabitatBiome biome) {
		return scale == LandscapeScale.GAMEPLAY && biome == HabitatBiome.ALDER_CARR
				|| scale == LandscapeScale.REALISTIC && biome == HabitatBiome.MONTANE_BEECH_FOREST || PATCHY_PINE.contains(biome)
				|| scale == LandscapeScale.GAMEPLAY && biome == HabitatBiome.BOG_WOODLAND || M3_FORESTS.contains(biome) ? MIN_BIOME_PATCHY
						: MIN_BIOME;
	}

	/**
	 * Step F4: the dry and the moist pine forest are mosaics in the fresh pine forest (the dry sand of the dune ridges and
	 * the outwash crests, the moist hollows), whose squares of 98% the search does not find around their places in either
	 * scale; the bog woodland of the gameplay scale likewise (one natural plot of 98%).
	 */
	static final java.util.Set<HabitatBiome> PATCHY_PINE = java.util.EnumSet.of(HabitatBiome.DRY_PINE_FOREST,
			HabitatBiome.MOIST_PINE_FOREST);

	/** A plot: scale, stand kind (natural or managed), age class (null: any), name, biome, center. */
	record Plot(LandscapeScale scale, boolean natural, AgeClass age, String name, HabitatBiome biome, int x, int z) {
		String line() {
			return String.format(Locale.ROOT, "%s %s %s %s %s %d %d", scale.id(), natural ? "natural" : "managed",
					age == null ? "any" : age.name().toLowerCase(Locale.ROOT), name, biome.id(), x, z);
		}
	}

	static List<Plot> read() throws IOException {
		List<Plot> plots = new ArrayList<>();
		try (InputStream in = SlicePlotsTest.class.getResourceAsStream(RESOURCE)) {
			assertTrue(in != null, "missing " + RESOURCE);
			for (String line : new String(in.readAllBytes(), StandardCharsets.UTF_8).split("\n")) {
				line = line.strip();
				if (line.isEmpty() || line.startsWith("#")) {
					continue;
				}
				String[] f = line.split("\\s+");
				LandscapeScale scale = f[0].equals("realistic") ? LandscapeScale.REALISTIC : LandscapeScale.GAMEPLAY;
				AgeClass age = f[2].equals("any") ? null : AgeClass.valueOf(f[2].toUpperCase(Locale.ROOT));
				plots.add(new Plot(scale, f[1].equals("natural"), age, f[3], HabitatBiome.byId(f[4]), Integer.parseInt(f[5]),
						Integer.parseInt(f[6])));
			}
		}
		return plots;
	}

	/** Share of the 21 × 21 lattice of the square around (x, z) in stands of the kind (and age class). */
	static double standShare(ForestStandMap map, boolean natural, AgeClass age, int x, int z) {
		int hits = 0;
		for (int a = 0; a < 21; a++) {
			for (int b = 0; b < 21; b++) {
				ForestStandMap.Stand s = map.stand(x - 50 + 5 * a, z - 50 + 5 * b);
				hits += s.natural() == natural && (age == null || s.age() == age) ? 1 : 0;
			}
		}
		return hits / 441.0;
	}

	static String problem(Plot p) {
		boolean tatra = tatra(p);
		ForestStandMap map = new ForestStandMap(PolishForestsCommandsTest.SEED, p.scale().local(), MANAGED_SHARE);
		if (tatra) {
			// Step TT4: the stands of the Tatra National Park are all natural, as in the game (PolandChunkGenerator).
			map.withPark(world(p.scale(), HabitatClassifier.Mode.NATURAL, true).model()::tatraPark);
		}
		double share = standShare(map, p.natural(), p.age(), p.x(), p.z());
		if (share < MIN_STAND || !p.natural() && standShare(map, false, null, p.x(), p.z()) < 1) {
			return String.format(Locale.ROOT, "only %.1f%% of the square in its stands", 100 * share);
		}
		for (HabitatClassifier.Mode mode : HabitatClassifier.Mode.values()) {
			HabitatTargets.World w = world(p.scale(), mode, tatra);
			String problem = siteProblem(w, p.biome(), p.x(), p.z());
			if (problem != null) {
				return mode + ": " + problem;
			}
			double biome = tatra ? tatraBiomeShare(w, p.biome(), p.x(), p.z()) : SliceSitesTest.shares(w, p.biome(), p.x(), p.z())[0];
			if (biome < minBiome(p.scale(), p.biome())) {
				return String.format(Locale.ROOT, "%s: %s only %.1f%% of the square", mode, p.biome().id(), 100 * biome);
			}
			if (tatra) {
				problem = stonePineProblem(w, p.x(), p.z());
				if (problem != null) {
					return mode + ": " + problem;
				}
			}
		}
		return null;
	}

	// ------------------------------------------------------------------ the plots in the Tatras (step TT4)

	/**
	 * Step TT4 (docs/04 "Kroki TT", TT4 (5)): the plots of the spruce-stone pine forest of the Tatras (Pino
	 * cembrae-Piceetum, the {@code STONE_PINE} site variant of the natural montane spruce forest), named with this prefix.
	 * They lie in a world with the Tatras, are appended after the plots of the slice and of the steps F (so these keep
	 * their places and rows) and are not counted among the plots of the montane spruce forest of step F6
	 * ({@link #F_MISSING}: no natural plot in the Beskids). Step TT5: the gameplay plots first, then those of the realistic
	 * scale (the Tatras on in new realistic worlds), last in the table.
	 */
	static final String TATRA_PREFIX = "tatra_";
	/** The origin of the search of the Tatra plots: the KT-6 site {@code tatra_stone_pine_1} of {@code ForestPerformance}. */
	static final int[] TATRA_ORIGIN = {-23268, 87636};
	/**
	 * Step TT5: the origin of the search of the realistic Tatra plots: the best square of the spruce-stone pine forest
	 * (83.2% of its lattice, natural mode) on a 200 m lattice over the massif nearest the origin (1182 km away).
	 */
	static final int[] TATRA_ORIGIN_REAL = {1_161_343, 99_681};
	/**
	 * Least share of a Tatra plot's lattice in forest columns of the spruce-stone pine forest (the association, without a
	 * zone: the in-game census counts only these, and the rock zones of step TT2, the bare rock, the screes and the gullies,
	 * break the forest of the granite), in each vegetation mode. The best square within 4 km of the origin holds 65.8% (seed
	 * 20260927; the zones cover a third of the series at least), so the bar is lower than {@link #MIN_BIOME}.
	 */
	static final double MIN_STONE_PINE = 0.60;
	/** Rings of the search of the Tatra plots around {@link #TATRA_ORIGIN} (20 blocks apart). */
	static final int TATRA_RINGS = 200;
	/** Number of plots of the spruce-stone pine forest per scale (natural stands: the park has no others). */
	static final int TATRA_PLOTS = 2;
	/**
	 * Step TT5: least distance between the Tatra plots of a scale (blocks), so the two sample different stands (the best
	 * realistic squares lie side by side; the gameplay plots of TT4 are 2.1 km apart).
	 */
	static final int TATRA_APART = 1_000;

	/**
	 * Step TT7: the largest share of a Tatra plot's lattice that a mountain stream may take. Since TT7 the outlet brooks of
	 * the tarns (TT2-o) run down the upper regle, and in the gameplay scale one crosses both plots of the spruce-stone pine
	 * forest (3% and 5% of the lattice); no square of the forest within 4 km of {@link #TATRA_ORIGIN} is free of them for a
	 * second plot. A brook is a channel through the forest, not an edge of another habitat.
	 */
	static final double MAX_TATRA_BROOK = 0.10;

	/**
	 * Step TT7: the share of a Tatra plot's lattice in its biome, over the columns that no mountain stream takes; 0 when a
	 * stream takes more than {@link #MAX_TATRA_BROOK} of the lattice. Checked against {@link #minBiome} as the other plots.
	 */
	static double tatraBiomeShare(HabitatTargets.World w, HabitatBiome biome, int x, int z) {
		int[] codes = java.util.stream.IntStream.range(0, 21 * 21).parallel().map(i -> w.code(x - 50 + 5 * (i / 21), z - 50 + 5 * (i % 21)))
				.toArray();
		long brook = java.util.stream.IntStream.of(codes).filter(c -> Habitat.biome(c) == HabitatBiome.STREAM).count();
		if (brook > MAX_TATRA_BROOK * 21 * 21) {
			return 0;
		}
		long hits = java.util.stream.IntStream.of(codes).filter(c -> Habitat.biome(c) == biome).count();
		return hits / (21.0 * 21.0 - brook);
	}

	static boolean tatra(Plot p) {
		return p.name().startsWith(TATRA_PREFIX);
	}

	/** The world of the test seed in a scale and mode, with or without the Tatras. */
	static HabitatTargets.World world(LandscapeScale scale, HabitatClassifier.Mode mode, boolean tatra) {
		return tatra ? PolishForestsCommandsTest.world(PolishForestsCommandsTest.SEED, scale, mode, true)
				: PolishForestsCommandsTest.world(scale, mode);
	}

	/**
	 * Share of the 21 × 21 lattice of the square around (x, z) in forest columns (no zone) of the spruce-stone pine forest;
	 * step TT7: over the columns that no mountain stream takes (a brook of {@link #MAX_TATRA_BROOK} at most, checked by
	 * {@link #tatraBiomeShare}).
	 */
	static double stonePineShare(HabitatTargets.World w, int x, int z) {
		int[] codes = java.util.stream.IntStream.range(0, 21 * 21).parallel()
				.map(i -> w.code(x - 50 + 5 * (i / 21), z - 50 + 5 * (i % 21))).toArray();
		long hits = java.util.stream.IntStream.of(codes)
				.filter(c -> Habitat.biome(c) == HabitatBiome.MONTANE_SPRUCE_FOREST && Habitat.association(c) == Association.PINO_CEMBRAE_PICEETUM
						&& Habitat.zone(c) == Zone.NONE)
				.count();
		long brook = java.util.stream.IntStream.of(codes).filter(c -> Habitat.biome(c) == HabitatBiome.STREAM).count();
		return brook >= 21 * 21 ? 0 : hits / (21.0 * 21.0 - brook);
	}

	/**
	 * Why a Tatra plot does not hold the spruce-stone pine forest: its center is not of the site variant (the in-game
	 * card picks the norms by the code at the center, {@code NormsCensus.site}) or the forest covers too little of it.
	 */
	static String stonePineProblem(HabitatTargets.World w, int x, int z) {
		if (ForestNorms.siteOf(w.code(x, z)) != ForestNorms.Site.STONE_PINE) {
			return "the center is not the spruce-stone pine forest";
		}
		double share = stonePineShare(w, x, z);
		return share < MIN_STONE_PINE ? String.format(Locale.ROOT, "the spruce-stone pine forest only %.1f%% of the square", 100 * share)
				: null;
	}

	/**
	 * {@link SliceSitesTest#siteProblem}, except for the forests of {@link #F_FORESTS}: their plots may lie in any form of
	 * the forest (the acid and the fertile beech forest have norms of their own, step F1), so only the biome share counts
	 * ({@link #minBiome}, checked by the caller).
	 */
	static String siteProblem(HabitatTargets.World w, HabitatBiome biome, int x, int z) {
		return planned(biome) ? null : SliceSitesTest.siteProblem(w, biome, x, z);
	}

	@Test
	void plotsHoldTheirForestAndStands() throws IOException {
		List<String> problems = new ArrayList<>();
		for (Plot p : read()) {
			String problem = problem(p);
			if (problem != null) {
				problems.add(p.line() + ": " + problem);
			}
		}
		assertTrue(problems.isEmpty(), String.join("\n", problems));
	}

	@Test
	void everyScaleHasThePlotsOfTheCard() throws IOException {
		List<Plot> plots = read();
		for (LandscapeScale scale : List.of(LandscapeScale.REALISTIC, LandscapeScale.GAMEPLAY)) {
			List<Plot> all = plots.stream().filter(p -> p.scale() == scale).toList();
			// Step TT4: the Tatra plots apart (natural stands of the spruce-stone pine forest, gameplay scale only).
			List<Plot> here = all.stream().filter(p -> !tatra(p)).toList();
			List<Plot> inTatras = all.stream().filter(SlicePlotsTest::tatra).toList();
			assertEquals(TATRA_PLOTS, inTatras.size(), scale.id() + " Tatra plots");
			for (int i = 1; i < inTatras.size(); i++) {
				assertTrue(Math.hypot(inTatras.get(i).x() - inTatras.get(0).x(), inTatras.get(i).z() - inTatras.get(0).z()) >= TATRA_APART,
						scale.id() + " Tatra plots too close");
			}
			assertTrue(inTatras.stream().allMatch(p -> p.natural() && p.age() == null && p.biome() == HabitatBiome.MONTANE_SPRUCE_FOREST),
					scale.id() + " Tatra plots: natural montane spruce forest of any age");
			int firstTatra = inTatras.isEmpty() ? plots.size() : plots.indexOf(inTatras.getFirst());
			assertTrue(plots.subList(firstTatra, plots.size()).stream().allMatch(SlicePlotsTest::tatra), "the Tatra plots come last in the table");
			assertEquals(2, count(here, HabitatBiome.OAK_HORNBEAM_FOREST, true, null), scale.id());
			assertEquals(2, count(here, HabitatBiome.OAK_HORNBEAM_FOREST, false, null), scale.id());
			assertEquals(2, count(here, HabitatBiome.FRESH_PINE_FOREST, true, null), scale.id());
			for (AgeClass age : AgeClass.values()) {
				assertEquals(1, here.stream().filter(p -> p.biome() == HabitatBiome.FRESH_PINE_FOREST && !p.natural() && p.age() == age)
						.count(), scale.id() + " managed pine " + age);
			}
			assertEquals(1, count(here, HabitatBiome.OAK_HORNBEAM_FOREST, false, AgeClass.POLE_STAGE), scale.id());
			assertEquals(scale == LandscapeScale.REALISTIC ? 1 : 0, count(here, HabitatBiome.OAK_HORNBEAM_FOREST, true, AgeClass.POLE_STAGE),
					scale.id());
			for (HabitatBiome f : java.util.stream.Stream.concat(F_FORESTS.stream(), M3_FORESTS.stream()).toList()) {
				for (boolean natural : new boolean[] {true, false}) {
					String kind = scale.id() + " " + f.id() + (natural ? " natural" : " managed");
					assertEquals(F_MISSING.contains(kind) ? 0 : F_SINGLE.contains(kind) ? 1 : 2, count(here, f, natural, null), kind);
				}
			}
			for (int i = 0; i < all.size(); i++) {
				for (int j = i + 1; j < all.size(); j++) {
					assertTrue(Math.hypot(all.get(i).x() - all.get(j).x(), all.get(i).z() - all.get(j).z()) >= MIN_APART,
							all.get(i).line() + " and " + all.get(j).line());
				}
			}
		}
	}

	/**
	 * Step F1 (KF-6): the place of the lowland beech forest in the flights of {@code ForestPerformance} (its constant
	 * {@code BEECH_SITE}, written as numbers for the M2 baseline) is the plot {@code lowland_beech_natural_1} of each scale.
	 */
	@Test
	void flightsOfThePerformanceTestUseTheBeechPlot() throws IOException {
		String source = Files.readString(Path.of("src/gametest/java/pl/polishforests/gametest/ForestPerformance.java"));
		StringBuilder expected = new StringBuilder("BEECH_SITE = {");
		for (LandscapeScale scale : List.of(LandscapeScale.REALISTIC, LandscapeScale.GAMEPLAY)) {
			Plot p = read().stream().filter(q -> q.scale() == scale && q.name().equals("lowland_beech_natural_1")).findFirst().orElseThrow();
			expected.append(scale == LandscapeScale.REALISTIC ? "" : ", ").append("{").append(p.x()).append(", ").append(p.z()).append("}");
		}
		expected.append("};");
		assertTrue(source.contains(expected), "ForestPerformance has no " + expected);
	}

	/**
	 * Step F2 (KF-6): the place of the alder carr in the flights of {@code ForestPerformance} ({@code ALDER_SITE}) is the
	 * plot {@code alder_carr_natural_1} of the realistic scale and {@code alder_carr_managed_1} of the gameplay scale
	 * (which has no natural carr plot, {@link #F_MISSING}).
	 */
	@Test
	void flightsOfThePerformanceTestUseTheCarrPlot() throws IOException {
		String source = Files.readString(Path.of("src/gametest/java/pl/polishforests/gametest/ForestPerformance.java"));
		StringBuilder expected = new StringBuilder("ALDER_SITE = {");
		for (LandscapeScale scale : List.of(LandscapeScale.REALISTIC, LandscapeScale.GAMEPLAY)) {
			String name = scale == LandscapeScale.REALISTIC ? "alder_carr_natural_1" : "alder_carr_managed_1";
			Plot p = read().stream().filter(q -> q.scale() == scale && q.name().equals(name)).findFirst().orElseThrow();
			expected.append(scale == LandscapeScale.REALISTIC ? "" : ", ").append("{").append(p.x()).append(", ").append(p.z()).append("}");
		}
		expected.append("};");
		assertTrue(source.contains(expected), "ForestPerformance has no " + expected);
	}

	/**
	 * Step F3 (KF-6): the place of the upland fir forest in the flights of {@code ForestPerformance} ({@code FIR_SITE}) is
	 * the plot {@code upland_fir_natural_1} of each scale.
	 */
	@Test
	void flightsOfThePerformanceTestUseTheFirPlot() throws IOException {
		String source = Files.readString(Path.of("src/gametest/java/pl/polishforests/gametest/ForestPerformance.java"));
		StringBuilder expected = new StringBuilder("FIR_SITE = {");
		for (LandscapeScale scale : List.of(LandscapeScale.REALISTIC, LandscapeScale.GAMEPLAY)) {
			Plot p = read().stream().filter(q -> q.scale() == scale && q.name().equals("upland_fir_natural_1")).findFirst().orElseThrow();
			expected.append(scale == LandscapeScale.REALISTIC ? "" : ", ").append("{").append(p.x()).append(", ").append(p.z()).append("}");
		}
		expected.append("};");
		assertTrue(source.contains(expected), "ForestPerformance has no " + expected);
	}

	/**
	 * Step F4 (KF-6): the place of the bog woodland in the flights of {@code ForestPerformance} ({@code BOG_SITE})
	 * is the plot {@code bog_woodland_natural_1} of each scale.
	 */
	@Test
	void flightsOfThePerformanceTestUseTheBogPlot() throws IOException {
		String source = Files.readString(Path.of("src/gametest/java/pl/polishforests/gametest/ForestPerformance.java"));
		StringBuilder expected = new StringBuilder("BOG_SITE = {");
		for (LandscapeScale scale : List.of(LandscapeScale.REALISTIC, LandscapeScale.GAMEPLAY)) {
			Plot p = read().stream().filter(q -> q.scale() == scale && q.name().equals("bog_woodland_natural_1")).findFirst().orElseThrow();
			expected.append(scale == LandscapeScale.REALISTIC ? "" : ", ").append("{").append(p.x()).append(", ").append(p.z()).append("}");
		}
		expected.append("};");
		assertTrue(source.contains(expected), "ForestPerformance has no " + expected);
	}

	/**
	 * Step F5 (KF-6): the place of the floodplain forest in the flights of {@code ForestPerformance} ({@code FLOOD_SITE}) is
	 * the plot {@code elm_ash_natural_1} of the realistic scale; the gameplay scale has no plot of a floodplain forest
	 * ({@link #F_MISSING}), its place there is a place of the forest written in the source.
	 */
	@Test
	void flightsOfThePerformanceTestUseTheFloodplainPlot() throws IOException {
		String source = Files.readString(Path.of("src/gametest/java/pl/polishforests/gametest/ForestPerformance.java"));
		Plot p = read().stream().filter(q -> q.scale() == LandscapeScale.REALISTIC && q.name().equals("elm_ash_natural_1")).findFirst()
				.orElseThrow();
		String expected = "FLOOD_SITE = {{" + p.x() + ", " + p.z() + "}, {";
		assertTrue(source.contains(expected), "ForestPerformance has no " + expected);
	}

	/**
	 * Step F6 (KF-6): the place of the montane spruce forest in the flights of {@code ForestPerformance}
	 * ({@code MONTANE_SITE}) is, in the gameplay scale, the plot {@code montane_spruce_managed_1}; the realistic scale has no
	 * plot of the forest ({@link #F_MISSING}), its place there is a place of the forest written in the source.
	 */
	@Test
	void flightsOfThePerformanceTestUseTheMontaneSprucePlot() throws IOException {
		String source = Files.readString(Path.of("src/gametest/java/pl/polishforests/gametest/ForestPerformance.java"));
		Plot p = read().stream().filter(q -> q.scale() == LandscapeScale.GAMEPLAY && q.name().equals("montane_spruce_managed_1"))
				.findFirst().orElseThrow();
		String expected = "}, {" + p.x() + ", " + p.z() + "}};";
		assertTrue(source.contains("MONTANE_SITE = {{") && source.contains(expected), "ForestPerformance has no MONTANE_SITE ending " + expected);
	}

	/**
	 * Step F1 (the equality of the norms card): no plot and no place of the slice forests (and no transect) lies within
	 * {@code SliceEqualityTest.FAR} blocks of a column of a forest of the steps F in either vegetation mode, so the rows of
	 * the slice card in {@code slice -Psites=none} are those of the build before F1 (the stand plan there is unchanged,
	 * {@code SliceEqualityTest}; the decoration away from the beech forest is unchanged, {@code determinism}).
	 */
	/**
	 * The plots of the slice nearer to a forest of the steps F than {@code SliceEqualityTest.FAR}, checked in the game
	 * instead: GAMEPLAY {@code fresh_pine_managed_old_growth} lies 80 blocks (natural mode) and 96 blocks (present-day
	 * mode) from the lowland beech forest, and its 84 rows of the norms card of step F1 are those of the card after L1
	 * ({@code docs/wycinek/karta-norm-l1.csv}). It must stay at least {@value #NEAR_LEAST} blocks away.
	 */
	/**
	 * The forests of the steps F whose distance from the slice plots and places is required ({@link #NEAR_STEP_F}): the
	 * lowland beech forest of step F1. The alder carr and the ash-alder forest of step F2 border the slice forests along
	 * every stream and hollow (the carr is the alder belt of the lakes and the valleys, the ash-alder forest the spring
	 * belts in the oak-hornbeam forest), so many slice plots lie within the reach; their distances are reported only, and the
	 * rows of the card of those plots are compared with the card of step F1 in the game (stage 2 of F2).
	 */
	static final java.util.Set<HabitatBiome> F_FAR = java.util.EnumSet.of(HabitatBiome.LOWLAND_BEECH_FOREST);
	static final java.util.Set<String> NEAR_STEP_F = java.util.Set.of(
			"gameplay managed old_growth fresh_pine_managed_old_growth fresh_pine_forest -1695 -1303");
	static final int NEAR_LEAST = 64;

	@Test
	@Tag("slow")
	void slicePlotsAndPlacesLieFarFromTheForestsOfTheStepsF() throws IOException {
		int far = 176; // SliceEqualityTest.FAR
		List<String> near = new ArrayList<>();
		List<int[]> lines = new ArrayList<>();
		List<String> names = new ArrayList<>();
		List<LandscapeScale> scales = new ArrayList<>();
		int reportedNear = 0;
		for (Plot p : read()) {
			// Step DR0: the plots of the mixed forests (M3_FORESTS) lie in the forests the steps F left as they were.
			if (!planned(p.biome())) {
				lines.add(new int[] {p.x(), p.z(), p.x(), p.z()});
				names.add(p.line());
				scales.add(p.scale());
			}
		}
		for (SliceSitesTest.Place p : SliceSitesTest.read()) {
			if (p.transect() || !F_FORESTS.contains(p.biome())) {
				lines.add(new int[] {p.x(), p.z(), p.transect() ? p.x2() : p.x(), p.transect() ? p.z2() : p.z()});
				names.add(p.scale().id() + " " + p.name());
				scales.add(p.scale());
			}
		}
		for (HabitatClassifier.Mode mode : HabitatClassifier.Mode.values()) {
			java.util.Map<LandscapeScale, HabitatTargets.World> worlds = new java.util.HashMap<>();
			for (int i = 0; i < lines.size(); i++) {
				int[] l = lines.get(i);
				var w = worlds.computeIfAbsent(scales.get(i), sc -> PolishForestsCommandsTest.world(sc, mode));
				int reach = far + 50;
				int steps = (int) Math.ceil(Math.hypot(l[2] - l[0], l[3] - l[1]) / 8) + 1;
				int side = 2 * reach / 4 + 1;
				// The least Chebyshev distance of a column of a forest of the steps F from the plot's square (the line): the
				// forests checked (step F1) and those reported (step F2) in one pass, packed as checked * 2^20 + reported.
				long packed = java.util.stream.IntStream.range(0, steps * side * side).parallel().mapToLong(k -> {
					int s = k / (side * side);
					double t = steps == 1 ? 0 : (double) s / (steps - 1);
					int dx = -reach + 4 * ((k % (side * side)) / side);
					int dz = -reach + 4 * (k % side);
					int x = (int) Math.round(l[0] + (l[2] - l[0]) * t) + dx;
					int z = (int) Math.round(l[1] + (l[3] - l[1]) * t) + dz;
					HabitatBiome b = pl.polishforests.worldgen.habitat.Habitat.biome(w.code(x, z));
					long d = Math.max(0, Math.max(Math.abs(dx), Math.abs(dz)) - 50);
					long none = (1L << 20) - 1;
					return (F_FAR.contains(b) ? d : none) << 20 | (F_FORESTS.contains(b) && !F_FAR.contains(b) ? d : none);
				}).reduce((a, b) -> Math.min(a >>> 20, b >>> 20) << 20 | Math.min(a & 0xFFFFF, b & 0xFFFFF)).orElse(-1L);
				int nearest = packed < 0 || (packed >>> 20) == 0xFFFFF ? Integer.MAX_VALUE : (int) (packed >>> 20);
				int reported = packed < 0 || (packed & 0xFFFFF) == 0xFFFFF ? Integer.MAX_VALUE : (int) (packed & 0xFFFFF);
				if (nearest <= (NEAR_STEP_F.contains(names.get(i)) ? NEAR_LEAST : far)) {
					near.add(mode + " " + names.get(i) + ": a column of a forest of the steps F " + nearest + " blocks from the square");
				}
				if (reported <= far) {
					System.out.println("[plots] near step F2: " + mode + " " + names.get(i) + ": " + reported + " blocks");
					reportedNear++;
				}
			}
		}
		System.out.println("[plots] slice plots and places within " + far + " blocks of the alder carr or the ash-alder forest: "
				+ reportedNear + " (step F2, reported; their rows of the card are compared in the game)");
		assertTrue(near.isEmpty(), String.join(System.lineSeparator(), near));
	}

	private static long count(List<Plot> plots, HabitatBiome biome, boolean natural, AgeClass age) {
		return plots.stream().filter(p -> p.biome() == biome && p.natural() == natural && p.age() == age).count();
	}

	// ------------------------------------------------------------------ the search

	@Test
	@EnabledIfSystemProperty(named = "polishforests.slice.plots.find", matches = "true")
	void findPlots() throws IOException {
		List<String> lines = new ArrayList<>();
		lines.add("# Sample plots of the norms card by stand (step V9, docs/04-pionowy-wycinek.md §6), seed 20260927, managed share");
		lines.add("# 85%. Written by ./gradlew test --tests '*SlicePlotsTest*' -PfindSlicePlots, checked by SlicePlotsTest, read by");
		lines.add("# the in-game test -Pgametest=slice. Columns: scale, stand kind, age class (any or the class of a plot of one");
		lines.add("# age class), name, biome and the center x z of a 100 x 100 block square of the biome in stands of that kind.");
		// Step F4 (-PfindSlicePlotsKeep): the plots of the table are kept, and only the forests without a plot in a scale are
		// searched (in the same order, so the result is that of a full search: a search sees the plots chosen before it).
		List<Plot> kept = Boolean.getBoolean("polishforests.slice.plots.keep") ? read() : List.of();
		for (LandscapeScale scale : List.of(LandscapeScale.REALISTIC, LandscapeScale.GAMEPLAY)) {
			List<SliceSitesTest.Place> sites = SliceSitesTest.read().stream().filter(p -> p.scale() == scale && !p.transect()).toList();
			List<Plot> chosen = new ArrayList<>();
			// Step TT4: the Tatra plots apart (kept below, after the forests of the steps F).
			List<Plot> keptHere = kept.stream().filter(p -> p.scale() == scale && !tatra(p)).toList();
			ForestStandMap map = new ForestStandMap(PolishForestsCommandsTest.SEED, scale.local(), MANAGED_SHARE);
			HabitatTargets.World natural = PolishForestsCommandsTest.world(scale, HabitatClassifier.Mode.NATURAL);
			HabitatTargets.World presentDay = PolishForestsCommandsTest.world(scale, HabitatClassifier.Mode.PRESENT_DAY);
			for (HabitatBiome biome : List.of(HabitatBiome.OAK_HORNBEAM_FOREST, HabitatBiome.FRESH_PINE_FOREST)) {
				String prefix = biome == HabitatBiome.OAK_HORNBEAM_FOREST ? "oak_hornbeam" : "fresh_pine";
				List<int[]> origins = sites.stream().filter(p -> p.biome() == biome).map(p -> new int[] {p.x(), p.z()}).toList();
				List<Object[]> wanted = new ArrayList<>();
				wanted.add(new Object[] {true, null, prefix + "_natural_1"});
				wanted.add(new Object[] {true, null, prefix + "_natural_2"});
				if (biome == HabitatBiome.OAK_HORNBEAM_FOREST) {
					wanted.add(new Object[] {false, null, prefix + "_managed_1"});
					wanted.add(new Object[] {false, null, prefix + "_managed_2"});
				} else {
					for (AgeClass age : AgeClass.values()) {
						wanted.add(new Object[] {false, age, prefix + "_managed_" + age.name().toLowerCase(Locale.ROOT)});
					}
				}
				int k = 0;
				for (Object[] w : wanted) {
					int[] origin = origins.get(k++ % origins.size());
					Plot old = keptHere.stream().filter(q -> q.name().equals(w[2])).findFirst().orElse(null);
					int[] at = old != null ? new int[] {old.x(), old.z()}
							: search(map, natural, presentDay, biome, (Boolean) w[0], (AgeClass) w[1], origin, chosen, scale);
					Plot p = new Plot(scale, (Boolean) w[0], (AgeClass) w[1], (String) w[2], biome, at[0], at[1]);
					chosen.add(p);
					lines.add(p.line());
					System.out.println("[plots] " + p.line());
				}
			}
			// The pole stage of the oak-hornbeam forest (review of V9, round 1), searched last so the plots above keep their
			// places: managed (norm of the a1 height of the pole stage) and natural (for the record: the card describes old
			// growth; only in the realistic scale: in the gameplay one the natural pole-stage stands, a seventh of the natural
			// ones, are too small for a plot of 1 ha within reach of the sites).
			List<int[]> origins = sites.stream().filter(p -> p.biome() == HabitatBiome.OAK_HORNBEAM_FOREST).map(p -> new int[] {p.x(), p.z()})
					.toList();
			int k = 0;
			for (boolean wantNatural : scale == LandscapeScale.REALISTIC ? new boolean[] {false, true} : new boolean[] {false}) {
				String name = "oak_hornbeam_" + (wantNatural ? "natural" : "managed") + "_pole_stage";
				Plot old = keptHere.stream().filter(q -> q.name().equals(name)).findFirst().orElse(null);
				int[] origin = origins.get(k++ % origins.size());
				int[] at = old != null ? new int[] {old.x(), old.z()}
						: search(map, natural, presentDay, HabitatBiome.OAK_HORNBEAM_FOREST, wantNatural, AgeClass.POLE_STAGE, origin, chosen,
								scale);
				Plot p = new Plot(scale, wantNatural, AgeClass.POLE_STAGE, name, HabitatBiome.OAK_HORNBEAM_FOREST, at[0], at[1]);
				chosen.add(p);
				lines.add(p.line());
				System.out.println("[plots] " + p.line());
			}
			// Step F1: the forests of the planner beyond the slice, two natural and two managed plots each, around the places
			// of the forest nearest to a ring of origins (present-day mode, the rings of the slice sites' search), the first
			// place with a plot of the kind winning.
			for (HabitatBiome biome : java.util.stream.Stream.concat(F_FORESTS.stream(), M3_FORESTS.stream()).toList()) {
				String prefix = prefix(biome);
				List<Plot> keptForest = keptHere.stream().filter(q -> q.biome() == biome).toList();
				if (!keptForest.isEmpty()) {
					for (Plot p : keptForest) {
						chosen.add(p);
						lines.add(p.line());
						System.out.println("[plots] kept " + p.line());
					}
					continue;
				}
				List<int[]> from = origins(presentDay, biome, scale);
				for (boolean wantNatural : new boolean[] {true, false}) {
					if (F_MISSING.contains(scale.id() + " " + biome.id() + (wantNatural ? " natural" : " managed"))) {
						System.out.println("[plots] " + scale.id() + " " + biome.id() + (wantNatural ? " natural" : " managed")
								+ ": none (F_MISSING)");
						continue;
					}
					for (int n = 1; n <= 2; n++) {
						String name = prefix + (wantNatural ? "_natural_" : "_managed_") + n;
						int[] at;
						try {
							at = searchAround(map, natural, presentDay, biome, wantNatural, from, chosen, scale);
						} catch (AssertionError e) {
							// Written without the plot; the check of the table names the kind missing outside F_MISSING.
							System.out.println("[plots] missing " + scale.id() + " " + name + ": " + e.getMessage());
							break;
						}
						Plot p = new Plot(scale, wantNatural, null, name, biome, at[0], at[1]);
						chosen.add(p);
						lines.add(p.line());
						System.out.println("[plots] " + p.line());
					}
				}
			}
			// Step TT4: the plots of the spruce-stone pine forest of the Tatras, last (gameplay scale, a world with the Tatras).
			if (scale == LandscapeScale.GAMEPLAY) {
				tatraPlots(scale, kept, chosen, lines);
			}
		}
		// Step TT5: the realistic plots of the spruce-stone pine forest after the gameplay ones (the massif lies 1182 km from
		// the other realistic plots, so only the two of them keep apart).
		tatraPlots(LandscapeScale.REALISTIC, kept, new ArrayList<>(), lines);
		Path file = Path.of(System.getProperty("polishforests.slice.plots.file"));
		Files.writeString(file, String.join("\n", lines) + "\n", StandardCharsets.UTF_8);
	}

	/**
	 * The places of a forest nearest to a ring of origins ({@link HabitatTargets#locate} in the present-day mode, rings of
	 * 1,500 or 400 blocks as the slice sites' search, 30 or 12 rings), without repeats within 600 blocks (step F1).
	 */
	private static List<int[]> origins(HabitatTargets.World presentDay, HabitatBiome biome, LandscapeScale scale) {
		double step = scale == LandscapeScale.REALISTIC ? 1_500 : 400;
		List<int[]> out = new ArrayList<>();
		// Step F3: the upland and mountain forests lie far from the center of the world (the uplands and the Carpathians),
		// where each search of the rings around the center is a long lattice search; their rings lie around the forest's
		// nearest place to the center instead (the same spacing, 8 or 4 rings), so the searches stay short.
		double cx = 0;
		double cz = 0;
		if (AROUND_FIRST_HIT.contains(biome)) {
			double[] first = HabitatTargets.locate(presentDay, biome, 0, 0, () -> false);
			if (first != null) {
				cx = first[0];
				cz = first[1];
			}
		}
		int rings = AROUND_FIRST_HIT.contains(biome) ? scale == LandscapeScale.REALISTIC ? 8 : 4
				: scale == LandscapeScale.REALISTIC ? 30 : 12;
		for (int ring = 0; ring <= rings; ring++) {
			for (int k = 0; k < (ring == 0 ? 1 : 8); k++) {
				double a = Math.PI / 4 * k + ring * 0.37;
				double[] hit = HabitatTargets.locate(presentDay, biome, cx + ring * step * Math.cos(a), cz + ring * step * Math.sin(a),
						() -> false);
				if (hit != null && out.stream().allMatch(o -> Math.hypot(o[0] - hit[0], o[1] - hit[1]) >= 600)) {
					out.add(new int[] {(int) Math.round(hit[0]), (int) Math.round(hit[1])});
				}
			}
		}
		return out;
	}

	/** The first plot of the kind found around the origins in turn (rings of up to 1,200 or 600 blocks; step F1). */
	private static int[] searchAround(ForestStandMap map, HabitatTargets.World natural, HabitatTargets.World presentDay,
			HabitatBiome biome, boolean wantNatural, List<int[]> origins, List<Plot> chosen, LandscapeScale scale) {
		int rings = scale == LandscapeScale.REALISTIC ? 60 : 30;
		for (int[] origin : origins) {
			int[] at = search(map, natural, presentDay, biome, wantNatural, null, origin, chosen, scale, rings);
			if (at != null) {
				return at;
			}
		}
		throw new AssertionError("no plot of " + biome.id() + (wantNatural ? " natural" : " managed") + " around " + origins.size()
				+ " places of the forest");
	}

	/** The nearest plot center to the origin (on a grid of 20 blocks, in rings) that passes the checks. */
	private static int[] search(ForestStandMap map, HabitatTargets.World natural, HabitatTargets.World presentDay, HabitatBiome biome,
			boolean wantNatural, AgeClass age, int[] origin, List<Plot> chosen, LandscapeScale scale) {
		int[] at = search(map, natural, presentDay, biome, wantNatural, age, origin, chosen, scale,
				scale == LandscapeScale.REALISTIC ? 300 : 120);
		if (at == null) {
			throw new AssertionError("no plot of " + biome.id() + (wantNatural ? " natural" : " managed " + age) + " near " + origin[0]
					+ ", " + origin[1]);
		}
		return at;
	}

	/**
	 * Step TT4: the nearest Tatra plot center to {@link #TATRA_ORIGIN} (on a grid of 20 blocks, in {@link #TATRA_RINGS}
	 * rings) in the spruce-stone pine forest of a world with the Tatras, in natural stands (the park), at least
	 * {@value #MIN_APART} blocks from the plots chosen before.
	 */
	private static int[] searchTatra(LandscapeScale scale, List<Plot> chosen) {
		int[] origin = scale == LandscapeScale.REALISTIC ? TATRA_ORIGIN_REAL : TATRA_ORIGIN;
		HabitatTargets.World natural = world(scale, HabitatClassifier.Mode.NATURAL, true);
		HabitatTargets.World presentDay = world(scale, HabitatClassifier.Mode.PRESENT_DAY, true);
		ForestStandMap map = new ForestStandMap(PolishForestsCommandsTest.SEED, scale.local(), MANAGED_SHARE).withPark(natural.model()::tatraPark);
		int step = 20;
		double best = 0;
		int[] bestAt = null;
		for (int r = 0; r <= TATRA_RINGS; r++) {
			for (int a = -r; a <= r; a++) {
				for (int b = -r; b <= r; b++) {
					if (Math.max(Math.abs(a), Math.abs(b)) != r) {
						continue;
					}
					int x = origin[0] + a * step;
					int z = origin[1] + b * step;
					if (chosen.stream().anyMatch(p -> Math.hypot(p.x() - x, p.z() - z) < (tatra(p) ? TATRA_APART : MIN_APART))
							|| ForestNorms.siteOf(natural.code(x, z)) != ForestNorms.Site.STONE_PINE
							|| ForestNorms.siteOf(presentDay.code(x, z)) != ForestNorms.Site.STONE_PINE
							|| standShare(map, true, null, x, z) < MIN_STAND + 0.05) {
						continue;
					}
					double share = Math.min(stonePineShare(natural, x, z), stonePineShare(presentDay, x, z));
					if (share > best) {
						best = share;
						bestAt = new int[] {x, z};
					}
					if (stonePineProblem(natural, x, z) == null && stonePineProblem(presentDay, x, z) == null
							&& tatraBiomeShare(natural, HabitatBiome.MONTANE_SPRUCE_FOREST, x, z) >= MIN_BIOME
							&& tatraBiomeShare(presentDay, HabitatBiome.MONTANE_SPRUCE_FOREST, x, z) >= MIN_BIOME) {
						System.out.printf(Locale.ROOT, "[plots] Tatra plot at %d %d: %.1f%% forest columns of the spruce-stone pine forest%n", x,
								z, 100 * share);
						return new int[] {x, z};
					}
				}
			}
		}
		throw new AssertionError("no plot of the spruce-stone pine forest within " + TATRA_RINGS * 20 + " blocks of " + origin[0] + ", "
				+ origin[1] + String.format(Locale.ROOT, " (best square %.1f%% at %s)", 100 * best, java.util.Arrays.toString(bestAt)));
	}

	/**
	 * Step TT4 (TT5: per scale): the {@value #TATRA_PLOTS} plots of the spruce-stone pine forest of the scale, kept from the
	 * table or searched ({@link #searchTatra}), added to the lines.
	 */
	static void tatraPlots(LandscapeScale scale, List<Plot> kept, List<Plot> chosen, List<String> lines) {
		List<Plot> keptTatra = kept.stream().filter(q -> tatra(q) && q.scale() == scale).toList();
		for (int n = 1; n <= TATRA_PLOTS; n++) {
			String name = TATRA_PREFIX + "stone_pine_natural_" + n;
			Plot old = keptTatra.stream().filter(q -> q.name().equals(name)).findFirst().orElse(null);
			int[] at = old != null ? new int[] {old.x(), old.z()} : searchTatra(scale, chosen);
			Plot p = new Plot(scale, true, null, name, HabitatBiome.MONTANE_SPRUCE_FOREST, at[0], at[1]);
			chosen.add(p);
			lines.add(p.line());
			System.out.println("[plots] " + p.line());
		}
	}

	/** {@link #search} within the given rings; null when none passes. */
	private static int[] search(ForestStandMap map, HabitatTargets.World natural, HabitatTargets.World presentDay, HabitatBiome biome,
			boolean wantNatural, AgeClass age, int[] origin, List<Plot> chosen, LandscapeScale scale, int rings) {
		int step = 20;
		for (int r = 0; r <= rings; r++) {
			for (int a = -r; a <= r; a++) {
				for (int b = -r; b <= r; b++) {
					if (Math.max(Math.abs(a), Math.abs(b)) != r) {
						continue;
					}
					int x = origin[0] + a * step;
					int z = origin[1] + b * step;
					if (Math.hypot(x, z) < SliceSitesTest.MIN_ORIGIN) {
						continue;
					}
					boolean free = chosen.stream().allMatch(p -> Math.hypot(p.x() - x, p.z() - z) >= MIN_APART);
					if (!free || standShare(map, wantNatural, age, x, z) < MIN_STAND + 0.05
							|| !wantNatural && standShare(map, false, null, x, z) < 1) {
						continue;
					}
					if (siteProblem(natural, biome, x, z) == null && siteProblem(presentDay, biome, x, z) == null
							&& SliceSitesTest.shares(natural, biome, x, z)[0] >= minBiome(scale, biome)
							&& SliceSitesTest.shares(presentDay, biome, x, z)[0] >= minBiome(scale, biome)) {
						return new int[] {x, z};
					}
				}
			}
		}
		return null;
	}
}
