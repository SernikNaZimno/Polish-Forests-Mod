package pl.polishforests.worldgen.tree;

import java.util.Arrays;
import org.jspecify.annotations.Nullable;
import pl.polishforests.worldgen.habitat.Species;
import pl.polishforests.worldgen.landscape.Noise;

/**
 * The root planner as before step DR-R of docs/05-m3-drzewa.md (a copy of {@link RootPlan}; the request and the kinds are
 * those of the planner): the oracle of {@link RootPlanDrrTest}. Never changed.
 */
final class RootPlanBeforeDrr {
	/** Salt of the root hash (rule ZW-2: a new field, a new salt). */
	public static final String SALT = "feature.tree.roots";
	/** Largest horizontal distance of a root from the trunk column, blocks. */
	public static final int REACH = 8;
	/** Longest root flare, blocks. */
	public static final int FLARE_LENGTH = 4;
	/** Highest stage of a root flare's profile (the stage of its first block is its length; {@code RootFlareBlock}). */
	public static final int MAX_FLARE_STAGE = FLARE_LENGTH;
	/** Least trunk base radius (px) of a tree with root flares (review of I1: thinner trunks stood on a cross of arms). */
	public static final int FLARE_BASE = 4;
	/** Largest turn (radians) of a lateral root from the even fan, and of its heading per block. */
	static final double LATERAL_JITTER = Math.toRadians(30);
	static final double WANDER = Math.toRadians(15);
	/** Largest angle (radians) between a root's heading and the direction away from the trunk. */
	static final double OUTWARD = Math.toRadians(60);
	/** Blocks of ground above every root cell outside the trunk column (the root collar under the trunk has one). */
	public static final int COVER = 2;
	/** Deepest root cell below the top of its column. */
	public static final int MAX_DEPTH = 6;
	/** Largest difference of the ground of a root's column from the trunk's ground, blocks. */
	public static final int MAX_STEP = 6;
	/**
	 * Share of the soil cells next to a root that become rooted dirt (step O2 of docs/04-pionowy-wycinek.md, decision
	 * CP-C.3: 0.15, before 0.3, {@link #LEGACY_DIRT_SHARE}). The only change of the generation's result in step O2.
	 */
	public static final double DIRT_SHARE = 0.15;
	/** The share of rooted dirt before step O2 (I1 … J2). */
	public static final double LEGACY_DIRT_SHARE = 0.3;
	/**
	 * System property that sets the share for a whole run (test switch of step O2: {@code -ProotedDirtShare=0.3} of the
	 * game tests compares the generation with a run before O2 block by block); read once.
	 */
	public static final String DIRT_SHARE_PROPERTY = "polishforests.rootedDirtShare";
	private static final double SHARE = dirtShare(System.getProperty(DIRT_SHARE_PROPERTY));

	/** Root habit of a species [S]. */
	record Habit(int flaresMin, int flaresMax, int flareLength, int lateralsMin, int lateralsMax, double spread,
			int lateralDepth, int depth, int tap, boolean sinkers) {
	}

	/**
	 * Step F4: the root habit on the peat of a bog [S after research/06 §3.1]: the water table stands a few decimeters under
	 * the sphagnum, so the pine grows no taproot and the roots of every species spread right under the cover of the peat
	 * ({@link #COVER}; a shallow plate: the trees of a bog woodland lean and fall with a small, flat root plate). The number and the reach of
	 * the laterals stay those of the species (the windthrows of the dead wood turn up the same laterals).
	 */
	static Habit onPeat(Habit h) {
		return new Habit(h.flaresMin(), h.flaresMax(), h.flareLength(), h.lateralsMin(), h.lateralsMax(), h.spread(),
				Math.min(h.lateralDepth(), COVER), Math.min(h.depth(), COVER + 1), 0, false);
	}

