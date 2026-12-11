package pl.polishforests.season;

/** The package-private season rules the golden dump calls (the Rust port exposes them). */
public final class GoldenSeasonAccess {
	private GoldenSeasonAccess() {
	}

	public static double progressAt(FallbackCalendar c, long dayTime) {
		return c.progressAt(dayTime);
	}

	public static SubSeason subSeasonAt(FallbackCalendar c, long dayTime) {
		return c.subSeasonAt(dayTime);
	}

	public static double coniferWinter(double x) {
		return FoliageCurve.winter(x);
	}

	public static int darken(int rgb, double by) {
		return FoliageCurve.darken(rgb, by);
	}

	public static int lerp(int a, int b, double f) {
		return FoliageCurve.lerp(a, b, f);
	}

	public static double vanillaNoise(int x, int z) {
		return VanillaLeafPhase.noise(x, z);
	}

	public static TreeFruit.Look rowanAt(double at) {
		return TreeFruit.lookAt(at);
	}
}
