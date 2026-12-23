package pl.polishforests.worldgen.feature.plan;

import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.concurrent.atomic.LongAdder;
import pl.polishforests.worldgen.chunk.ChunkHabitats;
import pl.polishforests.worldgen.chunk.PolandDimension;
import pl.polishforests.worldgen.chunk.PolandScale;
import pl.polishforests.worldgen.habitat.Habitat;
import pl.polishforests.worldgen.habitat.HabitatClassifier;
import pl.polishforests.worldgen.habitat.Soil;
import pl.polishforests.worldgen.habitat.Species;
import pl.polishforests.worldgen.landscape.ColumnSample;
import pl.polishforests.worldgen.landscape.LandscapeModel;
import pl.polishforests.worldgen.landscape.Noise;
import pl.polishforests.worldgen.surface.ChunkSurface;
import pl.polishforests.worldgen.chunk.LooseCover;
import pl.polishforests.worldgen.surface.SurfaceBuilder;
import pl.polishforests.worldgen.tree.AgeClass;
import pl.polishforests.worldgen.tree.CrownLayer;
import pl.polishforests.worldgen.tree.CrownTerritories;
import pl.polishforests.worldgen.tree.CrownTerritory;
import pl.polishforests.worldgen.tree.ForestStandMap;
import pl.polishforests.worldgen.tree.RootPlan;
import pl.polishforests.worldgen.tree.RootVoxels;
import pl.polishforests.worldgen.tree.TreeForm;
import pl.polishforests.worldgen.tree.TreeRequest;
import pl.polishforests.worldgen.tree.TreeShapePlan;
import pl.polishforests.worldgen.tree.TreeSize;
import pl.polishforests.worldgen.tree.TreeVoxels;
import pl.polishforests.worldgen.tree.Vacancies;

/**
 * The tree stand of the game without the game (step OP2 of docs/04-pionowy-wycinek.md): the planning part of
 * {@code TreeStandFeature.plant} (ecotone codes of the region with the world's wide blend, the stand plan, the vacancies,
 * the crown territories, the tree planner with the open land of the forest edge, the root planner) on the habitats of
 * the landscape model (codes, top ground block and water of the surface plan, as {@code PolandChunkGenerator.fill}
 * attaches them; no structures, no caves), chunk after chunk in rings around a site (the order in which the game
 * generates the chunks around a player). Nothing is written: the trunk base is not checked against blocks written by
 * earlier trees, and the lee side of the coast (the banner crowns of the wind belt) is unknown (no coast at the sites).
 *
 * <p>Shared by the hash of the plans ({@link StandPlanHashTest}: every voxel of every tree, its roots and its crown
 * territory, equal before and after each change of step OP2) and the cost test ({@link StandCostTest}: the time of the
 * tree stand and of its parts on the same chunks, in one JVM).
 *
 * <p>Step DR0 of docs/05-m3-drzewa.md (the harness of the cost gate, §5.3): with {@link Timers#write} the planned trees are
 * also written, as {@code ProceduralTreeFeature.writeCounted} writes them, into a buffer of blocks in memory
 * ({@link BlockBuffer}: wood on air or leaves, leaves on air, the leaf distances of the written wood), so the gate times the
 * writing as well (in OP2 the test without it measured 13% where the game gained about 3% of FEATURES); the sites of all
 * forests ({@link #ALL_SITES}, from {@link ForestAnchors}) next to the eight sites of OP2 ({@link #SITES}); a palette of
 * choice and a listener of the trees ({@link TreeSink}) for the isolation test of the forests ({@code ForestIsolationTest}).
 * A new composition type, association or age class (steps DR1-DR8) gets its sites by appending to {@link #ALL_SITES} (a
 * site is a name, a scale and a column; the stands of a site come from the world, so a site of a new type is a column of
 * a stand of that type).
 */
final class StandCostHarness {
	static final long SEED = 20260927L;
	private static final GeneratedTreePalette GENERATED = GeneratedTreePalette.load();
	/** Salts of the noises of the tree stand ({@code TreeStandFeature}; read only, never changed). */
	private static final String RAMP_SALT = "feature.tree_stand.range_ramp";
	private static final String GAP_SALT = "feature.tree_stand.gaps";
	/** Salt of the stand map of the world type "Default + Polish Forests" ({@code VanillaForestWorld.STAND_SALT}). */
	private static final String VANILLA_STAND_SALT = "vanilla_forests.stands";

	/** A site of the performance game test (step F7, {@code ForestPerformance}, {@code slice_sites.txt}). */
	record Site(String name, PolandScale scale, int x, int z) {
		/** Whether the site is one of the eight sites of step OP2 ({@link #SITES}, the default set of the gate). */
		boolean gate() {
			return SITES.contains(this);
		}

		boolean failed() {
			return scale == PolandScale.REALISTIC ? name.equals("lowland_beech_1")
					: name.equals("oak_hornbeam_1") || name.equals("alder_carr_1");
		}
	}

