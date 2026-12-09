package golden;

import java.io.IOException;
import java.io.PrintWriter;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;

import pl.polishforests.worldgen.habitat.Species;
import pl.polishforests.worldgen.tree.AgeClass;
import pl.polishforests.worldgen.tree.CreepingShrubPlan;
import pl.polishforests.worldgen.tree.CrownCover;
import pl.polishforests.worldgen.tree.CrownLayer;
import pl.polishforests.worldgen.tree.CrownTerritories;
import pl.polishforests.worldgen.tree.CrownTerritory;
import pl.polishforests.worldgen.tree.DeadwoodPlan;
import pl.polishforests.worldgen.tree.DeadwoodVoxels;
import pl.polishforests.worldgen.tree.RootPlan;
import pl.polishforests.worldgen.tree.RootVoxels;
import pl.polishforests.worldgen.tree.SpeciesShape;
import pl.polishforests.worldgen.tree.StandMap;
import pl.polishforests.worldgen.tree.TreeForm;
import pl.polishforests.worldgen.tree.TreeRequest;
import pl.polishforests.worldgen.tree.TreeShapePlan;
import pl.polishforests.worldgen.tree.TreeSize;
import pl.polishforests.worldgen.tree.TreeVoxels;

/**
 * The "tree" section of {@link GoldenDump} (stage R3a): the per-tree object planners on a varied set of requests. Every
 * object is written as counts and FNV-1a hashes of its blocks; some are written in full so a mismatch can be located.
 * The stand map, the ground, the open land and the trunks of the requests are small integer functions the Rust test
 * repeats exactly (rust/crates/pf-core/tests/golden_tree.rs).
 */
final class TreeDump {
	private TreeDump() {
	}

	static final long[] SEEDS = {GoldenDump.SEED_A, GoldenDump.SEED_B};

	/** A stand map of integer patches: age classes, natural stands and canopy gaps. */
	static final class Stands implements StandMap {
		@Override
		public AgeClass ageClass(int x, int z) {
			return AgeClass.values()[Math.floorMod(Math.floorDiv(x, 24) * 2 + Math.floorDiv(z, 24), 3)];
		}

		@Override
		public boolean natural(int x, int z) {
			return Math.floorMod(Math.floorDiv(x, 40) + Math.floorDiv(z, 40), 2) == 0;
		}

		@Override
		public boolean canopyGap(int x, int z) {
			return Math.floorMod(x * 7 + z * 13, 97) < 3;
		}
	}

	/** Tops of the columns: 0 none, 1 flat at 63, 2 steps of one block, 3 steps of up to six blocks with unknown patches. */
	static int top(int mode, int x, int z) {
		return switch (mode) {
			case 1 -> 63;
			case 2 -> 62 + Math.floorMod(Math.floorDiv(x, 5) + Math.floorDiv(z, 7), 3);
			default -> Math.floorMod(Math.floorDiv(x, 9) * 5 + Math.floorDiv(z, 9), 13) == 0 ? TreeShapePlan.Ground.UNKNOWN
					: 60 + Math.floorMod(Math.floorDiv(x * 3 + z, 8), 7);
		};
	}

	static TreeShapePlan.Ground ground(int mode) {
		if (mode == 0) {
			return null;
		}
		return new TreeShapePlan.Ground() {
			@Override
			public int top(int x, int z) {
				return TreeDump.top(mode, x, z);
			}

			@Override
			public boolean water(int x, int z) {
				return mode >= 2 && Math.floorMod(x + 2 * z, 13) == 0;
			}
		};
	}

	static int baseY(int mode, int x, int z) {
		int t = mode == 0 ? 63 : top(mode, x, z);
		return t == TreeShapePlan.Ground.UNKNOWN ? 64 : t + 1;
	}

	static boolean open(int x, int z) {
		return Math.floorMod(Math.floorDiv(x, 6) + Math.floorDiv(z, 6) * 3, 5) < 2;
	}

	static boolean trunk(int x, int z) {
		return Math.floorMod(x * 5 + z * 3, 11) == 0;
	}

	static long fnv(long h, int v) {
		return (h ^ v) * 0x100000001b3L;
	}

