package pl.polishforests.worldgen.feature.plan;

import java.util.ArrayList;
import java.util.List;
import pl.polishforests.worldgen.habitat.Habitat;
import pl.polishforests.worldgen.habitat.HabitatBiome;
import pl.polishforests.worldgen.habitat.Zone;
import pl.polishforests.worldgen.landscape.Noise;
import pl.polishforests.worldgen.tree.AgeClass;
import pl.polishforests.worldgen.tree.CrownLayer;
import pl.polishforests.worldgen.tree.PlantationPlan;
import pl.polishforests.worldgen.tree.StandMap;

/**
 * The young stages of the managed stands (step DR3 of docs/05-m3-drzewa.md, M3-5): a pure function of the stand map, the
 * habitat codes, the palette, the world seed and the column (rule ZW-1), shared by the tree stand
 * ({@code TreeStandFeature}), the cost harness and the census simulation of the tests.
 *
 * <p><b>The trees of the stand before the step stay planned</b> ({@link TreeStandPlan#of} does not change): a young stage
 * only leaves out, at writing, the trees whose column it clears ({@link #use}), and plants its own young trees
 * ({@link #plan}). The vacancies and the crown territories of every tree are those of the build before DR3, so the trees of
 * the other stands (rooted outside the stands of a young stage) are the same tree for tree, block for block; the crowns of
 * the trees at the edge of a clearcut keep their shape (a fresh felling edge).
 *
 * <p><b>Uses of a column</b> ({@link Use}) of a forest of the tree planner in a stand of a young stage, outside the zones
 * of the habitat code (the waterside and spring zones keep the stand before the step, also in a selected stand):
 * <ul>
 * <li>{@link AgeClass#CLEARCUT}: bare ({@link Use#CLEAR}: stumps of the felled canopy in the spacing of the previous stand,
 * {@link #STUMP_CHANCE}, and branch piles of thin trunks, {@link #piles}); one or two groups of old trees of the previous
 * stand kept (biogroups of {@value #BIOGROUP_RADIUS_MIN}–{@value #BIOGROUP_RADIUS_MAX} blocks around the stand's site); a
 * mantle of young trees ({@link Use#MANTLE}) within {@value #MANTLE_WIDTH} blocks of a column of another stage, so the
 * edge of the clearcut has a mantle like a forest edge. In the beech and fir forests ({@link #nestForest}) the clearcut is
 * a felling in nests instead (group selection): the stand stays, and nests of {@value #NEST_RADIUS_MIN}–{@value
 * #NEST_RADIUS_MAX} blocks hold young beeches and firs ({@link Use#NEST}); the nest chance ceiling of the stand map is not
 * raised.</li>
 * <li>{@link AgeClass#PLANTATION}: the rows of {@link PlantationPlan} (species of the managed canopy by row, the
 * composition type's canopy where the stand has one), the furrows, the stumps of the previous stand.</li>
 * <li>{@link AgeClass#THICKET}: dense young trees of {@value #THICKET_MIN}–{@value #THICKET_MAX} blocks of the tree planner,
 * a second pattern of candidates of its own salt ({@value #THICKET_SALT}; the M2 pattern unchanged, rule ZW-2), without
 * crown territories and roots.</li>
 * </ul>
 * The densities [S] are here in one place (rule ZM-9).
 */