	/**
	 * Four sites of each scale: the three below the norm in OP1 (realistic {@code lowland_beech_1}, gameplay
	 * {@code oak_hornbeam_1} and {@code alder_carr_1}), the same forests in the other scale, and the montane spruce forest.
	 */
	static final List<Site> SITES = List.of(
			new Site("lowland_beech_1", PolandScale.REALISTIC, -7793, -9133),
			new Site("oak_hornbeam_1", PolandScale.REALISTIC, 438, -730),
			new Site("alder_carr_1", PolandScale.REALISTIC, 2339, 29627),
			new Site("montane_spruce_1", PolandScale.REALISTIC, 75072, 73120),
			new Site("lowland_beech_1", PolandScale.GAMEPLAY, -2004, -3609),
			new Site("oak_hornbeam_1", PolandScale.GAMEPLAY, -1785, 886),
			new Site("alder_carr_1", PolandScale.GAMEPLAY, -5971, 1387),
			new Site("montane_spruce_1", PolandScale.GAMEPLAY, 3488, 22644));

	/**
	 * Step DR0: one site of every forest of {@link ForestBlend#FORESTS} in each scale ({@link ForestAnchors}, named by the
	 * forest), for {@code -PstandCostSet=all}; new composition types, associations and age classes append theirs.
	 */
	static final List<Site> ALL_SITES = ForestAnchors.ALL.stream().map(a -> new Site(a.name(), a.scale(), a.x(), a.z())).toList();

	/**
	 * The sites of a set: {@code gate} (default, the eight sites of OP2), {@code all} ({@link #ALL_SITES}) or (step DR3)
	 * {@code young} ({@link #YOUNG_SITES}) or (step DR-R) {@code norm} ({@link #NORM_SITES}); a set with the suffix {@value #NO_YOUNG} is the same set planned without the
	 * young stages ({@link #young}).
	 */
	static List<Site> sites(String set) {
		if (set.endsWith(NO_YOUNG)) {
			set = set.substring(0, set.length() - NO_YOUNG.length());
		}
		return switch (set) {
			case "", "gate" -> SITES;
			case "all" -> ALL_SITES;
			case "young" -> YOUNG_SITES;
			case "norm" -> NORM_SITES;
			default -> throw new IllegalArgumentException("unknown set of sites " + set + " (gate, all, young, norm)");
		};
	}

	/**
	 * Step DR-R: the sites of the first A/B of 1.1 whose chunks per second lie below 0.71 of M2 (docs/wycinek/v11/ab_v11.md),
	 * for the profile of the step ({@code -PstandCostSet=norm}).
	 */
	static final List<Site> NORM_SITES = List.of(
			new Site("lowland_beech_1", PolandScale.REALISTIC, -7793, -9133),
			new Site("oak_hornbeam_1", PolandScale.GAMEPLAY, -1785, 886),
			new Site("fresh_pine_1", PolandScale.GAMEPLAY, -1195, -583),
			new Site("alder_carr_1", PolandScale.GAMEPLAY, -5971, 1387));

	/** Step DR3: the suffix of a set of sites planned without the young stages (the build before DR3, a diagnosis). */
	static final String NO_YOUNG = "-noyoung";

	/**
	 * Step DR3: whether {@code StandCostTest} plans a set of sites with the young stages of the managed stands ({@link
	 * Fields#young}): yes, as the world "Poland" since DR3 (the bramka of docs/05 §5.3 measures the build as it plays, with
	 * the test of the young stage of every column and the young stages of the sites that lie in one), unless the set ends
	 * with {@value #NO_YOUNG}. The other tests of the harness (the plan hashes) plan without them.
	 */
	static boolean young(String set) {
		return !set.endsWith(NO_YOUNG);
	}

	/**
	 * Step DR3 of docs/05-m3-drzewa.md: a site in a stand of each young stage in each scale (a forest column of the stand
	 * of that stage nearest to (0, 0) with the columns ±64 blocks around it in the stand, found by a search of the lane), planned
	 * with the young stages ({@code -PstandCostSet=young}).
	 */
	static final List<Site> YOUNG_SITES = List.of(
			new Site("clearcut_1", PolandScale.REALISTIC, 1472, -800), // mixed forest
			new Site("plantation_1", PolandScale.REALISTIC, 160, -480), // oak-hornbeam forest
			new Site("thicket_1", PolandScale.REALISTIC, -352, -640), // oak-hornbeam forest
			new Site("clearcut_1", PolandScale.GAMEPLAY, 2016, -1312), // oak-hornbeam forest
			new Site("plantation_1", PolandScale.GAMEPLAY, -2336, -288), // mixed pine forest
			new Site("thicket_1", PolandScale.GAMEPLAY, -1248, 1088)); // oak-hornbeam forest

	/** The world type of the stand map: "Poland" (the world seed) or "Default + Polish Forests" (a seed of its own). */
	enum StandSeed {
		POLAND, VANILLA_FORESTS
	}

	/** The landscape of a scale: model, classifier, surface builder and the world's wide blend (shared, warm). */
	static final class World {
		final PolandScale scale;
		final double k;
		final LandscapeModel model;
		final HabitatClassifier classifier;
		final SurfaceBuilder surface;
		final ForestBlend blend;
		private final ConcurrentHashMap<Long, ChunkHabitats> habitats = new ConcurrentHashMap<>();

