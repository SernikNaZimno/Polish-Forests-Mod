package pl.polishforests.worldgen.feature.tatra;

import java.util.List;

/** The package-private planners the golden dump calls (the Rust port exposes them). */
public final class GoldenAccess {
	private GoldenAccess() {
	}

	public static WaterPlan.Plan waterfallAt(TerrainView t, int lx, int lz, int d) {
		return WaterPlan.waterfallAt(t, lx, lz, d);
	}

	public static boolean fits(TerrainView t, List<Placement> plan) {
		return Fit.fits(t, plan);
	}
}
