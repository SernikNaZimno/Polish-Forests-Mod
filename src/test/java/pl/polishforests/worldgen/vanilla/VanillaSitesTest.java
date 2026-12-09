package pl.polishforests.worldgen.vanilla;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNotEquals;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.util.EnumMap;
import java.util.EnumSet;
import java.util.LinkedHashSet;
import java.util.Map;
import java.util.Set;
import org.junit.jupiter.api.Test;
import pl.polishforests.worldgen.feature.plan.ForestBlend;
import pl.polishforests.worldgen.habitat.ForestSiteType;
import pl.polishforests.worldgen.habitat.Habitat;
import pl.polishforests.worldgen.habitat.HabitatBiome;
import pl.polishforests.worldgen.habitat.LandCover;

/** Step DR4R, stage 2: the site forests of the world type "Default + Polish Forests" ({@link VanillaSites}). */
class VanillaSitesTest {
	@Test
	void theSiteForestsAndTheReplacementsAreTheEighteenForests() {
		Set<HabitatBiome> all = new LinkedHashSet<>(VanillaForests.REPLACEMENTS.values());
		for (HabitatBiome b : VanillaSites.FORESTS) {
			assertTrue(b.isForest(), b.id());
			assertFalse(VanillaForests.REPLACEMENTS.containsValue(b), b.id() + ": a site forest replaces no vanilla forest");
			assertTrue(all.add(b), b.id() + " twice");
		}
		assertEquals(Set.of(ForestBlend.FORESTS), all);
		assertEquals(18, all.size());
		assertEquals(all, Set.copyOf(VanillaForests.presentBiomes()));
		assertEquals(VanillaSites.FORESTS, VanillaForests.presentBiomes().subList(8, 18));
	}

	@Test
	void theSiteForestsHaveCanonicalForestCodes() {
		for (HabitatBiome b : VanillaSites.FORESTS) {
			assertTrue(VanillaForests.present(b), b.id());
			assertTrue(VanillaForests.site(b), b.id());
			int code = VanillaForests.code(b);
			assertEquals(b, Habitat.biome(code), b.id());
			assertEquals(LandCover.forBiome(b), Habitat.cover(code), b.id());
			assertNotEquals(LandCover.OPEN, Habitat.cover(code), b.id());
			assertNotEquals(ForestSiteType.NONE, Habitat.siteType(code), b.id());
			assertTrue(VanillaForests.forestCode(code), b.id() + ": a forest column, not blocked, with its dispatchers");
			assertTrue(VanillaForestWorld.forest(code), b.id());
			// The stand of the same forest on a vanilla wooded biome (stage 1) stays told from it.
			assertNotEquals(VanillaForests.standCode(b), code, b.id());
			assertFalse(VanillaForests.forestCode(VanillaForests.standCode(b)), b.id());
		}
		for (HabitatBiome b : VanillaForests.REPLACEMENTS.values()) {
			assertFalse(VanillaForests.site(b), b.id());
		}
	}

	@Test
	void theHostsAreThePlainsTheHillsTheSlopesAndThePineAndBroadleavedForests() {
		assertEquals(VanillaSites.Host.PLAINS, VanillaSites.host("plains"));
		assertEquals(VanillaSites.Host.PLAINS, VanillaSites.host("sunflower_plains"));
		assertEquals(VanillaSites.Host.WINDSWEPT, VanillaSites.host("windswept_hills"));
		assertEquals(VanillaSites.Host.MOUNTAIN, VanillaSites.host("meadow"));
		assertEquals(VanillaSites.Host.SLOPE, VanillaSites.host("snowy_slopes"));
		for (String other : new String[] {"desert", "savanna", "jungle", "river", "beach", "stony_peaks", "swamp", "forest", "taiga"}) {
			assertNull(VanillaSites.host(other), other + ": no host (the replaced forests are hosts by their habitat biome)");
		}
		assertEquals(VanillaSites.Host.PINE, VanillaSites.host(HabitatBiome.MIXED_PINE_FOREST));
		assertEquals(VanillaSites.Host.PINE, VanillaSites.host(HabitatBiome.FRESH_PINE_FOREST));
		assertEquals(VanillaSites.Host.BROADLEAF, VanillaSites.host(HabitatBiome.OAK_HORNBEAM_FOREST));
		assertEquals(VanillaSites.Host.WINDSWEPT, VanillaSites.host(HabitatBiome.MONTANE_BEECH_FOREST));
		assertNull(VanillaSites.host(HabitatBiome.ALDER_CARR));
		// A site forest is no host, so the rule is idempotent.
		for (HabitatBiome b : VanillaSites.FORESTS) {
			assertNull(VanillaSites.host(b), b.id());
		}
	}