	static Habit habit(Species species) {
		return switch (species) {
			case OAK -> new Habit(4, 6, 3, 4, 6, 0.8, 3, 5, 4, true);
			case BEECH -> new Habit(4, 6, 3, 5, 7, 0.85, 3, 4, 0, true);
			case LINDEN -> new Habit(4, 6, 3, 5, 7, 0.8, 3, 4, 0, true);
			case HORNBEAM -> new Habit(4, 6, 2, 5, 6, 0.75, 3, 4, 0, true);
			case NORWAY_MAPLE -> new Habit(3, 5, 2, 4, 6, 0.75, 3, 4, 2, true);
			case ASH -> new Habit(3, 5, 2, 4, 6, 0.8, 3, 4, 3, false);
			case SPRUCE -> new Habit(4, 6, 4, 6, 8, 1.0, 2, 2, 0, false);
			case SCOTS_PINE -> new Habit(0, 3, 1, 3, 5, 0.75, 3, 3, 5, false);
			case BIRCH -> new Habit(0, 3, 1, 4, 5, 0.65, 2, 3, 0, false);
			// Step F2: black alder, a shallow heart root system in wet soil with short flares (the tussock at its base is
			// written by TreeMoss); elm, a heart root system with buttresses and sinkers in the floodplain.
			case BLACK_ALDER -> new Habit(3, 5, 2, 5, 7, 0.75, 2, 3, 0, false);
			case ELM -> new Habit(4, 6, 3, 4, 6, 0.85, 3, 4, 3, true);
			// Step F3: the fir, a deep heart and tap root system (the most windfirm conifer of the mountains) with strong
			// flares on the slopes; the sycamore, a heart root system with sinkers that anchors it in the scree of the
			// ravines.
			case FIR -> new Habit(4, 6, 3, 5, 7, 0.9, 3, 5, 4, true);
			case SYCAMORE_MAPLE -> new Habit(4, 6, 3, 5, 7, 0.8, 3, 4, 2, true);
			// Step F5: the white willow, a broad and shallow heart root system on the wet alluvium (the willows of the banks
			// are thrown by the floods with a flat plate); the poplar, large flares at the base of the old trees and long,
			// shallow laterals with sinkers.
			case WHITE_WILLOW -> new Habit(4, 6, 3, 5, 7, 0.9, 2, 3, 0, false);
			case POPLAR -> new Habit(5, 7, 4, 5, 7, 1.0, 2, 4, 2, true);
			// Step F6: the gray alder, a shallow, wide root system on the gravel of the mountain streams with short flares
			// (its root suckers are the stool shoots of the planner); the rowan, a shallow heart root system with small
			// flares. The spruce keeps its shallow plate of step I1 (laterals 2 blocks deep, no taproot), the windthrows of
			// the montane spruce forest.
			case GRAY_ALDER -> new Habit(2, 4, 2, 5, 7, 0.8, 2, 3, 0, false);
			case ROWAN -> new Habit(2, 4, 1, 4, 6, 0.7, 2, 3, 0, false);
			// Step TT4: the stone pine, a deep anchoring root system (a short tap root, strong laterals wedged into the
			// cracks of the granite, sinkers) with low, strong flares, the most windfirm tree of the timberline; the larch, a
			// deep heart root system with a strong tap root and sinkers, windfirm on the slopes.
			case STONE_PINE -> new Habit(3, 5, 2, 4, 6, 0.85, 3, 4, 3, true);
			case LARCH -> new Habit(3, 5, 3, 4, 6, 0.85, 3, 5, 4, true);
			// Step DR2: the aspen, a wide, shallow root system of long laterals with sinkers (the root suckers of its clonal
			// groups grow from them) and small flares, no tap root.
			case ASPEN -> new Habit(2, 4, 2, 5, 7, 0.95, 2, 3, 0, true);
			// Step DR2: the sessile oak, a deep heart root system with a strong tap root, as the pedunculate oak's.
			case SESSILE_OAK -> new Habit(4, 6, 3, 4, 6, 0.8, 3, 5, 4, true);
			default -> throw new IllegalArgumentException("no root habit for " + species);
		};
	}

	private static final ThreadLocal<Workspace> WORKSPACE = ThreadLocal.withInitial(Workspace::new);

	private RootPlanBeforeDrr() {
	}

	/** Plans the roots of the request (thread-local working arrays). */
	public static RootVoxels plan(RootPlan.Request request) {
		return WORKSPACE.get().plan(request, SHARE);
	}

	/** Plans the roots of the request with another share of rooted dirt (tests of step O2). */
	static RootVoxels plan(RootPlan.Request request, double dirtShare) {
		return WORKSPACE.get().plan(request, dirtShare);
	}

	/** The share of rooted dirt of this run: {@link #DIRT_SHARE}, or the value of {@link #DIRT_SHARE_PROPERTY}. */
	public static double dirtShare() {
		return SHARE;
	}

	static double dirtShare(String property) {
		if (property == null || property.isBlank()) {
			return DIRT_SHARE;
		}
		double v = Double.parseDouble(property.trim());
		if (!(v >= 0 && v <= 1)) {
			throw new IllegalArgumentException(DIRT_SHARE_PROPERTY + " must lie in [0, 1]: " + property);
		}
		return v;
	}

	/** Whether a species has a root habit (the species of the tree planner). */
	public static boolean supported(Species species) {
		return SpeciesShape.supported(species);
	}