	static final long FNV = 0xcbf29ce484222325L;

	static String woodHash(TreeVoxels v) {
		long h = FNV;
		for (int i = 0; i < v.woodCount(); i++) {
			h = fnv(h, v.woodX(i));
			h = fnv(h, v.woodY(i));
			h = fnv(h, v.woodZ(i));
			h = fnv(h, v.radius(i));
			h = fnv(h, v.parent(i));
			h = fnv(h, v.parentIndex(i));
			h = fnv(h, v.bark(i));
		}
		long g = FNV;
		for (int i = 0; i < v.leafCount(); i++) {
			g = fnv(g, v.leafX(i));
			g = fnv(g, v.leafY(i));
			g = fnv(g, v.leafZ(i));
			g = fnv(g, v.leafDistance(i));
		}
		return v.woodCount() + " " + h + " " + v.leafCount() + " " + g + " " + Float.floatToIntBits(v.height()) + " "
				+ (v.suppressed() ? 1 : 0);
	}

	static void full(PrintWriter w, String tag, int idx, TreeVoxels v) {
		for (int i = 0; i < v.woodCount(); i++) {
			w.println(tag + "w " + idx + " " + i + " " + v.woodX(i) + " " + v.woodY(i) + " " + v.woodZ(i) + " " + v.radius(i) + " "
					+ v.parent(i) + " " + v.parentIndex(i) + " " + v.bark(i));
		}
		for (int i = 0; i < v.leafCount(); i++) {
			w.println(tag + "l " + idx + " " + i + " " + v.leafX(i) + " " + v.leafY(i) + " " + v.leafZ(i) + " " + v.leafDistance(i));
		}
	}

	static String hash(int[] a) {
		long h = FNV;
		for (int v : a) {
			h = fnv(h, v);
		}
		return a.length + " " + h;
	}

	static String hash(byte[] a) {
		long h = FNV;
		for (int v : a) {
			h = fnv(h, v);
		}
		return a.length + " " + h;
	}

	static List<Species> species() {
		List<Species> out = new ArrayList<>();
		for (Species s : Species.values()) {
			if (SpeciesShape.supported(s)) {
				out.add(s);
			}
		}
		return out;
	}

	static void dump(Path file) throws IOException {
		try (PrintWriter w = GoldenDump.writer(file)) {
			w.println("# TreeDump: split seed lower age x z value | tree idx species layer age seed x y z mode ground sizeH sizeD sizeC form lee"
					+ " | height crownBase crownRadius baseRadius woods woodHash leaves leafHash heightBits suppressed cover...");
			splits(w);
			trees(w);
			deadwood(w);
			roots(w);
			shrubs(w);
		}
	}

	static void splits(PrintWriter w) {
		for (long seed : SEEDS) {
			for (int i = 0; i < 60; i++) {
				int x = -700 + i * 37;
				int z = 300 - i * 23;
				for (CrownLayer lower : new CrownLayer[] {CrownLayer.SUBCANOPY, CrownLayer.REGENERATION}) {
					for (AgeClass age : AgeClass.values()) {
						w.println("split " + seed + " " + lower.ordinal() + " " + age.ordinal() + " " + x + " " + z + " "
								+ TreeShapePlan.split(seed, lower, age, x, z));
					}
				}
			}
		}
	}

	static int treeIdx;