	@Test
	void theBaseHeightOfTheGlobalOffsetIsTheSeaLevel() {
		// The vanilla depth at Y 316 of a terrain at the global offset −0.50375.
		double gradient = 1.5 - 3.0 * (316 + 64) / 384.0;
		assertEquals(63.52, VanillaSites.baseHeight(gradient - 0.50375, 316), 1e-9);
		assertEquals(191.52, VanillaSites.baseHeight(gradient + 0.49625, 316), 1e-9);
		// The same terrain read at another Y.
		double low = 1.5 - 3.0 * (64 + 64) / 384.0;
		assertEquals(63.52, VanillaSites.baseHeight(low - 0.50375, 64), 1e-9);
	}

	/**
	 * Every site forest grows somewhere in the space of the vanilla climate: a scan of the parameters the vanilla builder uses,
	 * the noises from −1 to 1. The shares are a property of the rules, reported for the minor choices.
	 */
	@Test
	void everySiteForestGrowsInTheClimateOfTheVanillaWorld() {
		Map<HabitatBiome, Integer> found = new EnumMap<>(HabitatBiome.class);
		double[] steps = {-0.7, -0.3, -0.15, 0, 0.2, 0.5, 0.8};
		double[] weird = {0, 0.06, 0.08, 0.1, 0.13, 0.2, 0.4, 0.8};
		double[] heights = {64, 72, 80, 95, 120, 160};
		double[] noise = {-0.6, 0, 0.6};
		for (VanillaSites.Host host : VanillaSites.Host.values()) {
			for (double t : steps) {
				for (double h : steps) {
					for (double c : steps) {
						for (double e : steps) {
							for (double w : weird) {
								for (double y : heights) {
									for (double band : noise) {
										for (double patch : noise) {
											HabitatBiome s = VanillaSites.site(host, t, h, c, e, w, y, band, patch);
											if (s != null) {
												assertTrue(VanillaSites.FORESTS.contains(s), s.id());
												found.merge(s, 1, Integer::sum);
											}
										}
									}
								}
							}
						}
					}
				}
			}
		}
		assertEquals(EnumSet.copyOf(VanillaSites.FORESTS), found.keySet(), "site forests the rules give: " + found);
	}

	@Test
	void theRiverBanksCarryTheFloodplainForestsByTheirTerrace() {
		// A temperate lowland bank of a vanilla river (|weirdness| just above 0.05): willows and poplars nearest the water,
		// then the elm-ash forest of the outer terrace, then the forest or the plains again.
		assertEquals(HabitatBiome.WILLOW_POPLAR_FOREST, VanillaSites.site(VanillaSites.Host.PLAINS, 0.3, 0, 0.2, 0, 0.06, 70, 0, 0));
		assertEquals(HabitatBiome.ELM_ASH_FOREST, VanillaSites.site(VanillaSites.Host.BROADLEAF, 0.3, 0, 0.2, 0, -0.1, 70, 0, 0));
		assertNull(VanillaSites.site(VanillaSites.Host.BROADLEAF, 0.3, 0, 0.2, 0, 0.2, 70, 0, 0));
		// The same bank in the cool lowlands or the uplands: the ash-alder forest; in the mountains the gray alder forest.
		assertEquals(HabitatBiome.ASH_ALDER_FOREST, VanillaSites.site(VanillaSites.Host.PLAINS, -0.3, 0, 0.2, 0, 0.06, 70, 0, 0));
		assertEquals(HabitatBiome.ASH_ALDER_FOREST, VanillaSites.site(VanillaSites.Host.PLAINS, 0.3, 0, 0.2, 0, 0.06, 95, 0, 0));
		assertEquals(HabitatBiome.GRAY_ALDER_FOREST, VanillaSites.site(VanillaSites.Host.MOUNTAIN, -0.3, 0, 0.4, 0, 0.06, 140, 0, 0));
		assertEquals(HabitatBiome.GRAY_ALDER_FOREST, VanillaSites.site(VanillaSites.Host.WINDSWEPT, 0, 0, 0.4, 0, 0.06, 90, 0, 0));
		// In the pine forests: the moist pine forest.
		assertEquals(HabitatBiome.MOIST_PINE_FOREST, VanillaSites.site(VanillaSites.Host.PINE, -0.3, 0.2, 0.2, 0, 0.06, 70, 0, 0));
		// Not in the valley itself (the vanilla river) and not at the sea (continentalness below the coast).
		assertNull(VanillaSites.site(VanillaSites.Host.PLAINS, 0.3, 0, 0.2, 0, 0.02, 70, 0, 0));
		assertNull(VanillaSites.site(VanillaSites.Host.PLAINS, 0.3, 0, -0.3, 0, 0.06, 70, 0, 0));
	}

