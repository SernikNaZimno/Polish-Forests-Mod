package pl.polishforests.command;

import static org.junit.jupiter.api.Assertions.assertTrue;

import java.io.IOException;
import java.util.ArrayList;
import java.util.EnumSet;
import java.util.List;
import java.util.Map;
import java.util.Set;
import org.junit.jupiter.api.Test;
import pl.polishforests.gametest.TerrainBlocks;
import pl.polishforests.worldgen.feature.plan.ForestBlend;
import pl.polishforests.worldgen.feature.plan.StandCensusSimulationTest;
import pl.polishforests.worldgen.habitat.HabitatBiome;
import pl.polishforests.worldgen.landscape.LandscapeScale;
import pl.polishforests.worldgen.norms.ForestNorms;
import pl.polishforests.worldgen.tree.StandComposition;
import pl.polishforests.worldgen.tree.StandProfile;

/**
 * Step DR0 of docs/05-m3-drzewa.md (item 5, DP-11, DP-152): every forest of the tree stand ({@link ForestBlend#FORESTS}) is
 * complete in the tests: a stand profile ({@link StandProfile#of}), the natural and the managed column of the norms card
 * ({@link ForestNorms.Forest}), in each scale and stand kind the plots of the card in the game ({@code slice_plots.txt})
 * or the card from the simulation only ({@code StandCensusSimulationTest}) with the reason ({@link SlicePlotsTest#F_MISSING}
 * or {@link #SIMULATION_ONLY}), and an area of the determinism test of its group or the reason ({@link #WINDOWS},
 * {@link #NO_WINDOW}). Every site variant of the card ({@link ForestNorms.Site}) is in the simulation (DP-137: the sycamore
 * ravine forest has no plot in the game, its norms are checked by the simulation only). A forest, a column or a site
 * variant of steps DR1-DR8 fails here until it has all of these. Step DR1: every composition type of the managed stands
 * ({@link StandComposition}) has a column of the card ({@link ForestNorms.Forest#of(HabitatBiome, boolean,
 * StandComposition)}), simulated, with plots in the game or the reason ({@link #COMPOSITION_SIMULATION_ONLY}).
 */
class ForestCompletenessTest {
	/** Forests without a managed column, with the reason. */
	static final Map<HabitatBiome, String> NO_MANAGED = Map.of(HabitatBiome.DWARF_PINE_SCRUB,
			"the dwarf pine scrub above the timberline is not managed (step F6, protected in the Tatra and the Beskid parks)");
	/** Forests whose card comes from the simulation only, in both scales and stand kinds, with the reason. */
	static final Map<HabitatBiome, String> SIMULATION_ONLY = Map.of(HabitatBiome.DWARF_PINE_SCRUB,
			"the scrub stands of the planner of step F6 are checked by StandCensusSimulationTest (SlicePlotsTest.F_FORESTS)");
	/** The area of the determinism test of a forest's group ({@link TerrainBlocks#AREA_NAMES}). */
	static final Map<HabitatBiome, String> WINDOWS = Map.ofEntries(Map.entry(HabitatBiome.FRESH_PINE_FOREST, "fresh_pine"),
			Map.entry(HabitatBiome.OAK_HORNBEAM_FOREST, "oak_hornbeam"), Map.entry(HabitatBiome.LOWLAND_BEECH_FOREST, "lowland_beech"),
			// Step F2: the alder carr and the ash-alder forest, one group of the planner.
			Map.entry(HabitatBiome.ALDER_CARR, "alder_carr"), Map.entry(HabitatBiome.ASH_ALDER_FOREST, "alder_carr"),
			Map.entry(HabitatBiome.UPLAND_FIR_FOREST, "upland_fir"), Map.entry(HabitatBiome.MONTANE_BEECH_FOREST, "montane_beech"),
			Map.entry(HabitatBiome.DRY_PINE_FOREST, "dry_pine"), Map.entry(HabitatBiome.MOIST_PINE_FOREST, "moist_pine"),
			Map.entry(HabitatBiome.BOG_WOODLAND, "bog_woodland"), Map.entry(HabitatBiome.COASTAL_PINE_FOREST, "coastal_pine"),
			// Step F5: the floodplain area holds the elm-ash and the willow-poplar forest.
			Map.entry(HabitatBiome.ELM_ASH_FOREST, "floodplain"), Map.entry(HabitatBiome.WILLOW_POPLAR_FOREST, "floodplain"),
			Map.entry(HabitatBiome.MONTANE_SPRUCE_FOREST, "montane_spruce"), Map.entry(HabitatBiome.GRAY_ALDER_FOREST, "gray_alder"),
			Map.entry(HabitatBiome.DWARF_PINE_SCRUB, "dwarf_pine"));
	/** Forests without an area of the determinism test, with the reason. */
	static final Map<HabitatBiome, String> NO_WINDOW = Map.of(
			HabitatBiome.MIXED_PINE_FOREST, "the M2 palette of the slice transect (the path of the fresh_pine and oak_hornbeam areas); "
					+ "its own area with its composition types (DR2, DR3)",
			HabitatBiome.MIXED_FOREST, "the M2 palette of the slice transect (the path of the fresh_pine and oak_hornbeam areas); "
					+ "its own area with its composition types (DR2, DR3)");

