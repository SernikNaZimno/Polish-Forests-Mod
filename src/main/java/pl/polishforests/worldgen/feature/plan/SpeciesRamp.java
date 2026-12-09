package pl.polishforests.worldgen.feature.plan;

import pl.polishforests.worldgen.habitat.Calibration;
import pl.polishforests.worldgen.landscape.Noise;

/**
 * Range ramp of the tree stand (docs/03-m2-biomy.md §9): at the level of the biome and the habitat flags the range
 * thresholds on O (oceanicity) and P (mountain influence) are hard; in the tree stand the weight of a species with a
 * range flag grows from 0 at the threshold to the full weight {@value #WIDTH} beyond it, and the ramp is shifted by
 * ±{@value #JITTER} with a noise of wavelength {@value #WAVELENGTH} m·k, so the edge of a range is not a line. O and P are
 * practically constant over a chunk, so the factors are computed once per chunk ({@code ChunkHabitats} keeps O and P of
 * the chunk center). Hornbeam has an elevation rule only and keeps its full weight.
 */
public final class SpeciesRamp {
	/** Width of the ramp in units of O and P (2 × the ±0.05 of §9). */
	public static final double WIDTH = 0.10;
	/** Amplitude of the noise shift of the ramp. */
	public static final double JITTER = 0.05;
	/** Wavelength of the shift noise in meters at the realistic scale (§9: 2 km·k). */
	public static final double WAVELENGTH = 2_000;

	private SpeciesRamp() {
	}

	/**
	 * Factors of the four flag bits (beech, fir, spruce, hornbeam) for a chunk.
	 *
	 * @param o     oceanicity O of the chunk
	 * @param p     mountain influence P of the chunk
	 * @param shift the ramp noise at the chunk center, roughly in [−1, 1]
	 */
	public static float[] factors(double o, double p, double shift) {
		double s = JITTER * shift;
		return new float[] {
				ramp(Math.max(o - Calibration.BEECH_O, p - Calibration.BEECH_P) + s),
				ramp(p - Calibration.FIR_P + s),
				ramp(Math.max(Calibration.SPRUCE_O - o, p - Calibration.SPRUCE_P) + s),
				1};
	}

	/** Factors for a chunk at block (x, z) with the shift noise of the world. */
	public static float[] factors(double o, double p, Noise shift, double x, double z, double k) {
		return factors(o, p, shift.at(x, z, WAVELENGTH * k));
	}

	/**
	 * Width of the ramp of the elevation H at a range limit (m; step DR1 of docs/05-m3-drzewa.md, DR0-g: as the ±50 m of the
	 * elevation rules of docs/03 §9 [S]).
	 */
	public static final double H_WIDTH = 100;

	/**
	 * Step DR1 (M3-11, rule ZM-6): the O and P part of the range of the larch ({@code SpeciesRanges.larch}: P within
	 * 0.50–0.80), both edges ramped and shifted by the ramp noise, once per chunk (as the factors of the flag bits).
	 *
	 * @param p     mountain influence P of the chunk
	 * @param shift the ramp noise at the chunk center, roughly in [−1, 1]
	 */
	public static double larch(double p, double shift) {
		double s = JITTER * shift;
		return Math.min(ramp(p - Calibration.LARCH_P_FROM + s), ramp(Calibration.LARCH_P_TO - p + s));
	}

	/**
	 * Step DR1: the H part of the range of the larch (H 250–650 m, {@code SpeciesRanges.larch}) per column: a ramp of
	 * {@value #H_WIDTH} m centered on each limit, so the limit follows the terrain and not the chunk edges (DR0-g).
	 *
	 * @param h the elevation of the column (m a.s.l.)
	 */
	public static double larchHeight(double h) {
		return Math.min(Noise.smoothstep(0, H_WIDTH, h - Calibration.LARCH_H_FROM + H_WIDTH / 2),
				Noise.smoothstep(0, H_WIDTH, Calibration.LARCH_H_TO + H_WIDTH / 2 - h));
	}