	/**
	 * The lateral roots of a tree as the planner draws them: per lateral its azimuth (radians, 0 = east, π/2 = south),
	 * horizontal length (blocks) and first radius (px). The windthrows of the dead wood planner turn the roots of a fallen
	 * tree up with its root plate from the same values (step I1, {@link DeadwoodPlan}).
	 */
	public static double[][] laterals(Species species, CrownLayer layer, AgeClass age, long worldSeed, int x, int z, int baseRadius) {
		Habit h = habit(species);
		Random rnd = new Random(noise(worldSeed).hash(x, z, salt(species, layer, age) ^ 0x1A7E_0000_0000L));
		boolean young = age == AgeClass.POLE_STAGE || layer != CrownLayer.CANOPY;
		int n = young ? 2 + (int) (rnd.next() * 2) : h.lateralsMin() + (int) (rnd.next() * (h.lateralsMax() - h.lateralsMin() + 1));
		double crown = SpeciesShape.of(species).crownRadius().get(age) * (layer == CrownLayer.CANOPY ? 1.0 : 0.7);
		int collar = collarRadius(layer, baseRadius);
		double a0 = rnd.next() * 2 * Math.PI;
		double[][] out = new double[n][];
		for (int i = 0; i < n; i++) {
			// Review of I1: each root turned on its own by up to 30° and of its own length (an even fan of equal roots read as
			// a pinwheel from above).
			double azimuth = a0 + 2 * Math.PI * i / n + LATERAL_JITTER * (2 * rnd.next() - 1);
			double length = Math.clamp(h.spread() * crown * (0.6 + 0.6 * rnd.next()) * (young ? 0.6 : 1.0), 2, REACH);
			int radius = Math.clamp(collar - 1 - (i % 2), 1, young ? 1 : 3);
			out[i] = new double[] {azimuth, length, radius};
		}
		return out;
	}

	private static int collarRadius(CrownLayer layer, int baseRadius) {
		return Math.clamp(Math.min(baseRadius, 7), 1, layer == CrownLayer.CANOPY ? 5 : 2);
	}

	private static long salt(Species species, CrownLayer layer, AgeClass age) {
		return ((long) species.ordinal() << 8) | ((long) layer.ordinal() << 4) | age.ordinal();
	}

	/** The noise of the salt for the last world seed of a thread. */
	private record SeededNoise(long worldSeed, Noise noise) {
	}

	private static final ThreadLocal<SeededNoise> NOISE = new ThreadLocal<>();

	private static Noise noise(long worldSeed) {
		SeededNoise n = NOISE.get();
		if (n == null || n.worldSeed() != worldSeed) {
			n = new SeededNoise(worldSeed, new Noise(worldSeed).derive(SALT));
			NOISE.set(n);
		}
		return n.noise();
	}

	/** SplitMix random numbers from a seed. */
	static final class Random {
		private long state;

		Random(long seed) {
			state = seed;
		}

		double next() {
			state += 0x9E3779B97F4A7C15L;
			long z = state;
			z = (z ^ (z >>> 30)) * 0xBF58476D1CE4E5B9L;
			z = (z ^ (z >>> 27)) * 0x94D049BB133111EBL;
			z ^= z >>> 31;
			return (z >>> 11) * 0x1.0p-53;
		}
	}

	/** Working arrays of one thread. */
	private static final class Workspace {
		private static final int SIDE = 2 * REACH + 1;
		/** dy of the box: from -DEPTH_OFF to HEIGHT - DEPTH_OFF - 1. */
		private static final int DEPTH_OFF = 16;
		private static final int HEIGHT = 24;
		private static final int CELLS = SIDE * SIDE * HEIGHT;
		private static final byte NONE = 0;
		private static final byte ROOT = 1;
		private static final byte DIRT = 2;
		private static final byte FLARE = 3;

		private final int[] stamp = new int[CELLS];
		private final byte[] cell = new byte[CELLS];
		private final int[] index = new int[CELLS];
		private int current;
		// Columns: their top (memo) and whether they belong to the tree (0 unknown, 1 own, 2 not).
		private final int[] columnStamp = new int[SIDE * SIDE];
		private final int[] columnTop = new int[SIDE * SIDE];
		private final byte[] owned = new byte[SIDE * SIDE];
		// Candidates around the trunk (other than the trunk itself), by distance.
		private int[] kx = new int[128];
		private int[] kz = new int[128];
		private int[] kd = new int[128];
		private byte[] kk = new byte[128];
		private int candidates;
		// Output lists.
		private int flares;
		private int[] fPos = new int[32];
		private byte[] fRadius = new byte[32];
		private byte[] fParent = new byte[32];
		private int[] fParentIndex = new int[32];
		private int roots;
		private int[] rPos = new int[512];
		private byte[] rRadius = new byte[512];
		private byte[] rParent = new byte[512];
		private int[] rParentIndex = new int[512];
		private byte[] rKind = new byte[512];
		private int dirts;
		private int[] dPos = new int[1024];
		// The request.
		private RootPlan.Request request;
		private int top0;
		private Random rnd;
		private long cellSeed;
		private double dirtShare;

		RootVoxels plan(RootPlan.Request r, double share) {
			request = r;
			dirtShare = share;
			if (++current == 0) {
				Arrays.fill(stamp, 0);
				Arrays.fill(columnStamp, 0);
				current = 1;
			}
			flares = 0;
			roots = 0;
			dirts = 0;
			if (r.layer() == CrownLayer.REGENERATION || !supported(r.species())) {
				return RootVoxels.empty(r.x(), r.y(), r.z());
			}
			top0 = r.y() - 1;
			if (top(0, 0) != top0) {
				return RootVoxels.empty(r.x(), r.y(), r.z());
			}
			long h = noise(r.worldSeed()).hash(r.x(), r.z(), salt(r.species(), r.layer(), r.age()));
			rnd = new Random(h);
			cellSeed = Noise.mix(h ^ 0x2545F4914F6CDD1DL);
			candidates(r);
			Habit habit = r.peat() ? onPeat(habit(r.species())) : habit(r.species());
			int base = Math.min(r.baseRadius(), 7);
			flares(habit, base);
			underground(habit, base);
			exposure();
			rootedDirt();
			return result();
		}