		World(PolandScale scale) {
			this(scale, HabitatClassifier.Mode.NATURAL);
		}

		/** Step DR1: the landscape of a scale in a vegetation mode (the present-day composition types of the stands). */
		World(PolandScale scale, HabitatClassifier.Mode mode) {
			this.scale = scale;
			this.k = scale.landscape().local();
			this.model = new LandscapeModel(SEED, scale.landscape(), 1.0, true);
			this.classifier = new HabitatClassifier(SEED, model, mode);
			this.surface = new SurfaceBuilder(SEED, scale.vertical(), true, LooseCover.THIN, false);
			this.blend = new ForestBlend(SEED, k, (x, z) -> classifier.classify(model.sample(x, z), x, z));
		}

		/** The habitats of chunk (cx, cz) as the generator attaches them (without structures and caves). */
		ChunkHabitats habitats(int cx, int cz) {
			return habitats.computeIfAbsent((long) cx << 32 | cz & 0xFFFF_FFFFL, key -> {
				int minX = cx << 4;
				int minZ = cz << 4;
				ColumnSample[] columns = new ColumnSample[256];
				int[] codes = new int[256];
				for (int i = 0; i < 256; i++) {
					columns[i] = model.sample(minX + (i >> 4), minZ + (i & 15));
					codes[i] = classifier.classify(columns[i], minX + (i >> 4), minZ + (i & 15));
				}
				ChunkSurface s = surface.build(columns, codes, minX, minZ, PolandDimension.MIN_Y,
						PolandDimension.maxY(), PolandDimension.DEEP_ROCK_Y, model::sample);
				short[] tops = new short[256];
				short[] water = new short[256];
				for (int i = 0; i < 256; i++) {
					tops[i] = (short) s.top(i);
					water[i] = s.wet(i) ? (short) s.waterTop(i) : ChunkHabitats.NO_WATER;
				}
				ColumnSample center = columns[8 * 16 + 8];
				return new ChunkHabitats(codes, tops, water, (float) center.region().oceanicity(),
						(float) center.region().mountainInfluence(), ChunkHabitats.NO_STRUCTURES, ChunkHabitats.NO_CAVES);
			});
		}

		/** The habitats of the chunks of {@link #chunks} around a site and of the ring around them. */
		void prepare(Site site, int side) {
			int cx0 = site.x() >> 4;
			int cz0 = site.z() >> 4;
			int r = side / 2 + 1;
			List<long[]> all = new ArrayList<>();
			for (int a = -r; a <= r; a++) {
				for (int b = -r; b <= r; b++) {
					all.add(new long[] {cx0 + a, cz0 + b});
				}
			}
			all.parallelStream().forEach(c -> habitats((int) c[0], (int) c[1]));
		}
	}

	/**
	 * The chunks of a square of {@code side} chunks around a site, ring after ring from the center (the order in which
	 * the game generates the chunks around a player; within a ring along its sides).
	 */
	static List<int[]> chunks(Site site, int side) {
		int cx0 = site.x() >> 4;
		int cz0 = site.z() >> 4;
		int r = side / 2;
		List<int[]> out = new ArrayList<>();
		out.add(new int[] {cx0, cz0});
		for (int ring = 1; ring <= r; ring++) {
			for (int a = -ring; a < ring; a++) {
				out.add(new int[] {cx0 + a, cz0 - ring});
			}
			for (int b = -ring; b < ring; b++) {
				out.add(new int[] {cx0 + ring, cz0 + b});
			}
			for (int a = ring; a > -ring; a--) {
				out.add(new int[] {cx0 + a, cz0 + ring});
			}
			for (int b = ring; b > -ring; b--) {
				out.add(new int[] {cx0 - ring, cz0 + b});
			}
		}
		return out;
	}

	/** Time (ns) of the tree stand and of its parts, summed over the chunks; counts of trees. */
	static final class Timers {
		/** Whether the parts inside the territories and the planner are timed (vacancies, open land). */
		final boolean fine;
		final LongAdder total = new LongAdder();
		/** The ecotone codes of the trees and the stand plan ({@code TreeStandPlan.of}). */
		final LongAdder standPlan = new LongAdder();
		final LongAdder territory = new LongAdder();
		/** {@link Vacancies#surelyVacant} asked by the territories (inside {@link #territory}; {@code StandVacancies.compute}). */
		final LongAdder vacancies = new LongAdder();
		final LongAdder shape = new LongAdder();
		/** The open land of the planner ({@code Ecotone.provableTrees}, inside {@link #shape}). */
		final LongAdder open = new LongAdder();
		final LongAdder roots = new LongAdder();
		final LongAdder chunks = new LongAdder();
		final LongAdder trees = new LongAdder();
		/** Step DR0: whether the trees are written into a {@link BlockBuffer} (timed in {@link #write}, inside the total). */
		final boolean writes;
		final LongAdder write = new LongAdder();
		final LongAdder wood = new LongAdder();
		final LongAdder leaves = new LongAdder();
		/** Step DR3: the young stages ({@code YoungStandPlan}: the plan, the stumps, the young trees and their writing). */
		final LongAdder young = new LongAdder();
		final LongAdder youngTrees = new LongAdder();

