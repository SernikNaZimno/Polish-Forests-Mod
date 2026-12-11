package net.minecraft.util;

/**
 * Compile stub of the golden tool (rust/golden/regen.sh): the draws sound/AmbienceRules makes; the season section
 * implements it with its own test source (golden.SeasonDump.TestRandom).
 */
public interface RandomSource {
	int nextInt(int bound);

	float nextFloat();
}