		// ------------------------------------------------------------------ columns

		private int col(int dx, int dz) {
			return (dx + REACH) * SIDE + dz + REACH;
		}

		private boolean inReach(int dx, int dz) {
			return Math.abs(dx) <= REACH && Math.abs(dz) <= REACH;
		}

		/**
		 * Whether a column lies within {@value #REACH} blocks of the trunk (the disc of the root system): every candidate that
		 * can be nearer such a column than the trunk is then within twice that, in the box of {@link #candidates}.
		 */
		private boolean inDisc(int dx, int dz) {
			return dx * dx + dz * dz <= REACH * REACH;
		}

		/** Top of the ground of a column (relative offsets), or UNKNOWN; also UNKNOWN when it differs too much. */
		private int top(int dx, int dz) {
			int c = col(dx, dz);
			if (columnStamp[c] != current) {
				columnStamp[c] = current;
				int t = request.ground().top(request.x() + dx, request.z() + dz);
				columnTop[c] = t;
				owned[c] = 0;
			}
			int t = columnTop[c];
			if (t == TreeShapePlan.Ground.UNKNOWN || Math.abs(t - (request.y() - 1)) > MAX_STEP) {
				return TreeShapePlan.Ground.UNKNOWN;
			}
			return t;
		}

		private void candidates(RootPlan.Request r) {
			candidates = 0;
			if (r.trunks() == null) {
				return;
			}
			int reach = 2 * REACH + 1;
			r.trunks().forEach(r.x() - reach, r.z() - reach, r.x() + reach, r.z() + reach, (cx, cz) -> {
				if (cx == r.x() && cz == r.z()) {
					return;
				}
				if (candidates == kx.length) {
					kx = Arrays.copyOf(kx, 2 * candidates);
					kz = Arrays.copyOf(kz, 2 * candidates);
					kd = Arrays.copyOf(kd, 2 * candidates);
					kk = Arrays.copyOf(kk, 2 * candidates);
				}
				kx[candidates] = cx - r.x();
				kz[candidates] = cz - r.z();
				kd[candidates] = (cx - r.x()) * (cx - r.x()) + (cz - r.z()) * (cz - r.z());
				kk[candidates] = (byte) (r.kinds() == null ? RootPlan.Kinds.FLARES : r.kinds().kind(cx, cz));
				candidates++;
			});
			// Sort by distance (then x, then z) for the early exit of the region tests; a simple insertion sort.
			for (int i = 1; i < candidates; i++) {
				int x = kx[i];
				int z = kz[i];
				int d = kd[i];
				byte k = kk[i];
				int j = i - 1;
				while (j >= 0 && (kd[j] > d || kd[j] == d && (kx[j] > x || kx[j] == x && kz[j] > z))) {
					kx[j + 1] = kx[j];
					kz[j + 1] = kz[j];
					kd[j + 1] = kd[j];
					kk[j + 1] = kk[j];
					j--;
				}
				kx[j + 1] = x;
				kz[j + 1] = z;
				kd[j + 1] = d;
				kk[j + 1] = k;
			}
		}

		/**
		 * Whether a column belongs to the tree's Voronoi cell among the candidates: strictly nearer than every other one, a
		 * tie going to the lower x, then z (both trees decide alike, so the cells never overlap).
		 */
		private boolean own(int dx, int dz) {
			int c = col(dx, dz);
			top(dx, dz);
			if ((owned[c] & 3) == 0) {
				owned[c] |= (byte) (nearer(dx, dz, RootPlan.Kinds.ROOTS) ? 1 : 2);
			}
			return (owned[c] & 3) == 1;
		}

		/** Whether a column belongs to the tree's Voronoi cell among the candidates that may grow flares. */
		private boolean ownFlare(int dx, int dz) {
			int c = col(dx, dz);
			top(dx, dz);
			if ((owned[c] & 12) == 0) {
				owned[c] |= (byte) (nearer(dx, dz, RootPlan.Kinds.FLARES) ? 4 : 8);
			}
			return (owned[c] & 12) == 4;
		}

		/**
		 * Whether column (dx, dz) is nearer the trunk than every other candidate of at least the given kind ({@link RootPlan.Kinds}),
		 * a tie going to the lower x, then z: the tree's Voronoi cell among them (exact in integers).
		 */
		private boolean nearer(int dx, int dz, int kind) {
			int dt = dx * dx + dz * dz;
			for (int i = 0; i < candidates; i++) {
				// A candidate more than 2 rt from the trunk is more than rt from the column (rt the column's distance).
				if (kd[i] > 4 * dt) {
					break;
				}
				if (kk[i] < kind) {
					continue;
				}
				int ex = dx - kx[i];
				int ez = dz - kz[i];
				int dk = ex * ex + ez * ez;
				if (dk < dt || dk == dt && (kx[i] < 0 || kx[i] == 0 && kz[i] < 0)) {
					return false;
				}
			}
			return true;
		}