public final class YoungStandPlan {
	/** Salt of the candidate pattern of the thickets, nests and mantles (the field {@code feature.stand.thicket}, ZM-2). */
	public static final String THICKET_SALT = "feature.stand.thicket";
	/** Salt of the other draws of the young stages (stumps, biogroups, nests, piles, heights; a new field). */
	public static final String DRAWS_SALT = "feature.stand.young_draws";
	/** Side of a cell of the thicket pattern (one candidate per cell), blocks. */
	public static final int THICKET_CELL = 2;
	/** Chance of a thicket candidate to grow a tree: 64 cells per chunk times this, 52 trees per chunk (M3-14: 40–64) [S]. */
	public static final double THICKET_KEEP = 52 / 64.0;
	/** Heights of the thicket trees, blocks (docs/05 DR3: 3–8); the mean of a stand from its own draw, ±1.5 per tree. */
	public static final double THICKET_MIN = 3;
	public static final double THICKET_MAX = 8;
	/** Chance of a candidate in a nest to grow a young tree, and the heights (blocks) [S]. */
	public static final double NEST_KEEP = 0.55;
	public static final double NEST_MIN = 1.5;
	public static final double NEST_MAX = 5;
	/** Chance of a candidate of the mantle of a clearcut to grow a young tree, and the heights (blocks) [S]. */
	public static final double MANTLE_KEEP = 0.35;
	public static final double MANTLE_MIN = 2;
	public static final double MANTLE_MAX = 4.5;
	/** Width of the mantle of a clearcut (blocks from a column of another stage). */
	public static final int MANTLE_WIDTH = 3;
	/**
	 * Chance of a felled canopy tree of the previous stand to leave a stump, by its age class (pole stage, mature, old
	 * growth), for 8–10 stumps per chunk with the stumps of the dead wood palette [Ź R-eko §4.3; S]. Stage 2 of DR3: raised
	 * from 0.5/0.63/0.8 after the census of the game test {@code young} (6.6–8.4 per chunk: some felled trees stand where
	 * no stump fits, and the palette adds few stumps in the cleared columns).
	 */
	public static final double[] STUMP_CHANCE = {0.62, 0.8, 0.95};
	/** Radius of a group of old trees of a clearcut (blocks, both scales: trees keep their size) [S]. */
	public static final double BIOGROUP_RADIUS_MIN = 9;
	public static final double BIOGROUP_RADIUS_MAX = 15;
	/** Chance of a second group, and its distance from the site (blocks) [S]. */
	public static final double BIOGROUP_SECOND = 0.7;
	public static final double BIOGROUP_OFFSET_MIN = 20;
	public static final double BIOGROUP_OFFSET_MAX = 45;
	/** The lattice of the nests of a felling in nests: side, chance of a nest, radius (blocks) [S]. */
	public static final int NEST_CELL = 40;
	public static final double NEST_CHANCE = 0.6;
	public static final double NEST_RADIUS_MIN = 8;
	public static final double NEST_RADIUS_MAX = 13;
	/** The lattice of the branch piles of a clearcut: side and chance of a pile (about half a pile per chunk) [S]. */
	public static final int PILE_CELL = 20;
	public static final double PILE_CHANCE = 0.8;
	/** Chance of a furrow column of a plantation to hold litter (patchy furrows) [S]. */
	public static final double FURROW_COVER = 0.7;

	private static final long STUMP = 1;
	private static final long BIOGROUP = 2;
	private static final long NEST = 3;
	private static final long PILE = 4;
	private static final long HEIGHT = 5;
	private static final long SPECIES = 6;
	private static final long ROW_SPECIES = 7;
	private static final long STAND_HEIGHT = 8;
	private static final long FURROW = 9;

	/** Offsets of the test of the mantle (four axes up to {@link #MANTLE_WIDTH}, four diagonals). */
	private static final int[][] EDGE = {{1, 0}, {-1, 0}, {0, 1}, {0, -1}, {2, 0}, {-2, 0}, {0, 2}, {0, -2}, {3, 0}, {-3, 0},
			{0, 3}, {0, -3}, {2, 2}, {2, -2}, {-2, 2}, {-2, -2}};

	private YoungStandPlan() {
	}

	/** What a column of a young stage holds. */
	public enum Use {
		/** The trees of the stand before the step (no young stage, a zone, a group of old trees, outside a nest). */
		OLD,
		/** A bare clearcut: stumps and branch piles. */
		CLEAR,
		/** The mantle of a clearcut: young trees at its edge. */
		MANTLE,
		/** A plantation in rows. */
		PLANTATION,
		/** A thicket. */
		THICKET,
		/** A nest of a felling in nests (beech and fir forests). */
		NEST
	}

	/** The kind of a young tree. */
	public enum Kind {
		PLANTATION, THICKET, NEST, MANTLE
	}

	/** A young tree: its column, its tree index of the palette, its kind and its height (blocks). */
	public record Planting(int x, int z, int tree, Kind kind, double height) {
	}

	/**
	 * A branch pile of a clearcut: its first column, its axis (along x or z), its length and width (blocks), the radius of
	 * its thin trunks (px) and its tree index (the species of the wood).
	 */
	public record Pile(int x, int z, boolean alongX, int length, int width, int radius, int tree) {
	}