		Timers(boolean fine) {
			this(fine, false);
		}

		Timers(boolean fine, boolean writes) {
			this.fine = fine;
			this.writes = writes;
		}
	}

	/** Step DR0: a listener of the planned procedural trees of a chunk (column and the hash of the tree's plan). */
	interface TreeSink {
		void tree(int x, int z, long hash);
	}

	/**
	 * Step DR0: the blocks the tree stand writes, in memory: per chunk a window of {@value #WINDOW_HEIGHT} blocks from
	 * {@value #WINDOW_BELOW} below the lowest top of the chunk (air, wood or leaves above the ground; the ground at and below
	 * the top of a column). A block outside the window is not written (counted in {@link #outside}). Written as
	 * {@code ProceduralTreeFeature.writeCounted} writes: wood where air or leaves are, leaves where air is, the leaf
	 * distances from the wood written ({@code TreeVoxels.leafDistances}); a fresh buffer per run (cold, as new terrain).
	 */
	static final class BlockBuffer {
		static final int WINDOW_HEIGHT = 112;
		static final int WINDOW_BELOW = 16;
		static final byte AIR = 0;
		static final byte WOOD = 1;
		static final byte LEAVES = 2;
		static final byte GROUND = 3;
		private final World world;
		private final it.unimi.dsi.fastutil.longs.Long2ObjectOpenHashMap<byte[]> chunks = new it.unimi.dsi.fastutil.longs.Long2ObjectOpenHashMap<>();
		private final it.unimi.dsi.fastutil.longs.Long2IntOpenHashMap bottoms = new it.unimi.dsi.fastutil.longs.Long2IntOpenHashMap();
		long outside;

		BlockBuffer(World world) {
			this.world = world;
		}

		private byte[] chunk(int cx, int cz) {
			long key = (long) cx << 32 | cz & 0xFFFF_FFFFL;
			byte[] c = chunks.get(key);
			if (c == null) {
				ChunkHabitats h = world.habitats(cx, cz);
				int low = Integer.MAX_VALUE;
				for (short t : h.top()) {
					low = Math.min(low, t);
				}
				int bottom = low - WINDOW_BELOW;
				c = new byte[256 * WINDOW_HEIGHT];
				for (int i = 0; i < 256; i++) {
					int top = h.top()[i];
					for (int y = bottom; y <= top && y < bottom + WINDOW_HEIGHT; y++) {
						c[i * WINDOW_HEIGHT + y - bottom] = GROUND;
					}
				}
				chunks.put(key, c);
				bottoms.put(key, bottom);
			}
			return c;
		}

		/** The index of a block in its chunk's array, or -1 outside the window. */
		private int index(byte[] c, int x, int y, int z) {
			int bottom = bottoms.get((long) (x >> 4) << 32 | (z >> 4) & 0xFFFF_FFFFL);
			int dy = y - bottom;
			return dy < 0 || dy >= WINDOW_HEIGHT ? -1 : ChunkHabitats.index(x & 15, z & 15) * WINDOW_HEIGHT + dy;
		}

		byte get(int x, int y, int z) {
			byte[] c = chunk(x >> 4, z >> 4);
			int i = index(c, x, y, z);
			return i < 0 ? GROUND : c[i];
		}

		void set(int x, int y, int z, byte b) {
			byte[] c = chunk(x >> 4, z >> 4);
			int i = index(c, x, y, z);
			if (i < 0) {
				outside++;
				return;
			}
			c[i] = b;
		}

		/** Writes a tree; returns the wood blocks written in the high and the leaves in the low 32 bits. */
		long write(TreeVoxels v) {
			int n = v.woodCount();
			boolean[] written = new boolean[n];
			int count = 0;
			for (int i = 0; i < n; i++) {
				int p = v.parentIndex(i);
				if (p >= 0 && !written[p]) {
					continue;
				}
				int x = v.x() + v.woodX(i);
				int y = v.y() + v.woodY(i);
				int z = v.z() + v.woodZ(i);
				byte b = get(x, y, z);
				if (b != AIR && b != LEAVES) {
					continue;
				}
				set(x, y, z, WOOD);
				written[i] = true;
				count++;
			}
			if (count == 0) {
				return 0;
			}
			int leaves = v.leafCount();
			boolean[] placeable = new boolean[leaves];
			boolean all = count == n;
			for (int i = 0; i < leaves; i++) {
				placeable[i] = get(v.x() + v.leafX(i), v.y() + v.leafY(i), v.z() + v.leafZ(i)) == AIR;
				all &= placeable[i];
			}
			byte[] distances = all ? null : v.leafDistances(written, placeable);
			int placed = 0;
			for (int i = 0; i < leaves; i++) {
				int d = distances == null ? v.leafDistance(i) : distances[i];
				if (d < 1 || !placeable[i]) {
					continue;
				}
				set(v.x() + v.leafX(i), v.y() + v.leafY(i), v.z() + v.leafZ(i), LEAVES);
				placed++;
			}
			return (long) count << 32 | placed;
		}
	}