		/** Whether any other candidate (of any kind) stands within one block of column (dx, dz), diagonals too. */
		private boolean nextToCandidate(int dx, int dz) {
			for (int i = 0; i < candidates; i++) {
				if (kd[i] > (Math.abs(dx) + Math.abs(dz) + 2) * (Math.abs(dx) + Math.abs(dz) + 2)) {
					break;
				}
				if (Math.abs(kx[i] - dx) <= 1 && Math.abs(kz[i] - dz) <= 1) {
					return true;
				}
			}
			return false;
		}

		// ------------------------------------------------------------------ cells

		private int cellOf(int dx, int dy, int dz) {
			return (col(dx, dz) * HEIGHT) + dy + DEPTH_OFF;
		}

		private boolean inBox(int dx, int dy, int dz) {
			return inReach(dx, dz) && dy >= -DEPTH_OFF && dy < HEIGHT - DEPTH_OFF;
		}

		private byte at(int dx, int dy, int dz) {
			if (!inBox(dx, dy, dz)) {
				return NONE;
			}
			int c = cellOf(dx, dy, dz);
			return stamp[c] == current ? cell[c] : NONE;
		}

		private void mark(int dx, int dy, int dz, byte kind, int i) {
			int c = cellOf(dx, dy, dz);
			stamp[c] = current;
			cell[c] = kind;
			index[c] = i;
		}

		private double cellUnit(int dx, int dy, int dz, long salt) {
			long k = Noise.mix(cellSeed ^ Noise.key(dx * 73856093L + dz, dy, salt));
			return (k >>> 11) * 0x1.0p-53;
		}

		// ------------------------------------------------------------------ flares

		private static final int[][] FACES = {{0, -1}, {1, 0}, {0, 1}, {-1, 0}};

		private void flares(Habit h, int base) {
			RootPlan.Request r = request;
			if (r.layer() != CrownLayer.CANOPY || r.age() == AgeClass.POLE_STAGE || base < FLARE_BASE) {
				return;
			}
			boolean old = r.age() == AgeClass.OLD_GROWTH;
			double drawn = h.flaresMin() + rnd.next() * (h.flaresMax() - h.flaresMin() + 1);
			// Review of I1: a mature tree has one or two short flares, an old one up to four, a full cross only now and then.
			int count = Math.min(4, (int) Math.floor(old ? drawn : 0.35 * drawn));
			if (count == 4 && rnd.next() < 0.35) {
				count = 3;
			}
			int longest = old ? h.flareLength() : Math.max(1, h.flareLength() - 1);
			int[] order = {0, 1, 2, 3};
			for (int i = 3; i > 0; i--) {
				int j = (int) (rnd.next() * (i + 1));
				int t = order[i];
				order[i] = order[j];
				order[j] = t;
			}
			for (int k = 0; k < count; k++) {
				flare(order[k], longest - (int) (rnd.next() * Math.min(2, longest)));
			}
		}

		/**
		 * Lays one flare straight out from a face of the trunk (review of I1: a flare turned off its face became an elbow or
		 * a crossbar on the grid): as many of its {@code length} blocks as fit, with the stages n, n - 1, …, 1 from the trunk
		 * outwards (n the blocks that fit), so its top falls from block to block and its last block runs out into the ground.
		 */
		private void flare(int face, int length) {
			int fx = FACES[face][0];
			int fz = FACES[face][1];
			int fit = 0;
			while (fit < length && flareCell(fx * (fit + 1), fz * (fit + 1), fx * fit, fz * fit)) {
				fit++;
			}
			int dir = TreeVoxelsDirs.of(-fx, 0, -fz);
			int prev = -1;
			for (int k = 1; k <= fit; k++) {
				prev = addFlare(fx * k, fz * k, fit - k + 1, dir, prev);
			}
		}

		private boolean flareCell(int x, int z, int px, int pz) {
			if (Math.abs(x) > FLARE_LENGTH + 1 || Math.abs(z) > FLARE_LENGTH + 1 || (x == 0 && z == 0)) {
				return false;
			}
			if (top(x, z) != top0 || at(x, 0, z) != NONE) {
				return false;
			}
			// No other trunk candidate within one block, and the flare block and its eight neighbors in the tree's own Voronoi
			// cell among the candidates that may grow flares: a flare of another tree, whose block and neighbors lie in that
			// tree's cell, can then never be next to it.
			if (nextToCandidate(x, z)) {
				return false;
			}
			for (int ox = -1; ox <= 1; ox++) {
				for (int oz = -1; oz <= 1; oz++) {
					int nx = x + ox;
					int nz = z + oz;
					if (!(nx == 0 && nz == 0) && (!inReach(nx, nz) || !ownFlare(nx, nz))) {
						return false;
					}
				}
			}
			// Never face to face with the trunk (but from it) or another flare block (but its parent).
			for (int[] f : FACES) {
				int nx = x + f[0];
				int nz = z + f[1];
				if (nx == px && nz == pz) {
					continue;
				}
				if (nx == 0 && nz == 0 || at(nx, 0, nz) == FLARE) {
					return false;
				}
			}
			return true;
		}

