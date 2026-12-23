package pl.polishforests.worldgen.tree;

import it.unimi.dsi.fastutil.longs.Long2ObjectOpenHashMap;
import java.util.ArrayList;
import java.util.List;
import org.jspecify.annotations.Nullable;
import pl.polishforests.worldgen.feature.plan.TreeStandPlan;
import pl.polishforests.worldgen.landscape.Noise;
import pl.polishforests.worldgen.memo.MemoTable;

/**
 * Crown territories (step V5 of docs/04-pionowy-wycinek.md, decision PW-9 variant a): every kept candidate of the M2
 * trunk pattern ({@link TreeStandPlan.Candidates}) that grows a tree owns the cell of a power diagram (a Voronoi diagram
 * weighted by the squared crown radius), clipped to a disc of its reach. The crowns of the procedural trees of the tree
 * planner (step V6) stay inside their territories, so two procedural crowns of one layer never claim the same column and
 * the result does not depend on the order in which the chunks are decorated.
 *
 * <p><b>Trees that ignore territories.</b> The guarantee holds between procedural trees only. A candidate with a vanilla
 * substitute tree ({@code tree_substitute/} rules, PW-3: biomes outside the slice, ecotone columns) is not vacant
 * ({@link Vacancies}), so it keeps its cell and its procedural neighbors get no edge reach toward it, but its own crown
 * does not follow the cell and may overlap the procedural crowns next to it; where it does, the leaves written last win
 * (risk R5). The determinism test of step V6 covers such an ecotone.
 *
 * <p><b>Inputs.</b> Only the candidate pattern, the stand map ({@link StandMap}: age class, natural flag, canopy gaps), a
 * hash of the candidate's column with the salt {@value #SALT} (rule ZW-2) and, optionally, the vacant candidates
 * ({@link Vacancies}: exact ones of the trunk's own chunk, sure ones of the chunks within radius 1); never the species:
 * at the FEATURES stage the habitats exist only for the chunks within radius 1, while a crown of up to
 * {@value #MAX_REACH} blocks has neighbors up to {@value #SEARCH} blocks away, in chunks at radius 2. The layer of a
 * candidate ({@link CrownLayer}) comes from the hash with the shares of its stand (managed or natural, age class), the
 * crown radius from the layer and the age class with a jitter of {@value #JITTER_MIN}–{@value #JITTER_MAX}. A candidate in a canopy gap of a natural stand belongs to the regeneration.
 *
 * <p><b>Layers.</b> Each layer has its own diagram: a canopy tree competes with canopy trees only, since the layers
 * occupy different heights (the tree planner keeps the lower layers below the crown base of the canopy).
 *
 * <p><b>Markers: vacancies and edges.</b> A vacant candidate (no tree: palette, open ground; {@link Vacancies}) and, in the
 * canopy and the subcanopy, a candidate in a canopy gap are markers: in a pair of a marker and a tree the marker weighs 0
 * and the tree weighs its crown radius times {@value #EDGE_REACH}, and a tree with such a partner within that distance
 * may reach that far. So the neighbors of a candidate the palette leaves out share its cell (a sparse stand still closes
 * its canopy) and the crowns of the forest edge lean out over the open ground or the gap (§1.1). A marker has no
 * territory, so only the trunk next to it uses the pair; the disjointness of two trees' territories needs only that no
 * candidate called vacant grows a tree ({@link Vacancies}: the exact vacancy depends on the ecotone tree code, known only
 * for the candidates of the chunk being decorated). So a pair takes the exact vacancy of a candidate in the trunk's own
 * chunk, the sure vacancy (no habitat code needed) of a candidate in the chunks within radius 1, and no vacancy farther
 * away; a candidate whose vacancy is not known counts as a tree, which at worst leaves a hole. A trunk's territory is
 * computed by the decoration of its own chunk. Without {@link Vacancies} every candidate counts as a tree and the
 * territories are a pure function of the seed and the stand map that can be computed from any chunk.
 *
 * <p><b>Exactness.</b> Positions are columns and weights are integers in sixteenths of a block squared, so the ownership
 * of a column is an exact comparison; equal powers go to the trunk with the smaller (x, z). Both trunks of a pair compute
 * the same weights, so their territories are disjoint. In a pair of two trees of a layer the weights are clamped so that
 * each trunk owns its own column (a small tree next to a large one still has a crown over its trunk) and, since the review
 * of V10 (round 1), the four columns next to it within its reach (the stem sleeve of {@link TreeShapePlan}); a marker's
 * column is not reserved, so a crown may spread over it.
 */