	/**
	 * The young stages of a chunk: the young trees, the furrows of the plantations (bit {@code x * 16 + z} of the four
	 * longs) and the branch piles.
	 */
	public record Chunk(List<Planting> trees, long[] furrows, List<Pile> piles) {
		public static final Chunk EMPTY = new Chunk(List.of(), new long[4], List.of());

		/** Whether local column {@code column} ({@code x * 16 + z}) is a furrow. */
		public boolean furrow(int column) {
			return (furrows[column >>> 6] >>> (column & 63) & 1) != 0;
		}

		public boolean empty() {
			return trees.isEmpty() && piles.isEmpty();
		}
	}

	/** Whether a forest fells in nests instead of clearcuts (the lowland and the Carpathian beech forest, the fir forest). */
	public static boolean nestForest(HabitatBiome biome) {
		return biome == HabitatBiome.LOWLAND_BEECH_FOREST || biome == HabitatBiome.MONTANE_BEECH_FOREST
				|| biome == HabitatBiome.UPLAND_FIR_FOREST;
	}

	/**
	 * The use of world column (x, z) of habitat code {@code code} (see the class comment): {@link Use#OLD} outside the
	 * young stages, outside the forests and in the zones.
	 */
	public static Use use(StandMap stands, long worldSeed, int code, int x, int z) {
		AgeClass young = stands.youngStage(x, z);
		if (young == null) {
			return Use.OLD;
		}
		return use(stands, worldSeed, code, x, z, young);
	}

	private static Use use(StandMap stands, long worldSeed, int code, int x, int z, AgeClass young) {
		HabitatBiome biome = Habitat.biome(code);
		if (biome.group() != HabitatBiome.Group.FOREST || Habitat.zone(code) != Zone.NONE) {
			return Use.OLD;
		}
		return switch (young) {
			case PLANTATION -> Use.PLANTATION;
			case THICKET -> Use.THICKET;
			case CLEARCUT -> {
				if (nestForest(biome)) {
					yield nest(worldSeed, x, z) ? Use.NEST : Use.OLD;
				}
				if (biogroup(stands, worldSeed, x, z)) {
					yield Use.OLD;
				}
				yield edge(stands, x, z) ? Use.MANTLE : Use.CLEAR;
			}
			default -> Use.OLD;
		};
	}

	/**
	 * DP-259: the age class of the trees that stand at world column (x, z), for the command {@code here}: the young stage
	 * where it took the place of the old trees ({@link #use}), else the class of the grown stand, which stays between the
	 * nests of a beech or fir forest, in the groups of old trees of a clearcut and in the zones (along water).
	 */
	public static AgeClass ageAt(StandMap stands, long worldSeed, int code, int x, int z) {
		return use(stands, worldSeed, code, x, z) == Use.OLD ? stands.ageClass(x, z) : stands.stage(x, z);
	}

	/**
	 * Whether a planned tree of the stand before the step at world column (x, z) of a layer leaves a stump when its column
	 * is cleared ({@code use} not {@link Use#OLD} or {@link Use#THICKET}): a canopy tree, with the chance of the age class of
	 * the previous stand ({@link #STUMP_CHANCE}; a thicket's stumps have rotted).
	 */
	public static boolean stump(Use use, CrownLayer layer, AgeClass grown, long worldSeed, int x, int z) {
		if (use == Use.OLD || use == Use.THICKET || layer != CrownLayer.CANOPY) {
			return false;
		}
		int a = Math.min(grown.ordinal(), STUMP_CHANCE.length - 1);
		return draws(worldSeed).unit(x, z, STUMP) < STUMP_CHANCE[a];
	}

	private static Noise draws(long worldSeed) {
		return new Noise(worldSeed).derive(DRAWS_SALT);
	}

