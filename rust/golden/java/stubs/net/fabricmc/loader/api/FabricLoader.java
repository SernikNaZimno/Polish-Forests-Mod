package net.fabricmc.loader.api;

/** Compile stub of the golden tool (rust/golden/regen.sh): only what the season section's copies of season/ and sound/ name, never called. */
public interface FabricLoader {
	static FabricLoader getInstance() {
		return null;
	}

	boolean isModLoaded(String id);
}