public final class CrownTerritories {
	/** Salt of the crown hash (rule ZW-2). */
	public static final String SALT = "feature.tree.crown";
	/** Largest distance of a territory column from its trunk (blocks); the write window of 3 × 3 chunks allows 16. */
	public static final int MAX_REACH = 16;
	/** Distance up to which two trunks can share a column: twice {@link #MAX_REACH}. */
	public static final int SEARCH = 2 * MAX_REACH;
	/** Reach of a tree next to a marker (a vacant candidate or a canopy gap), as a multiple of its crown radius. */
	public static final double EDGE_REACH = 1.5;
	/** Least and largest factor of the crown radius jitter. */
	public static final double JITTER_MIN = 0.85;
	public static final double JITTER_MAX = 1.2;

	/**
	 * Crown radius (blocks) by layer and age class [S]: upper bounds of the crown spread of the broad-leaved trees of the
	 * slice (oak, linden), since the species is unknown; narrower crowns (pine, birch) do not fill their territory. In a
	 * closed stand the density sets the crown size (step V9 kept these values: the cover N4 is within its norms).
	 */
	private static final double[][] RADIUS = {
			{3.5, 5.5, 7.0}, // canopy: pole stage, mature, old growth
			{2.5, 3.5, 4.5}, // subcanopy
			{1.0, 1.5, 2.0}, // regeneration
	};
	/**
	 * Shares of the canopy and the subcanopy among the candidates (the rest is regeneration) by stand and age class [S]:
	 * managed stands are single-storied, natural ones two-storied (N2: 3–5 canopy and 6–9 subcanopy trees per chunk in a
	 * natural oak-hornbeam forest of about 15). Calibrated in step V9 against N1, N2 and N6 (natural mature and old growth
	 * with more of the subcanopy than in V5).
	 */
	private static final double[][][] SHARES = {
			{{0.95, 0.05}, {0.85, 0.10}, {0.80, 0.10}}, // managed: pole stage, mature, old growth
			{{0.70, 0.25}, {0.35, 0.58}, {0.30, 0.64}}, // natural
	};
	private static final int R = MAX_REACH;
	private static final long LAYER_SALT = 1;
	private static final long RADIUS_SALT = 2;

	/**
	 * Size of the tile cache shared by the sessions (2^12 chunks). Step O1: with C2ME many threads decorate the chunks of
	 * one area, and each thread's session computed the tiles around its trunks again. A tile is a pure function of
	 * the seed and the stand map, and an entry is an immutable record (final fields) written whole, so a thread that reads
	 * an entry another thread has just written sees its sites; a lost entry is only computed again.
	 */
	private static final int TILE_CACHE_BITS = 12;
	// Step OP1: sets of four slots (MemoTable) instead of a direct-mapped array, so tiles sharing a slot do not push each
	// other out on every alternate access.

	/** A cached tile: the sites of the kept candidates of one chunk. */
	private record TileEntry(long key, Site[] sites) {
	}

	private final long worldSeed;
	private final Noise crown;
	private final StandMap stands;
	private final MemoTable<TileEntry> tileCache = new MemoTable<>(TILE_CACHE_BITS);

	public CrownTerritories(long worldSeed, StandMap stands) {
		this.worldSeed = worldSeed;
		this.crown = new Noise(worldSeed).derive(SALT);
		this.stands = stands;
	}