	/** The fields of a world for one run: a fresh stand map and fresh crown territories (cold memos, as in a new area). */
	static final class Fields {
		final World world;
		final Noise ramp;
		final Noise gaps;
		final ForestStandMap stands;
		final CrownTerritories crowns;
		/** Step DR1: the world type of the stand map (the range of the larch only in a "Poland" world). */
		final StandSeed standSeed;
		/**
		 * Step DR3: whether the stand map has the young stages of the managed stands (as {@code PolandChunkGenerator.standMap};
		 * only in a "Poland" world). Off by default, so the hashes of the plans and the A/B of the sets {@code gate} and
		 * {@code all} stay those of the build before DR3; on for the set {@code young} ({@link #YOUNG_SITES}).
		 */
		final boolean young;

		Fields(World world, StandSeed seed) {
			this(world, seed, false);
		}

		Fields(World world, StandSeed seed, boolean young) {
			this.world = world;
			this.young = young && seed == StandSeed.POLAND;
			this.standSeed = seed;
			Noise root = new Noise(SEED);
			this.ramp = root.derive(RAMP_SALT);
			this.gaps = root.derive(GAP_SALT);
			long standSeed = seed == StandSeed.POLAND ? SEED : root.derive(VANILLA_STAND_SALT).seed();
			ForestStandMap m = new ForestStandMap(standSeed, world.k, 0.85, world.blend.standProfiles());
			// Step DR1: the composition types of the present-day mode (as PolandChunkGenerator.standMap).
			m.withPresentDay(world.classifier.mode() == HabitatClassifier.Mode.PRESENT_DAY);
			if (seed == StandSeed.POLAND && world.model.hasTatra()) {
				m.withPark(world.model::tatraPark);
			}
			m.withYoungStands(this.young);
			this.stands = m;
			this.crowns = new CrownTerritories(SEED, m);
		}
	}

	/** Per thread and run: the crown territories session and the candidate pattern (as {@code TreeStandFeature.SESSIONS}). */
	static final class Session {
		final CrownTerritories.Session session;
		final TreeStandPlan.Candidates candidates;
		/** Step DR0: the blocks written in this run (with {@link Timers#writes}; one buffer per session). */
		final BlockBuffer blocks;

		Session(Fields f) {
			this.session = f.crowns.session();
			this.candidates = new TreeStandPlan.Candidates(SEED);
			this.blocks = new BlockBuffer(f.world);
		}
	}

	private static final int OPEN_WINDOW = 48;

	/**
	 * Plans the tree stand of chunk (cx, cz) as {@code TreeStandFeature.plant} does; returns the hash of the plans of the
	 * chunk (every procedural tree: its territory, voxels and roots, in the order of the plan).
	 */
	static long plant(Fields f, Session s, int cx, int cz, Timers t) {
		return plant(f, s, cx, cz, t, GENERATED.palette, null);
	}