	static void tree(PrintWriter w, Species s, CrownLayer layer, AgeClass age, long seed, int x, int z, int mode, int groundMode,
			TreeSize size, TreeForm form, CrownTerritories crowns, CrownTerritories.Session session, Stands stands) {
		int y = baseY(groundMode, x, z);
		TreeRequest r;
		if (mode == 0) {
			r = new TreeRequest(s, layer, age, seed, x, y, z, null, null, null, ground(groundMode), null, size, form);
		} else if (mode == 1) {
			r = new TreeRequest(s, layer, age, seed, x, y, z, null, TreeDump::trunk, stands, ground(groundMode), null, size, form);
		} else {
			CrownTerritory t = session.territory(x, z, null);
			r = new TreeRequest(s, layer, age, seed, x, y, z, t, session.trunks(), stands, ground(groundMode), TreeDump::open, size,
					form);
		}
		TreeShapePlan.Size sz = TreeShapePlan.size(r);
		TreeVoxels v = TreeShapePlan.plan(r);
		int idx = treeIdx++;
		CrownCover c = CrownCover.of(v);
		w.println("tree " + idx + " " + s.ordinal() + " " + layer.ordinal() + " " + age.ordinal() + " " + seed + " " + x + " " + y + " "
				+ z + " " + mode + " " + groundMode + " " + size.height() + " " + size.dbh() + " " + size.crown() + " "
				+ form.kind().ordinal() + " " + form.leeAzimuth() + " | " + GoldenDump.d(sz.height()) + " "
				+ GoldenDump.d(sz.crownBase()) + " " + GoldenDump.d(sz.crownRadius()) + " " + GoldenDump.d(sz.baseRadius()) + " "
				+ woodHash(v) + " " + c.crownWood() + " " + c.bare() + " " + c.exposed() + " " + c.sparse() + " "
				+ (CrownCover.pole(v) ? 1 : 0) + " " + CrownCover.openStem(v, null));
		if (idx % 25 == 0) {
			full(w, "t", idx, v);
		}
	}

	static void trees(PrintWriter w) {
		List<Species> all = species();
		Stands stands = new Stands();
		TreeSize[] sizes = {new TreeSize(0.8F, 0.9F, 1.1F), new TreeSize(1.2F, 1.1F, 0.9F), new TreeSize(0.6F, 0.7F, 0.75F)};
		int k = 0;
		for (long seed : SEEDS) {
			CrownTerritories crowns = new CrownTerritories(seed, stands);
			CrownTerritories.Session session = crowns.session();
			// Lone trees of every species, layer and age class.
			for (Species s : all) {
				for (CrownLayer layer : CrownLayer.values()) {
					for (AgeClass age : AgeClass.values()) {
						int x = -400 + 53 * k;
						int z = 220 - 31 * k;
						tree(w, s, layer, age, seed, x, z, k % 2, k % 4, TreeSize.ONE, TreeForm.NORMAL, crowns, session, stands);
						k++;
					}
				}
			}
			// Growth forms and sizes.
			for (Species s : all) {
				for (TreeForm.Kind kind : TreeForm.Kind.values()) {
					int x = 900 + 41 * k;
					int z = -150 + 29 * k;
					TreeForm form = TreeForm.of(kind).toward(0.7 * k);
					AgeClass age = AgeClass.values()[k % 3];
					CrownLayer layer = k % 5 == 0 ? CrownLayer.SUBCANOPY : CrownLayer.CANOPY;
					tree(w, s, layer, age, seed, x, z, k % 3 == 0 ? 0 : 1, k % 4, TreeSize.ONE, form, crowns, session, stands);
					k++;
				}
				for (TreeSize size : sizes) {
					int x = -1300 + 47 * k;
					int z = -900 + 19 * k;
					AgeClass age = AgeClass.values()[(k + 1) % 3];
					tree(w, s, CrownLayer.CANOPY, age, seed, x, z, k % 2, (k + 1) % 4, size, TreeForm.NORMAL, crowns, session, stands);
					k++;
				}
			}
			// Stand trees: the kept candidates of a few chunks with their territories, trunks and open land.
			int[][] chunks = {{3, -2}, {-7, 5}, {12, 9}};
			for (int[] ch : chunks) {
				for (CrownTerritory t : session.chunk(ch[0], ch[1], null)) {
					CrownTerritories.Site site = crowns.site(t.x(), t.z());
					Species s = all.get(Math.floorMod(t.x() * 7 + t.z() * 3, all.size()));
					TreeForm form = k % 9 == 0 ? TreeForm.of(TreeForm.Kind.values()[k % 8]) : TreeForm.NORMAL;
					tree(w, s, t.layer(), site.age(), seed, t.x(), t.z(), 2, 1 + k % 3, TreeSize.ONE, form, crowns, session, stands);
					k++;
				}
			}
		}
	}