	/**
	 * A kept candidate as a site of the diagrams: its column, layer, age class, crown radius and whether it stands in a
	 * canopy gap. {@code weight} and {@code edgeWeight} are the squared radius and the squared edge reach in sixteenths.
	 */
	public record Site(int x, int z, CrownLayer layer, AgeClass age, boolean natural, float radius, boolean gap, int weight,
			int edgeWeight) {
		/** Whether this site precedes the other one when their powers are equal. */
		boolean before(Site o) {
			return x != o.x ? x < o.x : z < o.z;
		}
	}

	/** The stand map of the territories. */
	public StandMap stands() {
		return stands;
	}

	/** Site of the candidate at column (x, z) (whether or not a candidate stands there): a pure function. */
	public Site site(int x, int z) {
		AgeClass age = stands.ageClass(x, z);
		boolean natural = stands.natural(x, z);
		// A canopy gap of a natural stand or a regeneration nest of a managed one (step F1; a stand map without nests: only
		// the natural stands have gaps).
		boolean gap = stands.canopyGap(x, z);
		CrownLayer layer;
		if (gap) {
			layer = CrownLayer.REGENERATION;
		} else {
			double[] s = SHARES[natural ? 1 : 0][age.ordinal()];
			double u = crown.unit(x, z, LAYER_SALT);
			layer = u < s[0] ? CrownLayer.CANOPY : u < s[0] + s[1] ? CrownLayer.SUBCANOPY : CrownLayer.REGENERATION;
		}
		double jitter = JITTER_MIN + (JITTER_MAX - JITTER_MIN) * crown.unit(x, z, RADIUS_SALT);
		double radius = Math.min(MAX_REACH / EDGE_REACH, RADIUS[layer.ordinal()][age.ordinal()] * jitter);
		int weight = (int) Math.round(16 * radius * radius);
		int edgeWeight = (int) Math.round(16 * EDGE_REACH * EDGE_REACH * radius * radius);
		return new Site(x, z, layer, age, natural, (float) radius, gap, weight, edgeWeight);
	}

	/**
	 * A working state for one thread: the memo of the candidate pattern and the sites around the chunks asked about. The
	 * results never depend on what the session was asked before (everything cached is a pure function).
	 */
	public Session session() {
		return new Session(0, 1);
	}

	/**
	 * A session that takes the exact vacancies of the candidates within {@code exactChunks} of the trunk's chunk and the
	 * sure ones within {@code sureChunks} (0 and 1 in the game). Only for tests that compare the rule of the game with
	 * the exact vacancies of radius 1 (not available at the FEATURES stage) or with none outside the trunk's chunk.
	 */
	Session session(int exactChunks, int sureChunks) {
		return new Session(exactChunks, sureChunks);
	}

	/**
	 * The columns of row dz of a territory (bit dx + {@value #R}): the columns within the disc of {@code reach16}
	 * (16 · (dx² + dz²) ≤ reach16, |dx| ≤ span) that the trunk wins against every pair partner i &lt; m (at (px, pz)
	 * with the weights pa of the trunk and pb of the partner; equal powers go to the trunk where {@code pFirst}). Step
	 * OP2: the trunk wins the column against partner i when 16 · (dx² + dz²) − pa ≤ 16 · ((dx − px)² + (dz − pz)²) − pb,
	 * that is 32 · px · dx ≤ 16 · (px² + pz²) + pa − pb − 32 · pz · dz (strictly without {@code pFirst}), a bound on dx
	 * in exact integers, so a row is the intersection of an interval of the disc and one half-line per partner; before,
	 * every column of the row was tested against every partner. The territory is convex, so the columns of a row are
	 * contiguous (the scan of before took the first run of winning columns, the same interval).
	 */
	static long row(int dz, int span, long reach16, int[] px, int[] pz, int[] pa, int[] pb, boolean[] pFirst, int m) {
		long q = reach16 - 16L * dz * dz;
		if (q < 0) {
			return 0;
		}
		long most = q / 16;
		long r = (long) Math.sqrt((double) most);
		while (r * r > most) {
			r--;
		}
		while ((r + 1) * (r + 1) <= most) {
			r++;
		}
		long lo = Math.max(-span, -r);
		long hi = Math.min(span, r);
		for (int i = 0; i < m && lo <= hi; i++) {
			long a = 32L * px[i];
			long k = 16L * ((long) px[i] * px[i] + (long) pz[i] * pz[i]) + pa[i] - pb[i] - 32L * pz[i] * dz;
			if (!pFirst[i]) {
				k--;
			}
			if (a > 0) {
				hi = Math.min(hi, Math.floorDiv(k, a));
			} else if (a < 0) {
				lo = Math.max(lo, -Math.floorDiv(k, -a));
			} else if (k < 0) {
				return 0;
			}
		}
		if (lo > hi) {
			return 0;
		}
		long bits = hi - lo + 1 == 64 ? -1L : (1L << (hi - lo + 1)) - 1;
		return bits << (lo + R);
	}