	/**
	 * {@link #plant(Fields, Session, int, int, Timers)} with a palette of choice (step DR0: the isolation test plans with a
	 * forest switched off) and a listener of the procedural trees (null: none).
	 */
	static long plant(Fields f, Session s, int cx, int cz, Timers t, TreeStandPlan.Palette palette, TreeSink sink) {
		long start = System.nanoTime();
		long hashNanos = 0;
		World w = f.world;
		double k = w.k;
		ChunkHabitats habitats = w.habitats(cx, cz);
		float[] ramp = pl.polishforests.worldgen.feature.plan.SpeciesRamp.factors(habitats.oceanicity(), habitats.mountainInfluence(),
				f.ramp, (cx << 4) + 8, (cz << 4) + 8, k);
		int[][] around = new int[9][];
		ChunkHabitats[] near = new ChunkHabitats[9];
		for (int dx = -1; dx <= 1; dx++) {
			for (int dz = -1; dz <= 1; dz++) {
				near[(dx + 1) * 3 + dz + 1] = w.habitats(cx + dx, cz + dz);
				around[(dx + 1) * 3 + dz + 1] = near[(dx + 1) * 3 + dz + 1].codes();
			}
		}
		Ecotone.Region region = Ecotone.Region.of(cx, cz, around, k).withBlend(w.blend);
		int[] codes = Ecotone.effective(region, Ecotone.Layer.TREES, SEED, Ecotone.TREES_SALT, 1);
		TreeStandPlan.Stand stand = new TreeStandPlan.Stand(ramp, f.gaps, k, f.stands, f.crowns);
		if (f.standSeed == StandSeed.POLAND) {
			// Step DR1: the range of the larch in the natural stands, as TreeStandFeature.plant (none in W1).
			double part = pl.polishforests.worldgen.feature.plan.SpeciesRamp.larch(habitats.mountainInfluence(),
					f.ramp.at((cx << 4) + 8, (cz << 4) + 8, pl.polishforests.worldgen.feature.plan.SpeciesRamp.WAVELENGTH * k));
			stand = stand.withLarchRange(pl.polishforests.worldgen.feature.plan.SpeciesRamp.larchField(part, habitats.top(),
					w.scale.vertical()::metersAboveSea, cx << 4, cz << 4));
		}
		// Step DR2: the range of the sessile oak, as TreeStandFeature.plant (in W1 the O and P part alone).
		double sessile = SpeciesRamp.sessileOak(habitats.oceanicity(), habitats.mountainInfluence(),
				f.ramp.at((cx << 4) + 8, (cz << 4) + 8, SpeciesRamp.WAVELENGTH * k));
		stand = stand.withSessileOakRange(SpeciesRamp.sessileOakField(sessile, habitats.top(),
				f.standSeed == StandSeed.POLAND ? w.scale.vertical()::metersAboveSea : null, cx << 4, cz << 4));
		int[] depth = new int[256];
		for (int i = 0; i < 256; i++) {
			depth[i] = habitats.hasWater(i) ? habitats.water()[i] - habitats.top()[i] : 0;
		}
		int[] planned = TreeStandPlan.of(codes, depth, palette, SEED, cx, cz, stand);
		long afterPlan = System.nanoTime();
		t.standPlan.add(afterPlan - start);
		long hash = 17;
		int minX = cx << 4;
		int minZ = cz << 4;
		TreeShapePlan.Ground ground = new TreeShapePlan.Ground() {
			@Override
			public int top(int x, int z) {
				ChunkHabitats h = at(near, cx, cz, x, z);
				return h == null ? TreeShapePlan.Ground.UNKNOWN : h.top()[ChunkHabitats.index(x & 15, z & 15)];
			}

			@Override
			public boolean water(int x, int z) {
				ChunkHabitats h = at(near, cx, cz, x, z);
				return h != null && h.hasWater(ChunkHabitats.index(x & 15, z & 15));
			}
		};
		pl.polishforests.worldgen.tree.TreeShapePlan.Ground rootGround = (x, z) -> {
			ChunkHabitats h = at(near, cx, cz, x, z);
			if (h == null) {
				return TreeShapePlan.Ground.UNKNOWN;
			}
			int i = ChunkHabitats.index(x & 15, z & 15);
			return h.hasWater(i) || h.pieceDistance(i) <= 2 || h.caveOpened(i) || h.blocked(i) ? TreeShapePlan.Ground.UNKNOWN : h.top()[i];
		};
		byte[] openWindow = new byte[OPEN_WINDOW * OPEN_WINDOW];
		Arrays.fill(openWindow, (byte) -1);
		it.unimi.dsi.fastutil.longs.Long2ByteOpenHashMap openMemo = new it.unimi.dsi.fastutil.longs.Long2ByteOpenHashMap();
		boolean fine = t.fine;
		TreeShapePlan.Open open = (wx, wz) -> {
			int ox = wx - minX + 16;
			int oz = wz - minZ + 16;
			boolean inWindow = ox >= 0 && ox < OPEN_WINDOW && oz >= 0 && oz < OPEN_WINDOW;
			long key = (long) wx << 32 | wz & 0xFFFF_FFFFL;
			byte known = inWindow ? openWindow[ox * OPEN_WINDOW + oz] : openMemo.getOrDefault(key, (byte) -1);
			if (known < 0) {
				long t0 = fine ? System.nanoTime() : 0;
				known = (byte) (Ecotone.openLand(Ecotone.provableTrees(region, SEED, Ecotone.TREES_SALT, wx - minX, wz - minZ)) ? 1 : 0);
				if (fine) {
					t.open.add(System.nanoTime() - t0);
				}
				if (inWindow) {
					openWindow[ox * OPEN_WINDOW + oz] = known;
				} else {
					openMemo.put(key, known);
				}
			}
			return known == 1;
		};
		Vacancies vacancies = null;
		for (int p : planned) {
			int column = TreeStandPlan.column(p);
			int tree = TreeStandPlan.tree(p);
			int x = minX + (column >> 4);
			int z = minZ + (column & 15);
			// Step DR2 (M3-26): no placeholder trees and no planner twins any more (as TreeStandFeature).
			boolean procedural = GENERATED.procedural(tree);
			if (!procedural || habitats.pieceDistance(column) <= 2 || habitats.hasWater(column)) {
				continue;
			}
			if (f.young && f.stands.youngStage(x, z) != null) {
				// Step DR3: a column a young stage clears (as TreeStandFeature.plant; the stump is planned, not written).
				long y0 = System.nanoTime();
				YoungStandPlan.Use use = YoungStandPlan.use(f.stands, SEED, codes[column], x, z);
				boolean cleared = use != YoungStandPlan.Use.OLD;
				if (cleared && YoungStandPlan.stump(use, TreeStandPlan.layer(p), f.stands.ageClass(x, z), SEED, x, z)) {
					pl.polishforests.worldgen.tree.DeadwoodVoxels stump = pl.polishforests.worldgen.tree.DeadwoodPlan.plan(
							new pl.polishforests.worldgen.tree.DeadwoodPlan.Request(GENERATED.species.get(tree),
									pl.polishforests.worldgen.tree.DeadwoodPlan.Kind.STUMP, CrownLayer.CANOPY,
									pl.polishforests.worldgen.tree.DeadwoodPlan.deadAge(f.stands.ageClass(x, z), false), false, SEED, x,
									habitats.top()[column] + 1, z, ground));
					hash = 31 * hash + hash(stump.wood()) + Arrays.hashCode(stump.soil());
				}
				t.young.add(System.nanoTime() - y0);
				if (cleared) {
					continue;
				}
			}
			if (vacancies == null) {
				StandVacancies v = new StandVacancies(cx, cz, planned, region, palette, stand, new StandVacancies.Neighbors() {
					@Override
					public int waterDepth(int x, int z) {
						ChunkHabitats h = at(near, cx, cz, x, z);
						if (h == null) {
							return -1;
						}
						int i = ChunkHabitats.index(x & 15, z & 15);
						return h.hasWater(i) ? h.water()[i] - h.top()[i] : 0;
					}

					@Override
					public float[] ramp(int chunkX, int chunkZ) {
						ChunkHabitats h = at(near, cx, cz, chunkX << 4, chunkZ << 4);
						return h == null ? null : pl.polishforests.worldgen.feature.plan.SpeciesRamp.factors(h.oceanicity(), h.mountainInfluence(),
								f.ramp, (chunkX << 4) + 8, (chunkZ << 4) + 8, k);
					}
				}, s.candidates, SEED);
				vacancies = !fine ? v : new Vacancies() {
					@Override
					public boolean vacant(int x, int z) {
						return v.vacant(x, z);
					}

					@Override
					public boolean surelyVacant(int x, int z) {
						long t0 = System.nanoTime();
						boolean out = v.surelyVacant(x, z);
						t.vacancies.add(System.nanoTime() - t0);
						return out;
					}
				};
			}
			long t0 = System.nanoTime();
			CrownTerritory territory = s.session.territory(x, z, vacancies);
			long t1 = System.nanoTime();
			t.territory.add(t1 - t0);
			territory = territory.without((wx, wz) -> false);
			Species species = GENERATED.species.get(tree);
			TreeForm.Kind kind = GENERATED.forms.get(tree);
			CrownLayer layer = TreeStandPlan.layer(p);
			AgeClass standAge = f.stands.ageClass(x, z);
			AgeClass age = layer == CrownLayer.REGENERATION && f.stands.canopyGap(x, z) ? AgeClass.POLE_STAGE : standAge;
			if (kind == TreeForm.Kind.SOLITARY && age == AgeClass.POLE_STAGE) {
				age = AgeClass.MATURE;
			}
			int y = habitats.top()[column] + 1;
			TreeRequest request = new TreeRequest(species, layer, age, SEED, x, y, z, territory, s.session.trunks(), f.stands, ground, open,
					TreeSize.ONE, TreeForm.of(kind));
			long t2 = System.nanoTime();
			TreeVoxels voxels = TreeShapePlan.plan(request);
			long t3 = System.nanoTime();
			t.shape.add(t3 - t2);
			t.trees.increment();
			RootVoxels roots = null;
			if (voxels.woodCount() > 0 && layer != CrownLayer.REGENERATION) {
				roots = RootPlan.plan(new RootPlan.Request(species, layer, age, SEED, x, y, z, voxels.radius(0), rootGround,
						s.session.trunks(), s.session.rootKinds(), Habitat.soil(codes[column]) == Soil.BOG_PEAT));
				t.roots.add(System.nanoTime() - t3);
			}
			if (t.writes) {
				long w0 = System.nanoTime();
				long written = s.blocks.write(voxels);
				t.write.add(System.nanoTime() - w0);
				t.wood.add(written >>> 32);
				t.leaves.add(written & 0xFFFF_FFFFL);
			}
			long h0 = System.nanoTime();
			long treeHash = 31 * (31 * hash(territory) + hash(voxels)) + (roots == null ? 0 : roots.hashCode());
			hash = 31 * hash + hash(territory);
			hash = 31 * hash + hash(voxels);
			hash = 31 * hash + (roots == null ? 0 : roots.hashCode());
			if (sink != null) {
				sink.tree(x, z, treeHash);
			}
			hashNanos += System.nanoTime() - h0;
		}
		if (f.young) {
			// Step DR3: the young trees of the chunk (as TreeStandFeature.plantYoung; leaves on air, after the other trees).
			long y0 = System.nanoTime();
			YoungStandPlan.Chunk young = YoungStandPlan.plan(codes, depth, palette, SEED, cx, cz, stand);
			for (YoungStandPlan.Planting p : young.trees()) {
				int column = (p.x() - minX) << 4 | (p.z() - minZ);
				if (!GENERATED.procedural(p.tree()) || habitats.hasWater(column) || habitats.pieceDistance(column) <= 2) {
					continue;
				}
				TreeVoxels voxels = pl.polishforests.worldgen.tree.YoungTreePlan.clip(YoungStandPlan.voxels(p, GENERATED.species.get(p.tree()),
						SEED, habitats.top()[column] + 1), minX, minZ);
				t.youngTrees.increment();
				if (t.writes) {
					long written = s.blocks.write(voxels);
					t.wood.add(written >>> 32);
					t.leaves.add(written & 0xFFFF_FFFFL);
				}
				hash = 31 * hash + hash(voxels);
			}
			hash = 31 * hash + young.piles().hashCode() + Arrays.hashCode(young.furrows());
			t.young.add(System.nanoTime() - y0);
		}
		t.total.add(System.nanoTime() - start - hashNanos);
		t.chunks.increment();
		return hash;
	}