	/** Whether world column (x, z) lies in a group of old trees of its clearcut stand (around the stand's site). */
	static boolean biogroup(StandMap stands, long worldSeed, int x, int z) {
		double[] site = stands.standSite(x, z);
		if (site == null) {
			return false;
		}
		long key = stands.standKey(x, z);
		Noise n = draws(worldSeed);
		int i = (int) (key >> 32);
		int j = (int) key;
		double r = BIOGROUP_RADIUS_MIN + (BIOGROUP_RADIUS_MAX - BIOGROUP_RADIUS_MIN) * n.unit(i, j, BIOGROUP);
		double dx = x + 0.5 - site[0];
		double dz = z + 0.5 - site[1];
		if (dx * dx + dz * dz <= r * r) {
			return true;
		}
		if (n.unit(i, j, BIOGROUP + 16) >= BIOGROUP_SECOND) {
			return false;
		}
		double angle = 2 * Math.PI * n.unit(i, j, BIOGROUP + 32);
		double off = BIOGROUP_OFFSET_MIN + (BIOGROUP_OFFSET_MAX - BIOGROUP_OFFSET_MIN) * n.unit(i, j, BIOGROUP + 48);
		double r2 = BIOGROUP_RADIUS_MIN + (BIOGROUP_RADIUS_MAX - BIOGROUP_RADIUS_MIN) * n.unit(i, j, BIOGROUP + 64);
		dx -= off * Math.cos(angle);
		dz -= off * Math.sin(angle);
		return dx * dx + dz * dz <= r2 * r2;
	}

	/** Whether world column (x, z) lies within {@link #MANTLE_WIDTH} blocks of a column that is no clearcut. */
	static boolean edge(StandMap stands, int x, int z) {
		for (int[] o : EDGE) {
			if (stands.youngStage(x + o[0], z + o[1]) != AgeClass.CLEARCUT) {
				return true;
			}
		}
		return false;
	}

	/** Whether world column (x, z) lies in a nest of the lattice of the fellings in nests. */
	static boolean nest(long worldSeed, int x, int z) {
		Noise n = draws(worldSeed);
		int ci = Math.floorDiv(x, NEST_CELL);
		int cj = Math.floorDiv(z, NEST_CELL);
		for (int i = ci - 1; i <= ci + 1; i++) {
			for (int j = cj - 1; j <= cj + 1; j++) {
				if (n.unit(i, j, NEST) >= NEST_CHANCE) {
					continue;
				}
				double cx = (i + n.unit(i, j, NEST + 16)) * NEST_CELL;
				double cz = (j + n.unit(i, j, NEST + 32)) * NEST_CELL;
				double r = NEST_RADIUS_MIN + (NEST_RADIUS_MAX - NEST_RADIUS_MIN) * n.unit(i, j, NEST + 48);
				double dx = x + 0.5 - cx;
				double dz = z + 0.5 - cz;
				if (dx * dx + dz * dz <= r * r) {
					return true;
				}
			}
		}
		return false;
	}

	/**
	 * The young trees, furrows and branch piles of chunk (chunkX, chunkZ) (see the class comment); {@link Chunk#EMPTY}
	 * without a young stage in it.
	 *
	 * @param codes      the habitat codes of the 256 columns (the codes of the trees, with the ecotones)
	 * @param waterDepth the water depth of each column (0: dry; no young tree on water)
	 */
	public static Chunk plan(int[] codes, int[] waterDepth, TreeStandPlan.Palette palette, long worldSeed, int chunkX, int chunkZ,
			TreeStandPlan.Stand stand) {
		StandMap stands = stand.map();
		int minX = chunkX << 4;
		int minZ = chunkZ << 4;
		if (stands == null || !stands.youngNear(minX, minZ, minX + 15, minZ + 15)) {
			return Chunk.EMPTY;
		}
		AgeClass[] stage = null;
		for (int c = 0; c < 256; c++) {
			if (Habitat.biome(codes[c]).group() != HabitatBiome.Group.FOREST) {
				continue;
			}
			AgeClass young = stands.youngStage(minX + (c >> 4), minZ + (c & 15));
			if (young != null) {
				if (stage == null) {
					stage = new AgeClass[256];
				}
				stage[c] = young;
			}
		}
		if (stage == null) {
			return Chunk.EMPTY;
		}
		return plan(codes, waterDepth, palette, worldSeed, minX, minZ, stand, stands, stage);
	}

