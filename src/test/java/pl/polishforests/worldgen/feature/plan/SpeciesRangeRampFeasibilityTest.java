package pl.polishforests.worldgen.feature.plan;

import static org.junit.jupiter.api.Assertions.assertTrue;

import java.util.Locale;
import org.junit.jupiter.api.Test;
import pl.polishforests.worldgen.chunk.PolandScale;
import pl.polishforests.worldgen.habitat.Calibration;
import pl.polishforests.worldgen.landscape.ColumnSample;
import pl.polishforests.worldgen.landscape.LandscapeModel;
import pl.polishforests.worldgen.landscape.Noise;

/**
 * Step DR0 of docs/05-m3-drzewa.md, item (10), decision M3-11 (rule ZM-6): a trial of the ranges of the sessile oak and the
 * larch as range ramps of the tree stand ({@link SpeciesRamp}) instead of a bit of the habitat code. The trial factors
 * (the thresholds of {@code SpeciesRanges.sessileOak} and {@code larch}: O ≥ 0.35 or P ≥ 0.40 and H ≤ 600 m; P 0.50–0.80
 * and H 250–650 m) are computed as the tree stand would: the O and P part once per chunk (O and P of the chunk center, the
 * ramp of width {@link SpeciesRamp#WIDTH} shifted by the noise of the stand, as for the beech, fir and spruce), the H part
 * per column (the column's height is known to the tree stand, so the part needs no chunk value). Feasible when the
 * chunk part changes smoothly between neighbor chunks: a step of more than half the weight between two neighbors (a line
 * along a chunk edge, Z10) on fewer than {@value #MAX_HARD_STEPS} of the pairs of chunks where the part is neither 0 nor 1
 * on both sides, in both scales; the report also gives the share of hard steps the H part would have per chunk (the reason
 * to take it per column).
 */
class SpeciesRangeRampFeasibilityTest {
	private static final long SEED = 20260927L;
	/** Largest share of hard steps between neighbor chunks of the O and P part. */
	private static final double MAX_HARD_STEPS = 0.01;
	/** Width of the trial ramp of H (m), as the ±50 m of the elevation rules of docs/03 §9 [S]. */
	static final double H_WIDTH = 100;
	/** Chunks of a side of the sampled square around each center. */
	private static final int CHUNKS = 96;

	/** The O and P part of the sessile oak (a trial of DR2): beyond either threshold, shifted by the noise. */
	static double sessileOakOP(double o, double p, double shift) {
		return SpeciesRamp.ramp(Math.max(o - Calibration.SESSILE_OAK_O, p - Calibration.SESSILE_OAK_P) + SpeciesRamp.JITTER * shift);
	}

	/** The O and P part of the larch (a trial of DR1): P within 0.50–0.80, both edges ramped. */
	static double larchOP(double p, double shift) {
		double s = SpeciesRamp.JITTER * shift;
		return Math.min(SpeciesRamp.ramp(p - Calibration.LARCH_P_FROM + s), SpeciesRamp.ramp(Calibration.LARCH_P_TO - p + s));
	}

	/** The H part per column (the column's height in m): below the upper limit of the sessile oak. */
	static double sessileOakH(double h) {
		return Noise.smoothstep(0, H_WIDTH, Calibration.SESSILE_OAK_H + H_WIDTH / 2 - h);
	}

	/** The H part per column of the larch: within 250–650 m. */
	static double larchH(double h) {
		return Math.min(Noise.smoothstep(0, H_WIDTH, h - Calibration.LARCH_H_FROM + H_WIDTH / 2),
				Noise.smoothstep(0, H_WIDTH, Calibration.LARCH_H_TO + H_WIDTH / 2 - h));
	}