	/**
	 * Step DR1 (decision DR1-h of docs/00 H.4): the composition types whose card comes from the simulation only, with the
	 * reason; the plots of their own wait for the search by stand type of the slice plots (CP-M3-1).
	 */
	static final Map<StandComposition, String> COMPOSITION_SIMULATION_ONLY = Map.of(
			StandComposition.BIRCH, "the plots of slice_plots.txt are chosen by biome, not by stand type (DR1-h, CP-M3-1)",
			StandComposition.PINE_PLANTED, "present-day mode only; the slice plots are of the natural mode (DR1-h, CP-M3-1)",
			StandComposition.SPRUCE_PLANTED, "present-day mode only; the slice plots are of the natural mode (DR1-h, CP-M3-1)");

	@Test
	void everyForestIsCompleteInTheTests() throws IOException {
		List<SlicePlotsTest.Plot> plots = SlicePlotsTest.read();
		List<String> names = List.of(TerrainBlocks.AREA_NAMES);
		Set<ForestNorms.Forest> simulated = EnumSet.noneOf(ForestNorms.Forest.class);
		Set<ForestNorms.Site> simulatedSites = EnumSet.noneOf(ForestNorms.Site.class);
		for (StandCensusSimulationTest.Variant v : StandCensusSimulationTest.variants()) {
			simulated.add(v.forest());
			ForestNorms.Site site = StandCensusSimulationTest.siteOf(v);
			if (site != null) {
				simulatedSites.add(site);
			}
		}
		List<String> problems = new ArrayList<>();
		StringBuilder report = new StringBuilder();
		for (HabitatBiome b : ForestBlend.FORESTS) {
			StandProfile profile = StandProfile.of(b);
			if (!StandProfile.all().contains(profile)) {
				problems.add(b.id() + ": a stand profile outside StandProfile.ALL");
			}
			for (boolean natural : new boolean[] {true, false}) {
				ForestNorms.Forest column = ForestNorms.Forest.of(b, natural);
				String kind = natural ? "natural" : "managed";
				if (column == null) {
					if (natural || !NO_MANAGED.containsKey(b)) {
						problems.add(b.id() + ": no " + kind + " column of the norms card");
					}
					continue;
				}
				if (!simulated.contains(column)) {
					problems.add(b.id() + ": the " + kind + " column is not in StandCensusSimulationTest");
				}
				for (LandscapeScale scale : List.of(LandscapeScale.REALISTIC, LandscapeScale.GAMEPLAY)) {
					long n = plots.stream().filter(p -> p.scale() == scale && p.biome() == b && p.natural() == natural).count();
					String key = scale.id() + " " + b.id() + " " + kind;
					boolean simulationOnly = SlicePlotsTest.F_MISSING.contains(key) || SIMULATION_ONLY.containsKey(b);
					report.append(String.format(java.util.Locale.ROOT, "%n    %-48s %s", key, n > 0 ? n + " plots" : simulationOnly
							? "simulation only" : "NONE"));
					if (n == 0 && !simulationOnly) {
						problems.add(key + ": no plot of the card and no reason (SlicePlotsTest.F_MISSING, SIMULATION_ONLY)");
					}
				}
			}
			String window = WINDOWS.get(b);
			if (window == null && !NO_WINDOW.containsKey(b)) {
				problems.add(b.id() + ": no area of the determinism test and no reason");
			}
			if (window != null && !names.contains(window)) {
				problems.add(b.id() + ": the area " + window + " is not an area of the determinism test");
			}
		}
		// Step DR1: the composition types of the managed stands.
		for (StandComposition type : StandComposition.values()) {
			if (type == StandComposition.BASIC) {
				continue;
			}
			ForestNorms.Forest column = null;
			for (HabitatBiome b : ForestBlend.FORESTS) {
				if (StandComposition.share(b, type) > 0) {
					ForestNorms.Forest c = ForestNorms.Forest.of(b, false, type);
					if (c == null || c.composition() != type) {
						problems.add(b.id() + " " + type.id() + ": no column of the norms card");
					}
					column = c;
				}
			}
			if (column == null) {
				problems.add(type.id() + ": grows in no forest of the tree stand");
				continue;
			}
			if (!simulated.contains(column)) {
				problems.add(type.id() + ": the column is not in StandCensusSimulationTest");
			}
			String reason = COMPOSITION_SIMULATION_ONLY.get(type);
			report.append(String.format(java.util.Locale.ROOT, "%n    %-48s %s", "stand " + type.id(), reason != null ? "simulation only"
					: "NONE"));
			if (reason == null) {
				problems.add(type.id() + ": no plot of the card and no reason (COMPOSITION_SIMULATION_ONLY)");
			}
		}
		// Step DR3: the young stages of the managed stands, a column each, simulated by YoungStandPlanTest (no plot of the
		// slice plots: the plots are chosen by biome, not by stage, as the composition types, CP-M3-1).
		for (pl.polishforests.worldgen.tree.AgeClass young : pl.polishforests.worldgen.tree.AgeClass.young()) {
			ForestNorms.Forest column = ForestNorms.Forest.ofYoung(young);
			if (column == null || column.natural() || ForestNorms.Forest.of(column.biome(), false) == column) {
				problems.add(young.id() + ": no column of the norms card of its own");
			}
			report.append(String.format(java.util.Locale.ROOT, "%n    %-48s %s", "stage " + young.id(), "simulation only (YoungStandPlanTest)"));
		}
		for (ForestNorms.Site site : ForestNorms.Site.values()) {
			if (!simulatedSites.contains(site)) {
				problems.add("the site variant " + site + " is not in StandCensusSimulationTest");
			}
		}
		System.out.println("[completeness] the card by forest, scale and stand kind:" + report);
		assertTrue(problems.isEmpty(), String.join("\n", problems));
	}
}