	private static Chunk plan(int[] codes, int[] waterDepth, TreeStandPlan.Palette palette, long worldSeed, int minX, int minZ,
			TreeStandPlan.Stand stand, StandMap stands, AgeClass[] stage) {
		Noise draws = draws(worldSeed);
		List<Planting> trees = new ArrayList<>();
		long[] furrows = new long[4];
		List<Pile> piles = new ArrayList<>();
		Use[] uses = new Use[256];
		// Plantations: the rows of each plantation stand in the chunk.
		long[] keys = new long[4];
		int nKeys = 0;
		for (int c = 0; c < 256; c++) {
			if (stage[c] != AgeClass.PLANTATION || use(stands, worldSeed, codes[c], minX + (c >> 4), minZ + (c & 15), stage, uses, c)
					!= Use.PLANTATION) {
				continue;
			}
			long key = stands.standKey(minX + (c >> 4), minZ + (c & 15));
			boolean known = false;
			for (int k = 0; k < nKeys; k++) {
				known |= keys[k] == key;
			}
			if (!known) {
				if (nKeys == keys.length) {
					keys = java.util.Arrays.copyOf(keys, 2 * nKeys);
				}
				keys[nKeys++] = key;
			}
		}
		boolean[] planted = new boolean[256];
		for (int k = 0; k < nKeys; k++) {
			long key = keys[k];
			PlantationPlan.Rows rows = PlantationPlan.rows(worldSeed, key);
			PlantationPlan.trees(rows, worldSeed, minX, minZ, 16, (x, z, row, index) -> {
				int c = (x - minX) << 4 | (z - minZ);
				if (stage[c] != AgeClass.PLANTATION || uses[c] != Use.PLANTATION || waterDepth[c] > 0
						|| stands.standKey(x, z) != key) {
					return;
				}
				double u = draws.unit((int) (key >> 32) ^ row * 31, (int) key, ROW_SPECIES);
				int tree = TreeStandPlan.youngTree(palette, codes[c], 0, stand, x, z, TreeStandPlan.YoungList.CANOPY, u);
				if (tree >= 0) {
					trees.add(new Planting(x, z, tree, Kind.PLANTATION, PlantationPlan.height(worldSeed, x, z)));
					planted[c] = true;
				}
			});
			for (int c = 0; c < 256; c++) {
				int x = minX + (c >> 4);
				int z = minZ + (c & 15);
				if (uses[c] == Use.PLANTATION && !planted[c] && waterDepth[c] == 0 && PlantationPlan.furrow(rows, x, z)
						&& stands.standKey(x, z) == key && draws.unit(x, z, FURROW) < FURROW_COVER) {
					furrows[c >>> 6] |= 1L << (c & 63);
				}
			}
		}
		// Thickets, nests and mantles: the candidates of the thicket pattern.
		Noise pattern = new Noise(worldSeed).derive(THICKET_SALT);
		int cells = 16 / THICKET_CELL;
		for (int i = 0; i < cells; i++) {
			for (int j = 0; j < cells; j++) {
				int gx = (minX >> 1) + i;
				int gz = (minZ >> 1) + j;
				long h = pattern.hash(gx, gz);
				int lx = i * THICKET_CELL + (int) (h & 1);
				int lz = j * THICKET_CELL + (int) (h >>> 8 & 1);
				int c = lx << 4 | lz;
				if (stage[c] == null || stage[c] == AgeClass.PLANTATION || waterDepth[c] > 0) {
					continue;
				}
				int x = minX + lx;
				int z = minZ + lz;
				Use use = use(stands, worldSeed, codes[c], x, z, stage, uses, c);
				Kind kind;
				double keep;
				TreeStandPlan.YoungList list;
				switch (use) {
					case THICKET -> {
						kind = Kind.THICKET;
						keep = THICKET_KEEP;
						list = TreeStandPlan.YoungList.CANOPY;
					}
					case NEST -> {
						kind = Kind.NEST;
						keep = NEST_KEEP;
						list = TreeStandPlan.YoungList.GAP_REGENERATION;
					}
					case MANTLE -> {
						kind = Kind.MANTLE;
						keep = MANTLE_KEEP;
						list = TreeStandPlan.YoungList.REGENERATION;
					}
					default -> {
						continue;
					}
				}
				if (unit(Noise.mix(h ^ 0x6B1E_C7A1L)) >= keep) {
					continue;
				}
				double u = draws.unit(x, z, HEIGHT);
				double height = switch (kind) {
					case THICKET -> {
						long key = stands.standKey(x, z);
						double mean = THICKET_MIN + 1 + (THICKET_MAX - THICKET_MIN - 2) * draws.unit((int) (key >> 32), (int) key, STAND_HEIGHT);
						yield Math.clamp(mean + 1.5 * (2 * u - 1), THICKET_MIN, THICKET_MAX);
					}
					case NEST -> NEST_MIN + (NEST_MAX - NEST_MIN) * u;
					default -> MANTLE_MIN + (MANTLE_MAX - MANTLE_MIN) * u;
				};
				int tree = TreeStandPlan.youngTree(palette, codes[c], 0, stand, x, z, list, draws.unit(x, z, SPECIES));
				if (tree >= 0) {
					trees.add(new Planting(x, z, tree, kind, height));
				}
			}
		}
		// Branch piles of the clearcuts: the cells of the pile lattice whose pile starts in the chunk.
		int p0x = Math.floorDiv(minX, PILE_CELL);
		int p1x = Math.floorDiv(minX + 15, PILE_CELL);
		int p0z = Math.floorDiv(minZ, PILE_CELL);
		int p1z = Math.floorDiv(minZ + 15, PILE_CELL);
		for (int i = p0x; i <= p1x; i++) {
			for (int j = p0z; j <= p1z; j++) {
				if (draws.unit(i, j, PILE) >= PILE_CHANCE) {
					continue;
				}
				int x = i * PILE_CELL + (int) (draws.unit(i, j, PILE + 16) * PILE_CELL);
				int z = j * PILE_CELL + (int) (draws.unit(i, j, PILE + 32) * PILE_CELL);
				if (x < minX || x > minX + 15 || z < minZ || z > minZ + 15) {
					continue;
				}
				int c = (x - minX) << 4 | (z - minZ);
				if (stage[c] != AgeClass.CLEARCUT || waterDepth[c] > 0 || use(stands, worldSeed, codes[c], x, z, stage, uses, c) != Use.CLEAR) {
					continue;
				}
				long h = draws.hash(i, j, PILE + 48);
				int tree = TreeStandPlan.youngTree(palette, codes[c], 0, stand, x, z, TreeStandPlan.YoungList.CANOPY, unit(Noise.mix(h)));
				if (tree < 0) {
					continue;
				}
				piles.add(new Pile(x, z, (h & 1) == 0, 3 + (int) (h >>> 1 & 3) % 3, 1 + (int) (h >>> 3 & 1), 1 + (int) (h >>> 4 & 1), tree));
			}
		}
		return new Chunk(List.copyOf(trees), furrows, List.copyOf(piles));
	}

