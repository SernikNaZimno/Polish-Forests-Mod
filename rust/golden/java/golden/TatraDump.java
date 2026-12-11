package golden;

import java.io.IOException;
import java.io.PrintWriter;
import java.nio.file.Path;
import java.util.List;

import pl.polishforests.worldgen.feature.tatra.BoulderPlan;
import pl.polishforests.worldgen.feature.tatra.FluidSim;
import pl.polishforests.worldgen.feature.tatra.GoldenAccess;
import pl.polishforests.worldgen.feature.tatra.HutPlan;
import pl.polishforests.worldgen.feature.tatra.MouthPlan;
import pl.polishforests.worldgen.feature.tatra.Placement;
import pl.polishforests.worldgen.feature.tatra.TatraSites;
import pl.polishforests.worldgen.feature.tatra.TerrainView;
import pl.polishforests.worldgen.feature.tatra.WaterPlan;
import pl.polishforests.worldgen.landscape.LandscapeModel;
import pl.polishforests.worldgen.landscape.LandscapeScale;

/**
 * The "tatra" section of {@link GoldenDump}: the planners of the Tatra details (step TT6, package
 * {@code worldgen.feature.tatra}) on synthetic grounds (terraced slopes with steps, flats, air pockets, lakes, trunks,
 * a writable chunk), the flow model on every raw waterfall candidate, boulders, and the anchors of two Tatra worlds
 * ({@link TatraSites#inChunk} over whole massifs, {@link TatraSites#find}, {@link TatraSites#nearest}). The Rust test
 * builds the same grounds (the same formulas) and compares every line.
 */
final class TatraDump {
	private TatraDump() {
	}

	/** A synthetic ground: a ramp of steps along a direction, bumps, air pockets under the surface, a lake, trunks. */
	record View(long seed, int dirX, int dirZ, int step, int rise, int base, double holes, int lake, double logs,
			int chunkX, int chunkZ, boolean restricted) implements TerrainView {
		@Override
		public int top(int x, int z) {
			int ramp = rise == 0 ? 0 : Math.floorDiv(x * dirX + z * dirZ, step) * rise;
			int bump = (int) (WaterPlan.unit(seed ^ 1, x >> 2, z >> 2) * 3);
			return base + ramp + bump;
		}

		private boolean trunk(int x, int y, int z) {
			int t = top(x, z);
			return y > t && y <= t + 6 && WaterPlan.unit(seed ^ 3, x, z) < logs;
		}

		@Override
		public boolean solid(int x, int y, int z) {
			int t = top(x, z);
			if (y > t) {
				return false;
			}
			return !(y < t - 3 && WaterPlan.unit(seed ^ 2, x * 7 + y, z) < holes);
		}

		@Override
		public boolean fluid(int x, int y, int z) {
			int t = top(x, z);
			return t < lake && y > t && y <= lake && !trunk(x, y, z);
		}

		@Override
		public boolean writable(int x, int z) {
			return !restricted || (x >> 4) == chunkX && (z >> 4) == chunkZ;
		}

		@Override
		public boolean log(int x, int y, int z) {
			return trunk(x, y, z);
		}
	}

	static View view(long seed, int i) {
		double u0 = WaterPlan.unit(seed, i, 0);
		int[][] dirs = {{1, 0}, {0, 1}, {-1, 0}, {0, -1}, {1, 1}, {-1, 1}};
		int[] dir = dirs[(int) (WaterPlan.unit(seed, i, 1) * dirs.length)];
		int step = 2 + (int) (WaterPlan.unit(seed, i, 2) * 7);
		int rise = u0 < 0.15 ? 0 : 1 + (int) (WaterPlan.unit(seed, i, 3) * 9);
		int base = 60 + (int) (WaterPlan.unit(seed, i, 4) * 40);
		double holes = WaterPlan.unit(seed, i, 5) < 0.3 ? 0.08 : 0;
		int lake = WaterPlan.unit(seed, i, 6) < 0.3 ? base + (int) (WaterPlan.unit(seed, i, 7) * 6) : Integer.MIN_VALUE;
		double logs = WaterPlan.unit(seed, i, 8) < 0.4 ? 0.03 : 0;
		int cx = (int) (WaterPlan.unit(seed, i, 9) * 200) - 100;
		int cz = (int) (WaterPlan.unit(seed, i, 10) * 200) - 100;
		boolean restricted = WaterPlan.unit(seed, i, 11) < 0.5;
		return new View(seed ^ i * 0x9E37_79B9L, dir[0], dir[1], step, rise, base, holes, lake, logs, cx, cz, restricted);
	}