		private int addFlare(int x, int z, int radius, int dir, int parent) {
			if (flares == fPos.length) {
				fPos = Arrays.copyOf(fPos, 2 * flares);
				fRadius = Arrays.copyOf(fRadius, 2 * flares);
				fParent = Arrays.copyOf(fParent, 2 * flares);
				fParentIndex = Arrays.copyOf(fParentIndex, 2 * flares);
			}
			fPos[flares] = RootVoxels.pack(x, 0, z);
			fRadius[flares] = (byte) radius;
			fParent[flares] = (byte) dir;
			fParentIndex[flares] = parent;
			mark(x, 0, z, FLARE, flares);
			return flares++;
		}

		// ------------------------------------------------------------------ roots in the soil

		private void underground(Habit h, int base) {
			RootPlan.Request r = request;
			boolean young = r.age() == AgeClass.POLE_STAGE || r.layer() != CrownLayer.CANOPY;
			int collarR = collarRadius(r.layer(), base);
			// The root collar under the top ground block of the trunk column.
			int collar = addRoot(0, -2, 0, collarR, TreeVoxels.UP, -1);
			// The taproot.
			int tap = young ? Math.min(h.tap(), 2) : h.tap();
			int parent = collar;
			for (int k = 1; k <= tap; k++) {
				int dy = -2 - k;
				if (top0 - (r.y() + dy) > MAX_DEPTH) {
					break;
				}
				parent = addRoot(0, dy, 0, Math.max(1, collarR - k), TreeVoxels.UP, parent);
			}
			double[][] laterals = laterals(r.species(), r.layer(), r.age(), r.worldSeed(), r.x(), r.z(), base);
			int depth = young ? Math.min(h.depth(), 3) : h.depth();
			for (int i = 0; i < laterals.length; i++) {
				double azimuth = laterals[i][0];
				double length = laterals[i][1];
				int radius = (int) laterals[i][2];
				Random w = new Random(Noise.mix(cellSeed ^ (0x7A1EL + 31L * i)));
				int d0 = h.lateralDepth() > COVER && w.next() < 0.5 ? COVER + 1 : COVER;
				int end = strand(collar, 0, 0, azimuth, length, radius, d0, h.lateralDepth(), w);
				if (end < 0) {
					continue;
				}
				// A side root from about the middle, and the sinkers, from the root blocks of the lateral's path.
				if (!young || i % 2 == 0) {
					branchOff(Arrays.copyOf(path, pathLength), i, azimuth, h, depth);
				}
			}
		}

		/** The side root and the sinkers of lateral i from the root blocks of its path (one per column, outwards). */
		private void branchOff(int[] lateral, int i, double azimuth, Habit h, int depth) {
			if (lateral.length == 0) {
				return;
			}
			Random b = new Random(Noise.mix(cellSeed ^ (0x51DEL + i)));
			int from = lateral[Math.min(lateral.length - 1, (int) (lateral.length * (0.3 + 0.25 * b.next())))];
			double turn = Math.toRadians(25 + 20 * b.next()) * (b.next() < 0.5 ? -1 : 1);
			// Only a lateral of at least 4 columns branches (the side root of a short one read as a hook at its end).
			if (lateral.length >= 4) {
				strand(from, RootVoxels.unpackX(rPos[from]), RootVoxels.unpackZ(rPos[from]), azimuth + turn, lateral.length * 0.45,
						1, COVER, h.lateralDepth(), b);
			}
			if (h.sinkers()) {
				for (double share : new double[] {0.35, 0.7}) {
					int si = lateral[Math.min(lateral.length - 1, (int) (lateral.length * share))];
					int x = RootVoxels.unpackX(rPos[si]);
					int y = RootVoxels.unpackY(rPos[si]);
					int z = RootVoxels.unpackZ(rPos[si]);
					int top = top(x, z);
					int prev = si;
					for (int dy = y - 1; top - (request.y() + dy) <= depth && prev >= 0; dy--) {
						prev = rootCell(x, dy, z, 1, TreeVoxels.UP, prev);
					}
				}
			}
		}

		// The root blocks of the last strand's path, one per column it entered.
		private int[] path = new int[64];
		private int pathLength;
		// The strand being drawn: its column, height (dy) and last root block.
		private int sx;
		private int sz;
		private int sy;
		private int sPrev;