	public final class Session {
		private static final int MAX_TILES = 256;
		/** Chunks around the trunk's chunk that hold its possible pair partners: {@value #SEARCH} blocks. */
		private static final int TILE_REACH = SEARCH / 16;

		private final TreeStandPlan.Candidates candidates = new TreeStandPlan.Candidates(worldSeed);
		private final Long2ObjectOpenHashMap<Site[]> tiles = new Long2ObjectOpenHashMap<>();
		/** Step OP2: the kept states of the candidate pattern by chunk tile ({@link TreeStandPlan.Candidates#keptMask}). */
		private final it.unimi.dsi.fastutil.longs.Long2LongOpenHashMap keptMasks = new it.unimi.dsi.fastutil.longs.Long2LongOpenHashMap();
		// Pairs of the territory being computed (reused arrays).
		private int[] px = new int[64];
		private int[] pz = new int[64];
		private int[] pa = new int[64];
		private int[] pb = new int[64];
		private boolean[] pFirst = new boolean[64];
		private final int exactChunks;
		private final int sureChunks;
		private int n;
		private boolean edge;

		private Session(int exactChunks, int sureChunks) {
			this.exactChunks = exactChunks;
			this.sureChunks = sureChunks;
		}

		/** Whether the column (x, z) holds a kept candidate of the M2 pattern. */
		public boolean candidate(int x, int z) {
			return candidates.kept(x, z);
		}

		/**
		 * The kept candidates as the trunks of the tree planner ({@link #candidate}); step O1: an area is visited by the
		 * cells of the pattern ({@link TreeStandPlan.Candidates#forEach}), not by asking each of its columns.
		 */
		public TreeShapePlan.Trunks trunks() {
			return trunks;
		}

		private final TreeShapePlan.Trunks trunks = new TreeShapePlan.Trunks() {
			@Override
			public boolean trunk(int x, int z) {
				return candidates.kept(x, z);
			}

			@Override
			public void forEach(int minX, int minZ, int maxX, int maxZ, TreeShapePlan.Trunks.Column visitor) {
				// Step OP2: the kept states from the session's masks of chunk tiles (the same candidates in the same order).
				candidates.forEach(minX, minZ, maxX, maxZ, visitor::accept, keptMasks);
			}
		};

		/**
		 * Sites of the kept candidates of the chunk (chunkX, chunkZ), memoized in the session and (step O1) in the cache
		 * shared by the sessions of all threads ({@link #TILE_CACHE_BITS}); the arrays are never changed after they are made.
		 */
		Site[] tile(int chunkX, int chunkZ) {
			long key = (long) chunkX << 32 | (chunkZ & 0xFFFF_FFFFL);
			Site[] known = tiles.get(key);
			if (known != null) {
				return known;
			}
			if (tiles.size() >= MAX_TILES) {
				tiles.clear();
			}
			long hash = Noise.mix(key);
			Site[] sites = null;
			for (int w = 0; w < MemoTable.WAYS; w++) {
				TileEntry shared = tileCache.slot(hash, w);
				if (shared != null && shared.key() == key) {
					sites = shared.sites();
					break;
				}
			}
			if (sites == null) {
				List<Site> out = new ArrayList<>();
				candidates.forEach(chunkX * 16, chunkZ * 16, chunkX * 16 + 15, chunkZ * 16 + 15, (x, z) -> out.add(site(x, z)), keptMasks);
				sites = out.toArray(new Site[0]);
				tileCache.put(hash, new TileEntry(key, sites));
			}
			tiles.put(key, sites);
			return sites;
		}