	private static ChunkHabitats at(ChunkHabitats[] near, int cx, int cz, int x, int z) {
		int dx = (x >> 4) - cx;
		int dz = (z >> 4) - cz;
		if (dx < -1 || dx > 1 || dz < -1 || dz > 1) {
			return null;
		}
		return near[(dx + 1) * 3 + dz + 1];
	}

	static long hash(TreeVoxels v) {
		long h = 1125899906842597L;
		h = 31 * h + v.x();
		h = 31 * h + v.y();
		h = 31 * h + v.z();
		h = 31 * h + Float.floatToIntBits(v.height());
		for (int i = 0; i < v.woodCount(); i++) {
			h = 31 * h + v.woodX(i);
			h = 31 * h + v.woodY(i);
			h = 31 * h + v.woodZ(i);
			h = 31 * h + v.radius(i);
			h = 31 * h + v.parent(i);
			h = 31 * h + v.bark(i);
		}
		for (int i = 0; i < v.leafCount(); i++) {
			h = 31 * h + v.leafX(i);
			h = 31 * h + v.leafY(i);
			h = 31 * h + v.leafZ(i);
			h = 31 * h + v.leafDistance(i);
		}
		return h;
	}

	static long hash(CrownTerritory t) {
		long h = 31L * t.x() + t.z();
		h = 31 * h + t.layer().ordinal();
		h = 31 * h + Float.floatToIntBits(t.radius());
		h = 31 * h + Float.floatToIntBits(t.reach());
		h = 31 * h + (t.edge() ? 1 : 0);
		int r = CrownTerritories.MAX_REACH;
		for (int dz = -r; dz <= r; dz++) {
			long row = 0;
			for (int dx = -r; dx <= r; dx++) {
				if (t.contains(t.x() + dx, t.z() + dz)) {
					row |= 1L << (dx + r);
				}
			}
			h = 31 * h + row;
		}
		return h;
	}

