package pl.polishforests;

/**
 * Compile stub of the golden tool (rust/golden/regen.sh), standing in for the mod initializer in the build copy only:
 * season/Seasons and season/SeasonPhase name its id and logger, the golden dump never calls the logger.
 */
public final class PolishForests {
	public static final String MOD_ID = "polishforests";
	public static final Log LOG = new Log();

	private PolishForests() {
	}

	public static final class Log {
		public void error(String message, Throwable t) {
		}
	}
}
