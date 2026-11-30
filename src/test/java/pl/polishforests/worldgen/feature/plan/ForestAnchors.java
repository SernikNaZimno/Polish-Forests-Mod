package pl.polishforests.worldgen.feature.plan;

import java.util.List;
import pl.polishforests.worldgen.chunk.PolandScale;
import pl.polishforests.worldgen.habitat.HabitatBiome;

/**
 * One place of each forest of {@link ForestBlend#FORESTS} in each scale (step DR0 of docs/05-m3-drzewa.md): a column
 * of the forest in both vegetation modes of the world of the tests (seed {@value StandCostHarness#SEED}, the Tatras on as
 * in the presets), shared by the cost test of the tree stand ({@link StandCostHarness#ALL_SITES}) and the isolation test
 * of the forests ({@code ForestIsolationTest}). The first natural plot of {@code slice_plots.txt} where the forest has one
 * (the first managed one otherwise), else the nearest place of the forest to the origin found by
 * {@code HabitatTargets.locate} in the present-day mode ({@code ForestAnchorsTest#findAnchors}, run once; checked by
 * {@code ForestAnchorsTest#anchorsLieInTheirForests}).
 */
public final class ForestAnchors {
	/** A place of a forest in a scale. */
	public record Anchor(HabitatBiome forest, PolandScale scale, int x, int z) {
		public String name() {
			return forest.id().replace("_forest", "");
		}
	}

	/**
	 * The anchors, realistic then gameplay, each in the order of {@link ForestBlend#FORESTS} (from
	 * {@code ForestAnchorsTest#findAnchors}, 2026-11-30).
	 */
	static final List<Anchor> ALL = List.of(
			new Anchor(HabitatBiome.FRESH_PINE_FOREST, PolandScale.REALISTIC, -799, 1824), // plot fresh_pine_natural_1
			new Anchor(HabitatBiome.MIXED_PINE_FOREST, PolandScale.REALISTIC, 464, -48), // located
			new Anchor(HabitatBiome.MIXED_FOREST, PolandScale.REALISTIC, -16, -112), // located
			new Anchor(HabitatBiome.OAK_HORNBEAM_FOREST, PolandScale.REALISTIC, 418, -750), // plot oak_hornbeam_natural_1
			new Anchor(HabitatBiome.LOWLAND_BEECH_FOREST, PolandScale.REALISTIC, -7793, -9133), // plot lowland_beech_natural_1
			new Anchor(HabitatBiome.ALDER_CARR, PolandScale.REALISTIC, 2339, 29627), // plot alder_carr_natural_1
			new Anchor(HabitatBiome.ASH_ALDER_FOREST, PolandScale.REALISTIC, 7917, 1191), // plot ash_alder_natural_1
			new Anchor(HabitatBiome.UPLAND_FIR_FOREST, PolandScale.REALISTIC, 46472, 15684), // plot upland_fir_natural_1
			new Anchor(HabitatBiome.MONTANE_BEECH_FOREST, PolandScale.REALISTIC, 46311, 17880), // plot montane_beech_natural_1
			new Anchor(HabitatBiome.DRY_PINE_FOREST, PolandScale.REALISTIC, -62263, -1883), // plot dry_pine_natural_1
			new Anchor(HabitatBiome.MOIST_PINE_FOREST, PolandScale.REALISTIC, 816, -464), // located
			new Anchor(HabitatBiome.BOG_WOODLAND, PolandScale.REALISTIC, -2507, 5061), // plot bog_woodland_natural_1
			new Anchor(HabitatBiome.COASTAL_PINE_FOREST, PolandScale.REALISTIC, -232815, -134607), // plot coastal_pine_natural_1
			new Anchor(HabitatBiome.ELM_ASH_FOREST, PolandScale.REALISTIC, -2140, 10559), // plot elm_ash_natural_1
			new Anchor(HabitatBiome.WILLOW_POPLAR_FOREST, PolandScale.REALISTIC, -11720, -9601), // plot willow_poplar_managed_1
			new Anchor(HabitatBiome.MONTANE_SPRUCE_FOREST, PolandScale.REALISTIC, 102784, 33664), // located
			new Anchor(HabitatBiome.GRAY_ALDER_FOREST, PolandScale.REALISTIC, 47744, 13696), // located
			new Anchor(HabitatBiome.DWARF_PINE_SCRUB, PolandScale.REALISTIC, 1177057, 102471), // located
			new Anchor(HabitatBiome.FRESH_PINE_FOREST, PolandScale.GAMEPLAY, -1615, -163), // plot fresh_pine_natural_1
			new Anchor(HabitatBiome.MIXED_PINE_FOREST, PolandScale.GAMEPLAY, 196, -4), // located
			new Anchor(HabitatBiome.MIXED_FOREST, PolandScale.GAMEPLAY, -252, 84), // located
			new Anchor(HabitatBiome.OAK_HORNBEAM_FOREST, PolandScale.GAMEPLAY, -1785, 886), // plot oak_hornbeam_natural_1
			new Anchor(HabitatBiome.LOWLAND_BEECH_FOREST, PolandScale.GAMEPLAY, -2004, -3609), // plot lowland_beech_natural_1
			new Anchor(HabitatBiome.ALDER_CARR, PolandScale.GAMEPLAY, -5971, 1387), // plot alder_carr_managed_1
			new Anchor(HabitatBiome.ASH_ALDER_FOREST, PolandScale.GAMEPLAY, -164, -284), // located
			new Anchor(HabitatBiome.UPLAND_FIR_FOREST, PolandScale.GAMEPLAY, 1706, 3775), // plot upland_fir_natural_1
			new Anchor(HabitatBiome.MONTANE_BEECH_FOREST, PolandScale.GAMEPLAY, 3897, 2692), // plot montane_beech_natural_1
			new Anchor(HabitatBiome.DRY_PINE_FOREST, PolandScale.GAMEPLAY, -1132, -348), // plot dry_pine_managed_1
			new Anchor(HabitatBiome.MOIST_PINE_FOREST, PolandScale.GAMEPLAY, -388, 1108), // located
			new Anchor(HabitatBiome.BOG_WOODLAND, PolandScale.GAMEPLAY, -1640, 864), // plot bog_woodland_natural_1
			new Anchor(HabitatBiome.COASTAL_PINE_FOREST, PolandScale.GAMEPLAY, -4932, -2515), // plot coastal_pine_natural_1
			new Anchor(HabitatBiome.ELM_ASH_FOREST, PolandScale.GAMEPLAY, 300, -4764), // located
			new Anchor(HabitatBiome.WILLOW_POPLAR_FOREST, PolandScale.GAMEPLAY, 4572, -300), // located
			new Anchor(HabitatBiome.MONTANE_SPRUCE_FOREST, PolandScale.GAMEPLAY, 3488, 22644), // plot montane_spruce_managed_1
			new Anchor(HabitatBiome.GRAY_ALDER_FOREST, PolandScale.GAMEPLAY, 1044, 492), // located
			new Anchor(HabitatBiome.DWARF_PINE_SCRUB, PolandScale.GAMEPLAY, -24669, 87902) // located
	);

	private ForestAnchors() {
	}

	/** The anchor of a forest in a scale, or null. */
	public static Anchor of(HabitatBiome forest, PolandScale scale) {
		for (Anchor a : ALL) {
			if (a.forest() == forest && a.scale() == scale) {
				return a;
			}
		}
		return null;
	}
}