	/**
	 * Plans the chunks of every site of the scale in the order of the game, in {@code threads} threads (each with its
	 * own session; the chunks taken from one queue in that order); returns the hash of the plans of all chunks, combined
	 * in the order of the chunks (independent of the threads).
	 */
	static long run(World w, List<Site> sites, int side, StandSeed seed, int threads, Timers t) {
		return run(w, sites, side, seed, threads, t, GENERATED.palette);
	}

	/** Step DR1: {@link #run(World, List, int, StandSeed, int, Timers)} with a palette of choice. */
	static long run(World w, List<Site> sites, int side, StandSeed seed, int threads, Timers t, TreeStandPlan.Palette palette) {
		return run(w, sites, side, seed, threads, t, palette, false);
	}

	/** Step DR3: {@link #run(World, List, int, StandSeed, int, Timers, TreeStandPlan.Palette)} with the young stages or not. */
	static long run(World w, List<Site> sites, int side, StandSeed seed, int threads, Timers t, TreeStandPlan.Palette palette,
			boolean young) {
		Fields f = new Fields(w, seed, young);
		List<int[]> order = new ArrayList<>();
		for (Site site : sites) {
			if (site.scale() == w.scale) {
				order.addAll(chunks(site, side));
			}
		}
		long[] hashes = new long[order.size()];
		if (threads <= 1) {
			Session s = new Session(f);
			for (int i = 0; i < order.size(); i++) {
				hashes[i] = plant(f, s, order.get(i)[0], order.get(i)[1], t, palette, null);
			}
		} else {
			AtomicInteger next = new AtomicInteger();
			List<Thread> pool = new ArrayList<>();
			for (int n = 0; n < threads; n++) {
				Thread th = new Thread(() -> {
					Session s = new Session(f);
					for (int i = next.getAndIncrement(); i < order.size(); i = next.getAndIncrement()) {
						hashes[i] = plant(f, s, order.get(i)[0], order.get(i)[1], t, palette, null);
					}
				});
				pool.add(th);
				th.start();
			}
			for (Thread th : pool) {
				try {
					th.join();
				} catch (InterruptedException e) {
					Thread.currentThread().interrupt();
					throw new IllegalStateException(e);
				}
			}
		}
		long h = 17;
		for (long x : hashes) {
			h = 31 * h + x;
		}
		return h;
	}

	private StandCostHarness() {
	}
}