	static void deadwood(PrintWriter w) {
		List<Species> all = species();
		Stands stands = new Stands();
		int idx = 0;
		DeadwoodPlan.Kind[] kinds = DeadwoodPlan.Kind.values();
		for (long seed : SEEDS) {
			for (Species s : all) {
				for (DeadwoodPlan.Kind kind : kinds) {
					for (int nat = 0; nat < 2; nat++) {
						int x = 2000 + 61 * idx;
						int z = -3000 + 17 * idx;
						int gm = 1 + idx % 3;
						int y = baseY(gm, x, z);
						boolean natural = nat == 1;
						AgeClass age = DeadwoodPlan.deadAge(AgeClass.values()[idx % 3], natural);
						CrownLayer layer = kind == DeadwoodPlan.Kind.STUMP ? CrownLayer.CANOPY : DeadwoodPlan.layer(seed, s, natural, x, z);
						TreeForm.Kind form = idx % 7 == 0 ? TreeForm.Kind.values()[idx % 8] : TreeForm.Kind.NORMAL;
						DeadwoodPlan.Request r = new DeadwoodPlan.Request(s, kind, layer, age, natural, seed, x, y, z, ground(gm), form);
						DeadwoodVoxels v = DeadwoodPlan.plan(r);
						w.println("dead " + idx + " " + s.ordinal() + " " + kind.ordinal() + " " + layer.ordinal() + " " + age.ordinal() + " "
								+ (natural ? 1 : 0) + " " + seed + " " + x + " " + y + " " + z + " " + gm + " " + form.ordinal() + " | "
								+ v.direction() + " " + woodHash(v.wood()) + " " + hash(v.soil()) + " " + hash(v.soilType()) + " "
								+ hash(v.pit()) + " " + hash(v.cover()) + " " + hash(v.coverType()) + " " + hash(v.coverWood()) + " "
								+ hash(v.lyingStem()));
						if (idx % 20 == 0) {
							full(w, "d", idx, v.wood());
						}
						idx++;
					}
				}
			}
			// The draws of a stand: dead trees, their layers, requests and birches.
			for (int i = 0; i < 300; i++) {
				int x = -5000 + 97 * i;
				int z = 4000 - 61 * i;
				Species s = all.get(i % all.size());
				TreeForm.Kind form = TreeForm.Kind.values()[i % 8];
				boolean natural = i % 2 == 0;
				DeadwoodPlan.Kind dt = DeadwoodPlan.deadTree(seed, s, form, natural, x, z);
				DeadwoodPlan.Request rq = DeadwoodPlan.request(seed, s, form, i % 3 == 0, stands, x, 64, z, ground(1));
				w.println("deaddraw " + seed + " " + s.ordinal() + " " + form.ordinal() + " " + (natural ? 1 : 0) + " " + x + " " + z + " "
						+ (dt == null ? -1 : dt.ordinal()) + " " + DeadwoodPlan.layer(seed, s, natural, x, z).ordinal() + " "
						+ (DeadwoodPlan.birchDraw(seed, x, z) ? 1 : 0) + " " + (i % 3 == 0 ? 1 : 0) + " "
						+ (rq == null ? "-1 -1 -1 -1" : rq.kind().ordinal() + " " + rq.layer().ordinal() + " " + rq.age().ordinal() + " "
								+ (rq.natural() ? 1 : 0)));
			}
		}
	}

	static String rootHash(RootVoxels v) {
		long f = FNV;
		for (int i = 0; i < v.flareCount(); i++) {
			f = fnv(f, v.flareX(i));
			f = fnv(f, v.flareY(i));
			f = fnv(f, v.flareZ(i));
			f = fnv(f, v.flareRadius(i));
			f = fnv(f, v.flareParent(i));
			f = fnv(f, v.flareParentIndex(i));
		}
		long r = FNV;
		for (int i = 0; i < v.rootCount(); i++) {
			r = fnv(r, v.rootX(i));
			r = fnv(r, v.rootY(i));
			r = fnv(r, v.rootZ(i));
			r = fnv(r, v.rootRadius(i));
			r = fnv(r, v.rootParent(i));
			r = fnv(r, v.rootParentIndex(i));
			r = fnv(r, v.rootKind(i));
		}
		long d = FNV;
		for (int i = 0; i < v.dirtCount(); i++) {
			d = fnv(d, v.dirtX(i));
			d = fnv(d, v.dirtY(i));
			d = fnv(d, v.dirtZ(i));
		}
		return v.flareCount() + " " + f + " " + v.rootCount() + " " + r + " " + v.dirtCount() + " " + d;
	}