		/**
		 * One root from root block {@code from} (in column (fx, fz)) for {@code length} blocks, at a depth running from d0 to
		 * d1 blocks below the top of each column, the radius falling to 1 px; returns its last block or -1 when it could not
		 * start. Review of I1: its heading starts at the azimuth and wanders by up to {@link #WANDER} a block (the random
		 * numbers {@code w}), never more than {@link #OUTWARD} off the direction away from the trunk, so the root bends
		 * softly and never turns back; the path is followed by half blocks and goes from column to column through a shared
		 * face (across a corner through the column whose side it crosses first), so the staircase of a slanting root is
		 * even and ends in no hook. The root blocks of the columns it enters are in {@link #path}.
		 */
		private int strand(int from, int fx, int fz, double azimuth, double length, int radius, int d0, int d1, Random w) {
			double px = fx + 0.5;
			double pz = fz + 0.5;
			sx = fx;
			sz = fz;
			sy = RootVoxels.unpackY(rPos[from]);
			sPrev = from;
			pathLength = 0;
			lastDx = 0;
			lastDz = 0;
			double heading = azimuth;
			double travelled = 0;
			while (travelled < length - 1e-9) {
				heading += 0.5 * WANDER * (2 * w.next() - 1);
				if (px != 0.5 || pz != 0.5) {
					double out = Math.atan2(pz - 0.5, px - 0.5);
					heading = out + Math.clamp(Math.IEEEremainder(heading - out, 2 * Math.PI), -OUTWARD, OUTWARD);
				}
				double nx = px + 0.5 * Math.cos(heading);
				double nz = pz + 0.5 * Math.sin(heading);
				travelled += 0.5;
				double t = Math.min(1, travelled / length);
				int cx = (int) Math.floor(nx);
				int cz = (int) Math.floor(nz);
				boolean go = true;
				if (cx != sx && cz != sz) {
					// Across a corner: first into the face neighbor whose side the segment crosses first.
					double tx = ((cx > sx ? sx + 1 : sx) - px) / (nx - px);
					double tz = ((cz > sz ? sz + 1 : sz) - pz) / (nz - pz);
					go = tx <= tz ? step(cx, sz, length - travelled, t, radius, d0, d1) : step(sx, cz, length - travelled, t, radius, d0, d1);
				}
				if (!go || (cx != sx || cz != sz) && !step(cx, cz, length - travelled, t, radius, d0, d1)) {
					break;
				}
				px = nx;
				pz = nz;
			}
			return pathLength == 0 ? -1 : sPrev;
		}

		// The direction of the strand's last step across (0, 0 before the first).
		private int lastDx;
		private int lastDz;

		/**
		 * A step of the strand into (x, z), except a turn in its last block (with less than a block left a step to the
		 * side of its way would end the root in a hook: the root ends instead).
		 */
		private boolean step(int x, int z, double left, double t, int radius, int d0, int d1) {
			int dx = x - sx;
			int dz = z - sz;
			if (left < 1 && pathLength >= 2 && (dx != lastDx || dz != lastDz)) {
				return false;
			}
			lastDx = dx;
			lastDz = dz;
			return stepTo(x, z, t, radius, d0, d1);
		}

		/** Moves the strand into its face neighbor (x, z) at the share t of its length; false where it has to stop. */
		private boolean stepTo(int x, int z, double t, int radius, int d0, int d1) {
			int px = sx;
			int pz = sz;
			if (!inDisc(x, z)) {
				return false;
			}
			int top = top(x, z);
			if (top == TreeShapePlan.Ground.UNKNOWN || !own(x, z)) {
				return false;
			}
			int d = (int) Math.round(d0 + (d1 - d0) * t);
			int want = top - d - request.y();
			int r = Math.max(1, (int) Math.round(radius * (1 - 0.7 * t)));
			int prev = sPrev;
			if (want < sy) {
				// Down first in the old column, then across.
				for (int dy = sy - 1; dy >= want && prev >= 0; dy--) {
					prev = rootCell(px, dy, pz, r, TreeVoxels.UP, prev);
				}
				sy = want;
			}
			if (prev < 0) {
				return false;
			}
			prev = rootCell(x, sy, z, r, TreeVoxelsDirs.of(px - x, 0, pz - z), prev);
			if (prev < 0) {
				return false;
			}
			if (pathLength == path.length) {
				path = Arrays.copyOf(path, 2 * pathLength);
			}
			path[pathLength++] = prev;
			if (want > sy) {
				// Across first, then up in the new column.
				for (int dy = sy + 1; dy <= want && prev >= 0; dy++) {
					prev = rootCell(x, dy, z, r, TreeVoxels.DOWN, prev);
				}
				sy = want;
			}
			if (prev < 0) {
				return false;
			}
			sx = x;
			sz = z;
			sPrev = prev;
			return true;
		}

		/**
		 * Adds a root block at (dx, dy, dz) with its parent, or goes on through an existing root of the tree there; returns
		 * the block's index, or -1 where no root may be (see the class comment).
		 */
		private int rootCell(int dx, int dy, int dz, int radius, int dir, int parent) {
			if (!inBox(dx, dy, dz) || !inDisc(dx, dz)) {
				return -1;
			}
			byte k = at(dx, dy, dz);
			if (k == ROOT) {
				return index[cellOf(dx, dy, dz)];
			}
			int top = top(dx, dz);
			if (top == TreeShapePlan.Ground.UNKNOWN) {
				return -1;
			}
			int y = request.y() + dy;
			boolean trunkColumn = dx == 0 && dz == 0;
			if (y > top - (trunkColumn ? 1 : COVER) || top - y > MAX_DEPTH || !trunkColumn && !own(dx, dz)) {
				return -1;
			}
			return addRoot(dx, dy, dz, Math.min(radius, rRadius[parent]), dir, parent);
		}