		/**
		 * The site of the kept candidate at column (x, z) from the memo of its chunk, or null where none stands (step I1:
		 * what may grow at the trunk candidates around a tree, {@link RootPlan.Kinds}).
		 */
		public @Nullable Site candidateSite(int x, int z) {
			// Step DR-R: the sites of a tile are in the order of the cells of the pattern, one a cell, so a cell is searched for by halves.
			Site[] sites = tile(x >> 4, z >> 4);
			int cell = cell(x, z);
			int lo = 0;
			int hi = sites.length - 1;
			while (lo <= hi) {
				int mid = lo + hi >>> 1;
				Site s = sites[mid];
				int c = cell(s.x(), s.z());
				if (c == cell) {
					return s.x() == x && s.z() == z ? s : null;
				}
				if (c < cell) {
					lo = mid + 1;
				} else {
					hi = mid - 1;
				}
			}
			return null;
		}

		/** The place of the cell of the candidate pattern that holds a column in the order of its chunk ({@link #tile}). */
		private static int cell(int x, int z) {
			return ((x & 15) / TreeStandPlan.CELL) * (16 / TreeStandPlan.CELL) + (z & 15) / TreeStandPlan.CELL;
		}

		/** The kinds of the trunk candidates for the root planner (step I1), from their sites. */
		public RootPlan.Kinds rootKinds() {
			return (x, z) -> {
				Site s = candidateSite(x, z);
				return s == null ? RootPlan.Kinds.FLARES : RootPlan.Kinds.of(s.layer(), s.age());
			};
		}

		/**
		 * Territories of the kept candidates of the chunk that grow a tree (all of them without {@code vacancies}), in the
		 * order of the candidate cells.
		 */
		public List<CrownTerritory> chunk(int chunkX, int chunkZ, @Nullable Vacancies vacancies) {
			List<CrownTerritory> out = new ArrayList<>();
			for (Site s : tile(chunkX, chunkZ)) {
				if (vacancies == null || !vacancies.vacant(s.x(), s.z())) {
					out.add(territory(s, vacancies));
				}
			}
			return out;
		}

		/**
		 * Territory of the trunk at column (x, z), which must be a kept candidate that is not vacant. With
		 * {@code vacancies} the territory asks for the exact vacancy of the candidates of the trunk's chunk and for the sure
		 * vacancy of the candidates of the chunks within radius 1 only, so the decoration of the trunk's chunk computes it.
		 */
		public CrownTerritory territory(int x, int z, @Nullable Vacancies vacancies) {
			Site site = candidateSite(x, z);
			if (site == null) {
				throw new IllegalArgumentException("no trunk candidate at " + x + ", " + z);
			}
			if (vacancies != null && vacancies.vacant(x, z)) {
				throw new IllegalArgumentException("vacant trunk candidate at " + x + ", " + z);
			}
			return territory(site, vacancies);
		}