	/** FNV-1a over the placements in order. */
	static long hash(List<Placement> plan) {
		long h = 0xcbf2_9ce4_8422_2325L;
		for (Placement p : plan) {
			for (int v : new int[] {p.x(), p.y(), p.z(), p.piece().ordinal(), p.param()}) {
				h ^= v;
				h *= 0x100_0000_01B3L;
			}
		}
		return h;
	}

	static void planners(Path file) throws IOException {
		long seed = 0x7A7_2A5EEDL;
		try (PrintWriter w = GoldenDump.writer(file)) {
			w.println("# view i | seed dirX dirZ step rise base holes lake logs chunkX chunkZ restricted");
			w.println("# W/S ax az: x y z fall sources n hash | M ax az: x y z facing length cut n hash | H ax az: x floor z facing range n hash");
			w.println("# C lx lz d: n hash fits stray | B seed x top z radius lichens: n hash");
			for (int i = 0; i < 60; i++) {
				View v = view(seed, i);
				w.println("view " + i + " " + v.seed() + " " + v.dirX() + " " + v.dirZ() + " " + v.step() + " " + v.rise() + " "
						+ v.base() + " " + GoldenDump.d(v.holes()) + " " + v.lake() + " " + GoldenDump.d(v.logs()) + " "
						+ v.chunkX() + " " + v.chunkZ() + " " + (v.restricted() ? 1 : 0));
				for (int k = 0; k < 3; k++) {
					int ax = (v.chunkX() << 4) + 4 + (int) (WaterPlan.unit(seed ^ i, k, 1) * 8);
					int az = (v.chunkZ() << 4) + 4 + (int) (WaterPlan.unit(seed ^ i, k, 2) * 8);
					long s = seed ^ (long) i * 131 + k;
					String at = " " + ax + " " + az + ":";
					WaterPlan.Plan wf = WaterPlan.waterfall(v, ax, az, s);
					w.println("W" + at + (wf == null ? " none" : " " + wf.x() + " " + wf.y() + " " + wf.z() + " " + wf.fall() + " "
							+ wf.sources() + " " + wf.placements().size() + " " + hash(wf.placements())));
					WaterPlan.Plan sp = WaterPlan.spring(v, ax, az, s);
					w.println("S" + at + (sp == null ? " none" : " " + sp.x() + " " + sp.y() + " " + sp.z() + " " + sp.fall() + " "
							+ sp.sources() + " " + sp.placements().size() + " " + hash(sp.placements())));
					MouthPlan.Plan mp = MouthPlan.mouth(v, ax, az, s);
					w.println("M" + at + (mp == null ? " none" : " " + mp.x() + " " + mp.y() + " " + mp.z() + " " + mp.facing() + " "
							+ mp.length() + " " + mp.cut() + " " + mp.placements().size() + " " + hash(mp.placements())));
					HutPlan.Plan hp = HutPlan.hut(v, ax, az, s);
					w.println("H" + at + (hp == null ? " none" : " " + hp.x() + " " + hp.floor() + " " + hp.z() + " " + hp.facing() + " "
							+ hp.range() + " " + hp.placements().size() + " " + hash(hp.placements())));
					if (k == 0) {
						for (int lx = ax - 3; lx <= ax + 3; lx++) {
							for (int lz = az - 3; lz <= az + 3; lz++) {
								for (int d = 0; d < 4; d++) {
									WaterPlan.Plan c = GoldenAccess.waterfallAt(v, lx, lz, d);
									if (c != null) {
										w.println("C " + lx + " " + lz + " " + d + ": " + c.placements().size() + " " + hash(c.placements()) + " "
												+ (GoldenAccess.fits(v, c.placements()) ? 1 : 0) + " " + FluidSim.stray(v, c.placements()));
									}
								}
							}
						}
					}
				}
			}
			for (int i = 0; i < 300; i++) {
				long s = seed * 31 + i;
				int x = (int) (WaterPlan.unit(s, 1, 2) * 2000) - 1000;
				int z = (int) (WaterPlan.unit(s, 3, 4) * 2000) - 1000;
				int top = 60 + (int) (WaterPlan.unit(s, 5, 6) * 100);
				int radius = 1 + i % 3;
				int lichens = i % 2 == 0 ? 25 : 45;
				List<Placement> b = BoulderPlan.boulder(s, x, top, z, radius, lichens);
				w.println("B " + s + " " + x + " " + top + " " + z + " " + radius + " " + lichens + ": " + b.size() + " " + hash(b));
			}
		}
	}