		private int addRoot(int dx, int dy, int dz, int radius, int dir, int parent) {
			if (roots == rPos.length) {
				rPos = Arrays.copyOf(rPos, 2 * roots);
				rRadius = Arrays.copyOf(rRadius, 2 * roots);
				rParent = Arrays.copyOf(rParent, 2 * roots);
				rParentIndex = Arrays.copyOf(rParentIndex, 2 * roots);
				rKind = Arrays.copyOf(rKind, 2 * roots);
			}
			rPos[roots] = RootVoxels.pack(dx, dy, dz);
			rRadius[roots] = (byte) Math.clamp(radius, 1, 7);
			rParent[roots] = (byte) dir;
			rParentIndex[roots] = parent;
			rKind[roots] = RootVoxels.ROOT;
			mark(dx, dy, dz, ROOT, roots);
			return roots++;
		}

		// ------------------------------------------------------------------ walls of the ground and rooted dirt

		/**
		 * Root cells with a side towards a lower or unknown column turn into rooted dirt. (No root sticks out of such a wall:
		 * a block in the open air above lower ground could take the place of another tree's trunk, a log or a plant, and the
		 * result would depend on the order of the writes.)
		 */
		private void exposure() {
			int n = roots;
			for (int i = 0; i < n; i++) {
				int x = RootVoxels.unpackX(rPos[i]);
				int dy = RootVoxels.unpackY(rPos[i]);
				int z = RootVoxels.unpackZ(rPos[i]);
				int y = request.y() + dy;
				boolean exposed = false;
				for (int[] f : FACES) {
					int nx = x + f[0];
					int nz = z + f[1];
					int top = inReach(nx, nz) ? top(nx, nz) : TreeShapePlan.Ground.UNKNOWN;
					if (top == TreeShapePlan.Ground.UNKNOWN || y > top) {
						exposed = true;
					}
				}
				if (!exposed) {
					continue;
				}
				rKind[i] = RootVoxels.EXPOSED;
			}
		}

		private static final int[][] SIX = {{0, -1, 0}, {0, 1, 0}, {0, 0, -1}, {0, 0, 1}, {-1, 0, 0}, {1, 0, 0}};

		private void rootedDirt() {
			for (int i = 0; i < roots; i++) {
				if (rKind[i] != RootVoxels.ROOT) {
					continue;
				}
				int x = RootVoxels.unpackX(rPos[i]);
				int dy = RootVoxels.unpackY(rPos[i]);
				int z = RootVoxels.unpackZ(rPos[i]);
				for (int[] s : SIX) {
					int nx = x + s[0];
					int ny = dy + s[1];
					int nz = z + s[2];
					if (!inBox(nx, ny, nz) || !inDisc(nx, nz) || at(nx, ny, nz) != NONE || cellUnit(nx, ny, nz, 0xD127L) >= dirtShare) {
						continue;
					}
					int top = top(nx, nz);
					int y = request.y() + ny;
					if (top == TreeShapePlan.Ground.UNKNOWN || y > top - COVER || top - y > MAX_DEPTH || !(nx == 0 && nz == 0)
							&& !own(nx, nz)) {
						continue;
					}
					if (dirts == dPos.length) {
						dPos = Arrays.copyOf(dPos, 2 * dirts);
					}
					dPos[dirts++] = RootVoxels.pack(nx, ny, nz);
					mark(nx, ny, nz, DIRT, -1);
				}
			}
		}

		private RootVoxels result() {
			RootPlan.Request r = request;
			return new RootVoxels(r.x(), r.y(), r.z(), Arrays.copyOf(fPos, flares), Arrays.copyOf(fRadius, flares),
					Arrays.copyOf(fParent, flares), Arrays.copyOf(fParentIndex, flares), Arrays.copyOf(rPos, roots),
					Arrays.copyOf(rRadius, roots), Arrays.copyOf(rParent, roots), Arrays.copyOf(rParentIndex, roots),
					Arrays.copyOf(rKind, roots), Arrays.copyOf(dPos, dirts));
		}
	}

	/** Directions as {@link TreeVoxels#DOWN} … {@link TreeVoxels#EAST} from a unit step. */
	static final class TreeVoxelsDirs {
		private TreeVoxelsDirs() {
		}

		static int of(int dx, int dy, int dz) {
			if (dy < 0) {
				return TreeVoxels.DOWN;
			}
			if (dy > 0) {
				return TreeVoxels.UP;
			}
			if (dz < 0) {
				return TreeVoxels.NORTH;
			}
			if (dz > 0) {
				return TreeVoxels.SOUTH;
			}
			return dx < 0 ? TreeVoxels.WEST : TreeVoxels.EAST;
		}
	}
}