	@Test
	void rangeRampsOfSessileOakAndLarchAreFeasible() {
		StringBuilder report = new StringBuilder();
		boolean ok = true;
		for (PolandScale scale : PolandScale.values()) {
			double k = scale.landscape().local();
			LandscapeModel model = new LandscapeModel(SEED, scale.landscape(), 1.0, true);
			Noise shift = new Noise(SEED).derive("feature.tree_stand.range_ramp");
			// The centers: the origin (lowland, the oak's threshold of O and P), the upland fir forest and the Carpathian beech
			// forest (the larch's band of P) of ForestAnchors.
			int[][] centers = {{0, 0}, anchor(pl.polishforests.worldgen.habitat.HabitatBiome.UPLAND_FIR_FOREST, scale),
					anchor(pl.polishforests.worldgen.habitat.HabitatBiome.MONTANE_BEECH_FOREST, scale)};
			long[] counts = new long[6];
			for (int[] c : centers) {
				int cx0 = (c[0] >> 4) - CHUNKS / 2;
				int cz0 = (c[1] >> 4) - CHUNKS / 2;
				double[][] oak = new double[CHUNKS][CHUNKS];
				double[][] larch = new double[CHUNKS][CHUNKS];
				double[][] oakH = new double[CHUNKS][CHUNKS];
				for (int i = 0; i < CHUNKS; i++) {
					for (int j = 0; j < CHUNKS; j++) {
						int x = ((cx0 + i) << 4) + 8;
						int z = ((cz0 + j) << 4) + 8;
						ColumnSample s = model.sample(x, z);
						double sh = shift.at(x, z, SpeciesRamp.WAVELENGTH * k);
						oak[i][j] = sessileOakOP(s.region().oceanicity(), s.region().mountainInfluence(), sh);
						larch[i][j] = larchOP(s.region().mountainInfluence(), sh);
						oakH[i][j] = sessileOakH(s.surface() - s.waters().floorFine());
					}
				}
				count(oak, counts, 0);
				count(larch, counts, 2);
				count(oakH, counts, 4);
			}
			double oakHard = (double) counts[1] / Math.max(1, counts[0]);
			double larchHard = (double) counts[3] / Math.max(1, counts[2]);
			double hHard = (double) counts[5] / Math.max(1, counts[4]);
			report.append(String.format(Locale.ROOT, "[ranges] %s: sessile oak O/P part %d ramp pairs, %.2f%% hard steps; larch O/P part %d "
					+ "ramp pairs, %.2f%% hard steps; the H part per chunk would have %d ramp pairs, %.2f%% hard steps%n",
					scale.getSerializedName(), counts[0], 100 * oakHard, counts[2], 100 * larchHard, counts[4], 100 * hHard));
			ok &= oakHard < MAX_HARD_STEPS && larchHard < MAX_HARD_STEPS && counts[0] > 0 && counts[2] > 0;
		}
		System.out.print(report);
		assertTrue(ok, "the range ramps of the sessile oak or the larch step along chunk edges:\n" + report);
	}

	private static int[] anchor(pl.polishforests.worldgen.habitat.HabitatBiome b, PolandScale scale) {
		ForestAnchors.Anchor a = ForestAnchors.of(b, scale);
		return new int[] {a.x(), a.z()};
	}

	/** Neighbor pairs where the part is in its ramp on a side (counts[at]) and those with a step above 0.5 (counts[at + 1]). */
	private static void count(double[][] f, long[] counts, int at) {
		for (int i = 0; i < f.length; i++) {
			for (int j = 0; j < f.length; j++) {
				for (int[] d : new int[][] {{1, 0}, {0, 1}}) {
					int a = i + d[0];
					int b = j + d[1];
					if (a >= f.length || b >= f.length) {
						continue;
					}
					double u = f[i][j];
					double v = f[a][b];
					boolean flatBoth = (u == 0 || u == 1) && (v == 0 || v == 1) && u == v;
					if (flatBoth) {
						continue;
					}
					counts[at]++;
					if (Math.abs(u - v) > 0.5) {
						counts[at + 1]++;
					}
				}
			}
		}
	}
}