	@Test
	void theCoastTheDryUplandsTheWetLowlandsTheHillsAndTheSlopes() {
		assertEquals(HabitatBiome.COASTAL_PINE_FOREST, VanillaSites.site(VanillaSites.Host.PLAINS, 0, 0, -0.15, 0, 0.5, 66, 0, 0));
		assertEquals(HabitatBiome.COASTAL_PINE_FOREST, VanillaSites.site(VanillaSites.Host.PINE, -0.3, 0.2, -0.15, 0, 0.5, 66, 0, 0));
		assertNull(VanillaSites.site(VanillaSites.Host.WINDSWEPT, 0, 0, -0.15, 0, 0.5, 66, 0, -0.5));
		assertEquals(HabitatBiome.DRY_PINE_FOREST, VanillaSites.site(VanillaSites.Host.PLAINS, 0, -0.5, 0.2, 0, 0.5, 80, 0, -0.5));
		assertNull(VanillaSites.site(VanillaSites.Host.PLAINS, 0, -0.5, 0.2, 0, 0.5, 70, 0, -0.5), "dry plains in the lowlands");
		assertEquals(HabitatBiome.DRY_PINE_FOREST, VanillaSites.site(VanillaSites.Host.PINE, -0.3, 0.2, 0.2, 0, 0.5, 70, 0, -0.5));
		assertEquals(HabitatBiome.BOG_WOODLAND, VanillaSites.site(VanillaSites.Host.PINE, -0.3, 0.2, 0.2, 0.6, 0.5, 66, 0, 0.3));
		assertEquals(HabitatBiome.BOG_WOODLAND, VanillaSites.site(VanillaSites.Host.PLAINS, -0.3, 0, 0.2, 0.6, 0.5, 66, 0, 0.5));
		assertEquals(HabitatBiome.MOIST_PINE_FOREST, VanillaSites.site(VanillaSites.Host.PINE, -0.3, 0.2, 0.2, 0, 0.5, 66, 0, 0.6));
		assertNull(VanillaSites.site(VanillaSites.Host.PINE, -0.3, 0.2, 0.2, 0, 0.5, 66, 0, 0.1), "the fresh pine forest stays");
		assertEquals(HabitatBiome.UPLAND_FIR_FOREST, VanillaSites.site(VanillaSites.Host.WINDSWEPT, 0, 0, 0.4, 0, 0.5, 110, 0, 0.2));
		assertNull(VanillaSites.site(VanillaSites.Host.WINDSWEPT, 0, 0, 0.4, 0, 0.5, 110, 0, -0.5));
		assertEquals(HabitatBiome.DWARF_PINE_SCRUB, VanillaSites.site(VanillaSites.Host.SLOPE, -0.6, 0, 0.6, -0.8, 0.6, 180, 0, 0.4));
		assertNull(VanillaSites.site(VanillaSites.Host.SLOPE, -0.6, 0, 0.6, -0.8, 0.6, 180, 0, 0));
		assertNull(VanillaSites.site(VanillaSites.Host.MOUNTAIN, -0.3, 0, 0.6, -0.5, 0.5, 140, 0, 0), "the meadow away from rivers");
	}
}