		private CrownTerritory territory(Site t, @Nullable Vacancies vacancies) {
			int cx = t.x() >> 4;
			int cz = t.z() >> 4;
			n = 0;
			edge = false;
			double search = search(t);
			int search2 = (int) Math.min(SEARCH * SEARCH, Math.ceil(search * search));
			for (int ti = -TILE_REACH; ti <= TILE_REACH; ti++) {
				for (int tj = -TILE_REACH; tj <= TILE_REACH; tj++) {
					// Exact vacancies only in the trunk's chunk, sure ones within radius 1 (round 2 of the V5 review).
					int ring = Math.max(Math.abs(ti), Math.abs(tj));
					// Step DR-R: no site of a chunk farther away than the search of the tree matters.
					int gx = gap(t.x(), cx + ti);
					int gz = gap(t.z(), cz + tj);
					if (gx * gx + gz * gz <= search2) {
						pairs(t, tile(cx + ti, cz + tj), vacancies, ring <= exactChunks, ring <= sureChunks, search2);
					}
				}
			}
			double reach = Math.min(MAX_REACH, edge ? EDGE_REACH * t.radius() : t.radius());
			// Drop the pairs whose boundary lies beyond the reach: on the line to u the powers are equal at s from t.
			int m = 0;
			for (int i = 0; i < n; i++) {
				double d = Math.sqrt(px[i] * px[i] + pz[i] * pz[i]);
				double s = (16 * d * d + pa[i] - pb[i]) / (32 * d);
				if (s <= reach + 0.01) {
					px[m] = px[i];
					pz[m] = pz[i];
					pa[m] = pa[i];
					pb[m] = pb[i];
					pFirst[m] = pFirst[i];
					m++;
				}
			}
			long reach16 = (long) Math.floor(16 * reach * reach);
			long[] rows = new long[2 * R + 1];
			int span = (int) Math.floor(reach);
			for (int dz = -span; dz <= span; dz++) {
				rows[dz + R] = row(dz, span, reach16, px, pz, pa, pb, pFirst, m);
			}
			return new CrownTerritory(t.x(), t.z(), t.layer(), t.radius(), (float) reach, edge, rows);
		}

		/** The blocks between a column and the nearest one of a chunk along an axis (0 within it). */
		private static int gap(int x, int chunk) {
			return Math.max(0, Math.max(chunk * 16 - x, x - (chunk * 16 + 15)));
		}

		/**
		 * The distance beyond which no site matters to tree t (step DR-R): with the largest reach L the tree can have (its
		 * edge reach) and the largest crown radius r of its layer, the boundary with a tree of the layer at distance d lies at
		 * least (d² − r²) / 2d from t, beyond L for d &gt; L + √(L² + r²); the boundary with a marker lies at least d / 2 away,
		 * beyond L for d &gt; 2L, the smaller bound. Such a pair is dropped and cannot set the edge ({@link #pairs}). One
		 * block of margin for the rounded weights.
		 */
		private static double search(Site t) {
			double most = Math.min(MAX_REACH, EDGE_REACH * t.radius());
			double widest = 0;
			for (double r : RADIUS[t.layer().ordinal()]) {
				widest = Math.max(widest, Math.min(MAX_REACH / EDGE_REACH, r * JITTER_MAX));
			}
			return most + Math.sqrt(most * most + widest * widest) + 1;
		}

		/**
		 * Whether a pair of tree t with a partner at (dx, dz) of squared distance d2 and weights a (of t) and b (of the
		 * partner) is dropped by {@link #territory}: its boundary lies beyond {@code limit} (the largest reach t can have
		 * plus the margin of 0.01). The same arithmetic as the filter there.
		 */
		private static boolean beyond(int d2, int a, int b, double limit) {
			double d = Math.sqrt(d2);
			double s = (16 * d * d + a - b) / (32 * d);
			return s > limit;
		}