	static void sites(Path file, LandscapeScale scale, long seed, String tag) throws IOException {
		LandscapeModel m = new LandscapeModel(seed, scale, 1.0, true);
		try (PrintWriter w = GoldenDump.writer(file)) {
			w.println("# " + tag + " | massif x z reach | site presentDay kind x z seed rock | find kind: x z | nearest x z: kind x z");
			List<LandscapeModel.Tatra> massifs = new java.util.ArrayList<>(m.tatras(-2_000_000, -2_000_000, 2_000_000, 2_000_000));
			massifs.sort(java.util.Comparator.comparingDouble(t -> Math.hypot(t.x(), t.z())));
			LandscapeModel.Tatra t = massifs.get(0);
			w.println("massif " + GoldenDump.d(t.x()) + " " + GoldenDump.d(t.z()) + " " + GoldenDump.d(t.reach()));
			// The middle of the massif (at most 12 km around the centre: the realistic massifs are much larger).
			double half = Math.min(t.reach(), 12_000);
			int c0x = (int) Math.floor((t.x() - half) / 16);
			int c1x = (int) Math.floor((t.x() + half) / 16);
			int c0z = (int) Math.floor((t.z() - half) / 16);
			int c1z = (int) Math.floor((t.z() + half) / 16);
			for (int pd = 0; pd <= 1; pd++) {
				for (int cx = c0x; cx <= c1x; cx++) {
					for (int cz = c0z; cz <= c1z; cz++) {
						for (TatraSites.Site s : TatraSites.inChunk(m, cx, cz, pd == 1, null)) {
							w.println("site " + pd + " " + s.kind() + " " + s.x() + " " + s.z() + " " + s.seed() + " " + s.rock());
						}
					}
				}
			}
			for (TatraSites.Kind kind : TatraSites.Kind.values()) {
				double[] f = TatraSites.find(m, kind, t.x() + 500, t.z() - 300, t.reach() * 2, true, null, () -> false);
				w.println("find " + kind + ": " + (f == null ? "none" : GoldenDump.d(f[0]) + " " + GoldenDump.d(f[1])));
			}
			for (int i = 0; i < 40; i++) {
				double x = t.x() + (WaterPlan.unit(seed, i, 1) - 0.5) * t.reach();
				double z = t.z() + (WaterPlan.unit(seed, i, 2) - 0.5) * t.reach();
				TatraSites.Site s = TatraSites.nearest(m, x, z, 400, true, null);
				w.println("nearest " + GoldenDump.d(x) + " " + GoldenDump.d(z) + ": "
						+ (s == null ? "none" : s.kind() + " " + s.x() + " " + s.z()));
			}
		}
	}
}