	static void roots(PrintWriter w) {
		List<Species> all = species();
		Stands stands = new Stands();
		int idx = 0;
		for (long seed : SEEDS) {
			CrownTerritories crowns = new CrownTerritories(seed, stands);
			CrownTerritories.Session session = crowns.session();
			for (Species s : all) {
				for (CrownLayer layer : CrownLayer.values()) {
					for (AgeClass age : AgeClass.values()) {
						int x = -2500 + 43 * idx;
						int z = 1700 - 37 * idx;
						int gm = 1 + idx % 3;
						int base = 1 + idx % 7;
						boolean peat = idx % 11 == 0;
						root(w, idx++, s, layer, age, seed, x, z, gm, base, peat, false, null);
					}
				}
				double[][] lat = RootPlan.laterals(s, CrownLayer.CANOPY, AgeClass.OLD_GROWTH, seed, 77 * idx, -13 * idx, 1 + idx % 7);
				StringBuilder b = new StringBuilder("lat " + seed + " " + s.ordinal() + " " + 77 * idx + " " + -13 * idx + " "
						+ (1 + idx % 7) + " " + lat.length);
				for (double[] l : lat) {
					b.append(' ').append(GoldenDump.d(l[0])).append(' ').append(GoldenDump.d(l[1])).append(' ').append(GoldenDump.d(l[2]));
				}
				w.println(b);
			}
			int[][] chunks = {{3, -2}, {-7, 5}};
			int k = 0;
			for (int[] ch : chunks) {
				for (CrownTerritory t : session.chunk(ch[0], ch[1], null)) {
					CrownTerritories.Site site = crowns.site(t.x(), t.z());
					Species s = all.get(Math.floorMod(t.x() * 5 + t.z(), all.size()));
					root(w, idx++, s, t.layer(), site.age(), seed, t.x(), t.z(), 1 + k % 3, 3 + k % 5, false, true, session);
					k++;
				}
			}
		}
	}

	static void root(PrintWriter w, int idx, Species s, CrownLayer layer, AgeClass age, long seed, int x, int z, int gm, int base,
			boolean peat, boolean stand, CrownTerritories.Session session) {
		int y = baseY(gm, x, z);
		RootPlan.Request r = new RootPlan.Request(s, layer, age, seed, x, y, z, base, ground(gm), stand ? session.trunks() : null,
				stand ? session.rootKinds() : null, peat);
		RootVoxels v = RootPlan.plan(r);
		w.println("root " + idx + " " + s.ordinal() + " " + layer.ordinal() + " " + age.ordinal() + " " + seed + " " + x + " " + y + " "
				+ z + " " + gm + " " + base + " " + (peat ? 1 : 0) + " " + (stand ? 1 : 0) + " | " + rootHash(v));
	}

	static void shrubs(PrintWriter w) {
		float[] sizes = {0.2F, 0.5F, 1.0F, 1.4F};
		int idx = 0;
		for (long seed : SEEDS) {
			for (float size : sizes) {
				for (int gm = 0; gm < 4; gm++) {
					for (int p = 0; p < 3; p++) {
						int x = 3100 + 71 * idx;
						int z = -2200 + 13 * idx;
						int y = baseY(gm, x, z);
						CreepingShrubPlan.Ground g = gm == 0 ? CreepingShrubPlan.Ground.FLAT
								: CreepingShrubPlan.Ground.ofTops(ground(gm), x, y, z, 4);
						TreeVoxels v = CreepingShrubPlan.plan(new CreepingShrubPlan.Request(seed, x, y, z, size, g));
						w.println("shrub " + idx + " " + seed + " " + x + " " + y + " " + z + " " + size + " " + gm + " | " + woodHash(v));
						if (idx % 10 == 0) {
							full(w, "s", idx, v);
						}
						idx++;
					}
				}
			}
		}
	}
}