		/**
		 * Adds the pairs of tree t (not vacant) with the sites of one chunk, asking {@code vacancies} for the exact or the
		 * sure vacancy of the sites, or neither; the sites beyond √{@code search2} blocks are left out ({@link #search}).
		 */
		private void pairs(Site t, Site[] sites, @Nullable Vacancies vacancies, boolean exact, boolean sure, int search2) {
			CrownLayer layer = t.layer();
			double edgeLimit = EDGE_REACH * t.radius();
			// Step O1: a site of another layer can only be a marker, and a marker pair matters only within twice the largest
			// reach (its boundary lies at least half the distance away, and edgeLimit is the largest reach): beyond that the
			// pair would be dropped below without setting the edge, so its vacancy is not asked for. One block of margin.
			double markerLimit = 2 * Math.min(MAX_REACH, edgeLimit) + 1;
			int markerLimit2 = (int) Math.ceil(markerLimit * markerLimit);
			// Step OP2: a pair whose boundary lies beyond the largest reach the trunk can have (its edge reach) and which
			// cannot set the edge (farther than the edge limit) is dropped by territory() whatever the vacancy of its site,
			// so neither its vacancy is asked for (the sure vacancies of the neighbors were the largest part of the cost of
			// the territories) nor the pair is kept.
			double limit = Math.min(MAX_REACH, EDGE_REACH * t.radius()) + 0.01;
			boolean asks = vacancies != null && (exact || sure);
			for (Site u : sites) {
				int dx = u.x() - t.x();
				int dz = u.z() - t.z();
				int d2 = dx * dx + dz * dz;
				if (d2 == 0 || d2 > search2) {
					continue;
				}
				if (u.layer() != layer && d2 > markerLimit2) {
					continue;
				}
				if (d2 > edgeLimit * edgeLimit) {
					boolean gapMarker = u.gap() && layer != CrownLayer.REGENERATION;
					boolean markerKept = (gapMarker || asks) && !beyond(d2, t.edgeWeight(), 0, limit);
					boolean treeKept = false;
					if (!markerKept && !gapMarker && u.layer() == layer) {
						int m2 = Math.min(Math.min(sq(dx - 1, dz), sq(dx + 1, dz)), Math.min(sq(dx, dz - 1), sq(dx, dz + 1)));
						int cap = 16 * Math.max(2, m2) - 17;
						treeKept = !beyond(d2, Math.min(t.weight(), u.weight() + cap), Math.min(u.weight(), t.weight() + cap), limit);
					}
					if (!markerKept && !treeKept) {
						continue;
					}
				}
				boolean uMarker = (u.gap() && layer != CrownLayer.REGENERATION) || (vacancies != null
						&& (exact ? vacancies.vacant(u.x(), u.z()) : sure && vacancies.surelyVacant(u.x(), u.z())));
				// A site of another layer takes part only as a marker: it has no crown in this layer.
				boolean foreign = u.layer() != layer;
				if (foreign && !uMarker) {
					continue;
				}
				int a;
				int b;
				if (uMarker) {
					a = t.edgeWeight();
					b = 0;
					if (d2 <= edgeLimit * edgeLimit) {
						edge = true;
					}
				} else {
					// Two trees of the layer: each owns its own column, the power of the other trunk there is never lower.
					// A marker's column is not reserved, so the crown may spread over it. Review of V10, round 1: each also
					// owns the four columns next to its trunk (the nearest of them is m² away from the other trunk, at least
					// 4 at the spacing of the candidates), so its crown can sleeve the stem on every side; a heavy neighbor
					// took them and the stem stood bare on that side above lower crowns.
					int m2 = Math.min(Math.min(sq(dx - 1, dz), sq(dx + 1, dz)), Math.min(sq(dx, dz - 1), sq(dx, dz + 1)));
					int cap = 16 * Math.max(2, m2) - 17;
					a = Math.min(t.weight(), u.weight() + cap);
					b = Math.min(u.weight(), t.weight() + cap);
				}
				if (n == px.length) {
					grow();
				}
				px[n] = dx;
				pz[n] = dz;
				pa[n] = a;
				pb[n] = b;
				pFirst[n] = t.before(u);
				n++;
			}
		}

		private static int sq(int x, int z) {
			return x * x + z * z;
		}

		private void grow() {
			int size = px.length * 2;
			px = java.util.Arrays.copyOf(px, size);
			pz = java.util.Arrays.copyOf(pz, size);
			pa = java.util.Arrays.copyOf(pa, size);
			pb = java.util.Arrays.copyOf(pb, size);
			pFirst = java.util.Arrays.copyOf(pFirst, size);
		}
	}
}