	/**
	 * Step DR1: the range factor of the larch by column of one chunk ({@code TreeStandPlan.Stand#larchRange}): the chunk's O
	 * and P part ({@link #larch}) times the H part of the column ({@link #larchHeight} of the top ground block); 0 outside
	 * the chunk (the plan of a neighbor's candidate asks only whether it grows a tree, which the admixture never changes).
	 *
	 * @param part   the chunk's O and P part
	 * @param top    Y of the top ground block of each column ({@code x * 16 + z})
	 * @param meters the elevation (m a.s.l.) of the top face of a block at Y
	 * @param minX   least block x of the chunk
	 * @param minZ   least block z of the chunk
	 */
	public static TreeStandPlan.RangeField larchField(double part, short[] top, java.util.function.IntToDoubleFunction meters,
			int minX, int minZ) {
		if (part <= 0) {
			return (x, z) -> 0;
		}
		double[] f = new double[256];
		for (int i = 0; i < 256; i++) {
			f[i] = part * larchHeight(meters.applyAsDouble(top[i]));
		}
		return (x, z) -> {
			int lx = x - minX;
			int lz = z - minZ;
			return lx >= 0 && lx < 16 && lz >= 0 && lz < 16 ? f[lx << 4 | lz] : 0;
		};
	}

	/**
	 * Step DR2 of docs/05-m3-drzewa.md (M3-11, rule ZM-6): the O and P part of the range of the sessile oak
	 * ({@code SpeciesRanges.sessileOak}: O ≥ 0.35 or P ≥ 0.40), ramped and shifted by the ramp noise, once per chunk (as the
	 * beech's factor, and as {@code SpeciesRangeRampFeasibilityTest} tried it in step DR0).
	 *
	 * @param o     oceanicity O of the chunk
	 * @param p     mountain influence P of the chunk
	 * @param shift the ramp noise at the chunk center, roughly in [−1, 1]
	 */
	public static double sessileOak(double o, double p, double shift) {
		return ramp(Math.max(o - Calibration.SESSILE_OAK_O, p - Calibration.SESSILE_OAK_P) + JITTER * shift);
	}

	/**
	 * Step DR2: the H part of the range of the sessile oak (H ≤ 600 m) per column: a ramp of {@value #H_WIDTH} m centered on
	 * the limit, so the limit follows the terrain and not the chunk edges (DR0-g).
	 *
	 * @param h the elevation of the column (m a.s.l.)
	 */
	public static double sessileOakHeight(double h) {
		return Noise.smoothstep(0, H_WIDTH, Calibration.SESSILE_OAK_H + H_WIDTH / 2 - h);
	}

	/**
	 * Step DR2: the range factor of the sessile oak by column of one chunk ({@code TreeStandPlan.Stand#sessileOakRange}):
	 * the chunk's O and P part ({@link #sessileOak}) times the H part of the column ({@link #sessileOakHeight} of the top
	 * ground block), or the O and P part alone without an elevation model ({@code meters} null: the world type "Default +
	 * Polish Forests", whose O and P are constant); 0 outside the chunk (as {@link #larchField}).
	 */
	public static TreeStandPlan.RangeField sessileOakField(double part, short[] top,
			java.util.function.@org.jspecify.annotations.Nullable IntToDoubleFunction meters, int minX, int minZ) {
		if (part <= 0) {
			return (x, z) -> 0;
		}
		double[] f = new double[256];
		for (int i = 0; i < 256; i++) {
			f[i] = meters == null ? part : part * sessileOakHeight(meters.applyAsDouble(top[i]));
		}
		return (x, z) -> {
			int lx = x - minX;
			int lz = z - minZ;
			return lx >= 0 && lx < 16 && lz >= 0 && lz < 16 ? f[lx << 4 | lz] : 0;
		};
	}

	/** Smooth ramp from 0 at a margin of 0 to 1 at a margin of {@link #WIDTH}. */
	static float ramp(double margin) {
		return (float) Noise.smoothstep(0, WIDTH, margin);
	}
}