	/** {@link #use} of local column c with its known young stage, memoized in {@code uses}. */
	private static Use use(StandMap stands, long worldSeed, int code, int x, int z, AgeClass[] stage, Use[] uses, int c) {
		Use u = uses[c];
		if (u == null) {
			u = stage[c] == null ? Use.OLD : use(stands, worldSeed, code, x, z, stage[c]);
			uses[c] = u;
		}
		return u;
	}

	/**
	 * The blocks of a branch pile: {x, dy, z} with dy 0 on the ground and 1 on top (the middle line, shorter by one block at
	 * each end; the side line of a pile two blocks wide shorter by one at a random end).
	 */
	public static List<int[]> pileBlocks(Pile p) {
		List<int[]> out = new ArrayList<>();
		for (int w = 0; w < p.width(); w++) {
			int from = w == 0 ? 0 : (p.length() + p.x() + p.z()) % 2;
			int to = w == 0 ? p.length() : p.length() - 1 + from;
			for (int l = from; l < to; l++) {
				out.add(p.alongX() ? new int[] {p.x() + l, 0, p.z() + w} : new int[] {p.x() + w, 0, p.z() + l});
			}
		}
		for (int l = 1; l < p.length() - 1; l++) {
			out.add(p.alongX() ? new int[] {p.x() + l, 1, p.z()} : new int[] {p.x(), 1, p.z() + l});
		}
		return out;
	}

	private static double unit(long h) {
		return (h >>> 11) * 0x1.0p-53;
	}

	/**
	 * The voxels of a young tree of a species with its base at y (the block above the ground): a tree of the plantation
	 * ({@link PlantationPlan#tree}), else a young tree of a thicket, a nest or a mantle ({@link
	 * pl.polishforests.worldgen.tree.YoungTreePlan#tree}) of the planting's height.
	 */
	public static pl.polishforests.worldgen.tree.TreeVoxels voxels(Planting p, pl.polishforests.worldgen.habitat.Species species,
			long worldSeed, int y) {
		if (p.kind() == Kind.PLANTATION) {
			return PlantationPlan.tree(worldSeed, p.x(), y, p.z(), (int) p.height());
		}
		return pl.polishforests.worldgen.tree.YoungTreePlan.tree(species, p.height(), worldSeed, p.x(), y, p.z());
	}

}
