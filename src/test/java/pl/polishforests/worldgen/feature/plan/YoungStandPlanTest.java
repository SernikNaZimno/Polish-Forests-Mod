package pl.polishforests.worldgen.feature.plan;

import static org.junit.jupiter.api.Assertions.assertArrayEquals;
import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNotNull;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashSet;
import java.util.List;
import java.util.Locale;
import java.util.Set;
import org.jspecify.annotations.Nullable;
import org.junit.jupiter.api.Test;
import pl.polishforests.worldgen.habitat.Association;
import pl.polishforests.worldgen.habitat.ForestSiteType;
import pl.polishforests.worldgen.habitat.Habitat;
import pl.polishforests.worldgen.habitat.HabitatBiome;
import pl.polishforests.worldgen.habitat.LandCover;
import pl.polishforests.worldgen.habitat.Soil;
import pl.polishforests.worldgen.habitat.Species;
import pl.polishforests.worldgen.habitat.Zone;
import pl.polishforests.worldgen.landscape.Noise;
import pl.polishforests.worldgen.tree.AgeClass;
import pl.polishforests.worldgen.tree.CrownLayer;
import pl.polishforests.worldgen.tree.CrownTerritories;
import pl.polishforests.worldgen.tree.CrownTerritory;
import pl.polishforests.worldgen.tree.ForestStandMap;
import pl.polishforests.worldgen.tree.StandMap;
import pl.polishforests.worldgen.tree.TreeRequest;
import pl.polishforests.worldgen.tree.TreeShapePlan;
import pl.polishforests.worldgen.tree.TreeVoxels;

/**
 * Step DR3 of docs/05-m3-drzewa.md: the young stages of the managed stands ({@link YoungStandPlan}) without the game.
 * Uniform stands of one stage on level ground (fresh pine forest; the lowland beech forest for the fellings in nests): the
 * plantation's 40–48 young trees per chunk in rows and its furrows, the thicket's 40–64 trees of 3–8 blocks closing the
 * canopy at 80–100%, the clearcut's 8–10 stumps per chunk in the spacing of the previous stand and its branch piles, the
 * nests of the beech forest in place of a clearcut, no young tree on water, the zones keeping the old stand; and the
 * isolation on the world's stand map: with the young stages the plan, the composition, the gaps and the crowns of every
 * tree rooted outside the stands of a young stage are those of the map without them, the natural stands have none, and
 * a map without them (the vanilla forests world, the previews) has no young stage at all.
 */
class YoungStandPlanTest {
	private static final long SEED = SimulatedStands.SEED;
	private static final GeneratedTreePalette GENERATED = GeneratedTreePalette.load();
	private static final float[] RAMP = {1, 1, 1, 1};
	private static final int CHUNKS = 8;

	private static int code(HabitatBiome biome, Zone zone) {
		int ranges = Species.FLAG_HORNBEAM | (biome == HabitatBiome.LOWLAND_BEECH_FOREST ? Species.FLAG_BEECH : 0);
		return Habitat.pack(biome, zone, ForestSiteType.NONE, Association.TYPICAL, LandCover.forBiome(biome), ranges,
				Soil.forBiome(biome, Zone.NONE));
	}

	/** A managed stand of one young stage everywhere (one stand, its site at (site, site)), grown class mature. */
	private static StandMap uniform(@Nullable AgeClass young, double site) {
		return new StandMap() {
			@Override
			public AgeClass ageClass(int x, int z) {
				return AgeClass.MATURE;
			}

			@Override
			public boolean natural(int x, int z) {
				return false;
			}

			@Override
			public boolean canopyGap(int x, int z) {
				return false;
			}

			@Override
			public @Nullable AgeClass youngStage(int x, int z) {
				return young;
			}

			@Override
			public boolean youngNear(int minX, int minZ, int maxX, int maxZ) {
				return young != null;
			}

			@Override
			public long standKey(int x, int z) {
				return 0x0000_0003_0000_0007L;
			}

			@Override
			public double[] standSite(int x, int z) {
				return new double[] {site, site};
			}
		};
	}

	private static TreeStandPlan.Stand stand(StandMap map) {
		return new TreeStandPlan.Stand(RAMP, new Noise(SEED).derive("feature.tree_stand.gaps"), 1, map, null);
	}

	private static YoungStandPlan.Chunk plan(StandMap map, int code, int[] water, int a, int b) {
		int[] codes = new int[256];
		Arrays.fill(codes, code);
		return YoungStandPlan.plan(codes, water, GENERATED.palette, SEED, a, b, stand(map));
	}

	private static List<YoungStandPlan.Chunk> chunks(StandMap map, int code) {
		List<YoungStandPlan.Chunk> out = new ArrayList<>();
		for (int a = 0; a < CHUNKS; a++) {
			for (int b = 0; b < CHUNKS; b++) {
				out.add(plan(map, code, new int[256], a, b));
			}
		}
		return out;
	}

	@Test
	void plantationGrowsFortyToFortyEightTreesPerChunkInRows() {
		StandMap map = uniform(AgeClass.PLANTATION, -1000);
		int trees = 0;
		int furrows = 0;
		for (YoungStandPlan.Chunk c : chunks(map, code(HabitatBiome.FRESH_PINE_FOREST, Zone.NONE))) {
			trees += c.trees().size();
			assertTrue(c.piles().isEmpty(), "branch piles in a plantation");
			for (YoungStandPlan.Planting p : c.trees()) {
				assertEquals(YoungStandPlan.Kind.PLANTATION, p.kind());
				assertTrue(p.height() >= 1 && p.height() <= 3, "height of a planted tree " + p.height());
				assertFalse(c.furrow((p.x() & 15) << 4 | (p.z() & 15)), "a tree on a furrow column");
				TreeVoxels v = YoungStandPlan.voxels(p, GENERATED.species.get(p.tree()), SEED, 65);
				assertTrue(v.woodCount() >= 1, "a planted tree of procedural wood (no sapling block, ZM-7)");
			}
			for (int col = 0; col < 256; col++) {
				furrows += c.furrow(col) ? 1 : 0;
			}
		}
		double perChunk = trees / (double) (CHUNKS * CHUNKS);
		double furrowShare = furrows / (256.0 * CHUNKS * CHUNKS);
		System.out.printf(Locale.ROOT, "[young] plantation %.1f trees per chunk, furrows %.1f%% of the columns%n", perChunk,
				100 * furrowShare);
		assertTrue(perChunk >= 40 && perChunk <= 48, "plantation trees per chunk " + perChunk + " (M3-14: 40–48)");
		assertTrue(furrowShare > 0.1 && furrowShare < 0.34, "share of the furrow columns " + furrowShare);
	}

	@Test
	void thicketGrowsFortyToSixtyFourTreesClosingTheCanopy() {
		StandMap map = uniform(AgeClass.THICKET, -1000);
		int trees = 0;
		Set<Long> covered = new HashSet<>();
		for (YoungStandPlan.Chunk c : chunks(map, code(HabitatBiome.FRESH_PINE_FOREST, Zone.NONE))) {
			trees += c.trees().size();
			assertTrue(c.piles().isEmpty(), "branch piles in a thicket");
			for (YoungStandPlan.Planting p : c.trees()) {
				assertEquals(YoungStandPlan.Kind.THICKET, p.kind());
				assertTrue(p.height() >= YoungStandPlan.THICKET_MIN && p.height() <= YoungStandPlan.THICKET_MAX, "thicket height");
				// As the tree stand writes it: the crown clipped to the chunk of the trunk.
				TreeVoxels v = pl.polishforests.worldgen.tree.YoungTreePlan.clip(YoungStandPlan.voxels(p, GENERATED.species.get(p.tree()), SEED,
						SimulatedStands.GROUND + 1), p.x() & ~15, p.z() & ~15);
				for (int i = 0; i < v.leafCount(); i++) {
					assertTrue(pl.polishforests.worldgen.tree.YoungTreePlan.inside(p.x() + v.leafX(i), p.z() + v.leafZ(i), p.x() & ~15,
							p.z() & ~15), "a leaf outside the chunk of the trunk");
					// The canopy of the census: leaves at 3 blocks or more above the ground (the base is 1 above).
					if (v.leafY(i) >= 2) {
						covered.add((long) (p.x() + v.leafX(i)) << 32 ^ (p.z() + v.leafZ(i) & 0xFFFF_FFFFL));
					}
				}
			}
		}
		int inner = 0;
		for (long k : covered) {
			int x = (int) (k >> 32);
			int z = (int) k;
			inner += x >= 16 && x < (CHUNKS - 1) * 16 && z >= 16 && z < (CHUNKS - 1) * 16 ? 1 : 0;
		}
		double perChunk = trees / (double) (CHUNKS * CHUNKS);
		double closure = inner / (256.0 * (CHUNKS - 2) * (CHUNKS - 2));
		System.out.printf(Locale.ROOT, "[young] thicket %.1f trees per chunk, canopy closure %.1f%%%n", perChunk, 100 * closure);
		assertTrue(perChunk >= 40 && perChunk <= 64, "thicket trees per chunk " + perChunk + " (40–64)");
		assertTrue(closure >= 0.8, "thicket canopy closure " + closure + " (80–100%)");
	}

	@Test
	void clearcutLeavesStumpsInTheSpacingOfTheStandAndBranchPiles() {
		StandMap map = uniform(AgeClass.CLEARCUT, -1000);
		int code = code(HabitatBiome.FRESH_PINE_FOREST, Zone.NONE);
		int piles = 0;
		for (YoungStandPlan.Chunk c : chunks(map, code)) {
			assertTrue(c.trees().isEmpty(), "young trees inside a clearcut (no mantle away from its edge)");
			piles += c.piles().size();
			for (YoungStandPlan.Pile p : c.piles()) {
				assertTrue(p.radius() >= 1 && p.radius() <= 2, "a pile of thin trunks");
				assertTrue(p.length() >= 3 && p.length() <= 5 && p.width() >= 1 && p.width() <= 2, "pile size");
				assertFalse(YoungStandPlan.pileBlocks(p).isEmpty());
			}
		}
		// The stumps: the canopy trees of the stand before the step (the plan of the grown class) in the cleared columns.
		int[] codes = new int[256];
		Arrays.fill(codes, code);
		TreeStandPlan.Stand stand = stand(map);
		int stumps = 0;
		for (int a = 0; a < CHUNKS; a++) {
			for (int b = 0; b < CHUNKS; b++) {
				for (int p : TreeStandPlan.of(codes, new int[256], GENERATED.palette, SEED, a, b, stand)) {
					if (!GENERATED.procedural(TreeStandPlan.tree(p))) {
						continue;
					}
					int col = TreeStandPlan.column(p);
					int x = (a << 4) + (col >> 4);
					int z = (b << 4) + (col & 15);
					YoungStandPlan.Use use = YoungStandPlan.use(map, SEED, code, x, z);
					assertEquals(YoungStandPlan.Use.CLEAR, use);
					stumps += YoungStandPlan.stump(use, TreeStandPlan.layer(p), AgeClass.MATURE, SEED, x, z) ? 1 : 0;
				}
			}
		}
		double perChunk = stumps / (double) (CHUNKS * CHUNKS);
		double pilesPerChunk = piles / (double) (CHUNKS * CHUNKS);
		System.out.printf(Locale.ROOT, "[young] clearcut %.1f stumps of the felled canopy per chunk, %.2f branch piles per chunk%n",
				perChunk, pilesPerChunk);
		// 8–10 per chunk in the game (the census of the game test young: a few felled trees leave no stump where none fits,
		// the dead wood palette adds a few), so the plan a little above 9.
		assertTrue(perChunk >= 8.0 && perChunk <= 10.5, "felled stumps per chunk " + perChunk);
		assertTrue(pilesPerChunk >= 0.2 && pilesPerChunk <= 1.2, "branch piles per chunk " + pilesPerChunk);
	}

	@Test
	void clearcutKeepsGroupsOfOldTreesAndGrowsAMantleAtItsEdge() {
		StandMap map = uniform(AgeClass.CLEARCUT, 40);
		int code = code(HabitatBiome.FRESH_PINE_FOREST, Zone.NONE);
		assertEquals(YoungStandPlan.Use.OLD, YoungStandPlan.use(map, SEED, code, 40, 40), "the site of the stand is a biogroup");
		assertEquals(YoungStandPlan.Use.OLD, YoungStandPlan.use(map, SEED, code, 48, 40), "within the smallest group");
		// The edge: a clearcut bordered by grown stands at x < 0.
		StandMap edged = new StandMap() {
			@Override
			public AgeClass ageClass(int x, int z) {
				return AgeClass.MATURE;
			}

			@Override
			public boolean natural(int x, int z) {
				return false;
			}

			@Override
			public boolean canopyGap(int x, int z) {
				return false;
			}

			@Override
			public @Nullable AgeClass youngStage(int x, int z) {
				return x >= 0 ? AgeClass.CLEARCUT : null;
			}

			@Override
			public boolean youngNear(int minX, int minZ, int maxX, int maxZ) {
				return true;
			}

			@Override
			public double[] standSite(int x, int z) {
				return new double[] {-5000, -5000};
			}
		};
		for (int z = 0; z < 64; z++) {
			for (int x = 0; x < YoungStandPlan.MANTLE_WIDTH; x++) {
				assertEquals(YoungStandPlan.Use.MANTLE, YoungStandPlan.use(edged, SEED, code, x, z), "mantle at the edge");
			}
			assertEquals(YoungStandPlan.Use.CLEAR, YoungStandPlan.use(edged, SEED, code, YoungStandPlan.MANTLE_WIDTH, z));
			assertEquals(YoungStandPlan.Use.OLD, YoungStandPlan.use(edged, SEED, code, -1, z), "the stand beyond the edge");
		}
		int mantle = 0;
		for (int b = 0; b < 4; b++) {
			for (YoungStandPlan.Planting p : plan(edged, code, new int[256], 0, b).trees()) {
				assertEquals(YoungStandPlan.Kind.MANTLE, p.kind());
				assertTrue(p.x() < YoungStandPlan.MANTLE_WIDTH, "a mantle tree inside the clearcut");
				mantle++;
			}
		}
		assertTrue(mantle > 0, "no tree of the mantle");
	}

	@Test
	void beechAndFirForestsFellInNestsInsteadOfClearcuts() {
		StandMap map = uniform(AgeClass.CLEARCUT, -1000);
		int code = code(HabitatBiome.LOWLAND_BEECH_FOREST, Zone.NONE);
		int nest = 0;
		int old = 0;
		for (int x = 0; x < CHUNKS * 16; x++) {
			for (int z = 0; z < CHUNKS * 16; z++) {
				YoungStandPlan.Use use = YoungStandPlan.use(map, SEED, code, x, z);
				assertTrue(use == YoungStandPlan.Use.NEST || use == YoungStandPlan.Use.OLD, "a beech forest clearcut: " + use);
				nest += use == YoungStandPlan.Use.NEST ? 1 : 0;
				old += use == YoungStandPlan.Use.OLD ? 1 : 0;
			}
		}
		double share = nest / (double) (nest + old);
		System.out.printf(Locale.ROOT, "[young] fellings in nests: %.1f%% of the stand in nests%n", 100 * share);
		assertTrue(share > 0.05 && share < 0.5, "share of the nests " + share);
		int young = 0;
		for (YoungStandPlan.Chunk c : chunks(map, code)) {
			assertTrue(c.piles().isEmpty(), "branch piles of a felling in nests");
			for (YoungStandPlan.Planting p : c.trees()) {
				assertEquals(YoungStandPlan.Kind.NEST, p.kind());
				assertTrue(YoungStandPlan.nest(SEED, p.x(), p.z()), "a nest tree outside a nest");
				young++;
			}
		}
		assertTrue(young > 0, "no young tree in the nests");
		for (HabitatBiome b : new HabitatBiome[] {HabitatBiome.LOWLAND_BEECH_FOREST, HabitatBiome.MONTANE_BEECH_FOREST,
				HabitatBiome.UPLAND_FIR_FOREST}) {
			assertTrue(YoungStandPlan.nestForest(b), b.id());
		}
		assertFalse(YoungStandPlan.nestForest(HabitatBiome.OAK_HORNBEAM_FOREST));
	}

	@Test
	void noYoungTreeOnWaterAndTheZonesKeepTheOldStand() {
		int code = code(HabitatBiome.FRESH_PINE_FOREST, Zone.NONE);
		int[] water = new int[256];
		for (int c = 0; c < 256; c++) {
			water[c] = (c >> 4) % 3 == 0 ? 1 : 0;
		}
		for (AgeClass stage : AgeClass.young()) {
			StandMap map = uniform(stage, -1000);
			for (int a = 0; a < 3; a++) {
				YoungStandPlan.Chunk c = plan(map, code, water, a, 0);
				for (YoungStandPlan.Planting p : c.trees()) {
					assertEquals(0, water[(p.x() & 15) << 4 | (p.z() & 15)], stage + ": a young tree on water");
				}
				for (int col = 0; col < 256; col++) {
					assertFalse(c.furrow(col) && water[col] > 0, stage + ": a furrow on water");
				}
				for (YoungStandPlan.Pile p : c.piles()) {
					assertEquals(0, water[(p.x() & 15) << 4 | (p.z() & 15)], stage + ": a pile on water");
				}
			}
			for (Zone zone : new Zone[] {Zone.SPRING_AREA, Zone.HERB_FRINGE, Zone.TALL_HERBS}) {
				int zoned = code(HabitatBiome.FRESH_PINE_FOREST, zone);
				for (int x = 0; x < 32; x++) {
					assertEquals(YoungStandPlan.Use.OLD, YoungStandPlan.use(map, SEED, zoned, x, 7), stage + " in zone " + zone);
				}
				assertTrue(plan(map, zoned, new int[256], 0, 0).empty(), stage + ": young trees in zone " + zone);
			}
		}
	}

	@Test
	void planIsAFunctionOfTheChunkInAnyOrder() {
		for (AgeClass stage : AgeClass.young()) {
			StandMap map = uniform(stage, 20);
			int code = code(HabitatBiome.FRESH_PINE_FOREST, Zone.NONE);
			List<YoungStandPlan.Chunk> forward = new ArrayList<>();
			for (int a = 0; a < 3; a++) {
				forward.add(plan(map, code, new int[256], a, 1));
			}
			for (int a = 2; a >= 0; a--) {
				YoungStandPlan.Chunk again = plan(map, code, new int[256], a, 1);
				assertEquals(forward.get(a).trees(), again.trees(), stage + " trees");
				assertEquals(forward.get(a).piles(), again.piles(), stage + " piles");
				assertArrayEquals(forward.get(a).furrows(), again.furrows(), stage + " furrows");
			}
		}
	}

	/** A point of a managed forest stand of a young stage in the world's stand map, far from its edge. */
	private static int[] find(ForestStandMap map, AgeClass stage) {
		for (int r = 0; r < 40_000; r += 64) {
			for (int x = -r; x <= r; x += 64) {
				for (int z : new int[] {-r, r}) {
					if (map.youngStage(x, z) == stage && map.youngStage(x + 40, z) == stage && map.youngStage(x, z + 40) == stage
							&& map.youngStage(x - 40, z) == stage && map.youngStage(x, z - 40) == stage) {
						return new int[] {x, z};
					}
				}
			}
		}
		throw new AssertionError("no stand of " + stage);
	}

	@Test
	void worldMapWithoutTheYoungStagesHasNone() {
		ForestStandMap map = new ForestStandMap(SEED, 1, 0.85);
		assertFalse(map.youngStands());
		for (int x = -20_000; x < 20_000; x += 97) {
			assertNull(map.youngStage(x, x * 3 % 7_919));
		}
		assertFalse(map.youngNear(0, 0, 15, 15));
	}

	/**
	 * The isolation of the step: around a stand of each young stage of the world's stand map, the plan of every chunk, the
	 * composition and the gaps of every column and the crown of every procedural tree rooted outside the stands of a young
	 * stage are those of the map without the young stages (block for block: equal voxels).
	 */
	@Test
	void standsOutsideTheYoungStagesStayTreeForTree() {
		ForestStandMap off = new ForestStandMap(SEED, 1, 0.85);
		ForestStandMap on = new ForestStandMap(SEED, 1, 0.85).withYoungStands(true);
		int code = code(HabitatBiome.FRESH_PINE_FOREST, Zone.NONE);
		int[] codes = new int[256];
		Arrays.fill(codes, code);
		int compared = 0;
		int skipped = 0;
		for (AgeClass stage : AgeClass.young()) {
			int[] at = find(on, stage);
			int cx = at[0] >> 4;
			int cz = at[1] >> 4;
			// A square of chunks from the inside of the stand across its edge into the neighbors.
			Voxels a = new Voxels(off, codes);
			Voxels b = new Voxels(on, codes);
			for (int i = cx - 2; i <= cx + 14; i += 4) {
				for (int j = cz - 2; j <= cz + 14; j += 4) {
					int[] pa = a.plan(i, j);
					int[] pb = b.plan(i, j);
					assertArrayEquals(pa, pb, stage + ": the plan of chunk " + i + ", " + j);
					for (int p : pa) {
						if (!GENERATED.procedural(TreeStandPlan.tree(p))) {
							continue;
						}
						int col = TreeStandPlan.column(p);
						int x = (i << 4) + (col >> 4);
						int z = (j << 4) + (col & 15);
						assertEquals(off.composition(x, z, code), on.composition(x, z, code));
						assertEquals(off.gapDepth(x, z), on.gapDepth(x, z), 0);
						if (on.youngStage(x, z) != null) {
							skipped++;
							continue;
						}
						assertEquals(a.voxels(i, j, p), b.voxels(i, j, p), stage + ": the tree at " + x + ", " + z);
						compared++;
					}
				}
			}
		}
		System.out.printf(Locale.ROOT, "[young] isolation: %d trees outside the young stages equal, %d inside%n", compared, skipped);
		assertTrue(compared > 100 && skipped > 100, "too few trees on either side: " + compared + " / " + skipped);
	}

	@Test
	void biogroupsStayUnderFivePercentOfTheClearcuts() {
		ForestStandMap on = new ForestStandMap(SEED, 1, 0.85).withYoungStands(true);
		int code = code(HabitatBiome.FRESH_PINE_FOREST, Zone.NONE);
		long clear = 0;
		long kept = 0;
		for (int x = -30_000; x < 30_000; x += 8) {
			for (int z = -2_000; z < 2_000; z += 8) {
				if (on.youngStage(x, z) != AgeClass.CLEARCUT) {
					continue;
				}
				YoungStandPlan.Use use = YoungStandPlan.use(on, SEED, code, x, z);
				kept += use == YoungStandPlan.Use.OLD ? 1 : 0;
				clear++;
			}
		}
		double share = kept / (double) Math.max(1, clear);
		System.out.printf(Locale.ROOT, "[young] biogroups %.2f%% of %d clearcut columns%n", 100 * share, clear);
		assertTrue(clear > 1000, "too few clearcut columns: " + clear);
		assertTrue(share > 0 && share <= 0.05, "share of the groups of old trees " + share);
	}

	/**
	 * The sites of the cost test of the young stages ({@code -PstandCostSet=young}): each lies in a stand of its stage, its
	 * chunks plan young trees, and the plans are the same in one and in four threads.
	 */
	@Test
	void costSitesOfTheYoungStages() {
		for (pl.polishforests.worldgen.chunk.PolandScale scale : pl.polishforests.worldgen.chunk.PolandScale.values()) {
			StandCostHarness.World w = new StandCostHarness.World(scale);
			StandCostHarness.Fields f = new StandCostHarness.Fields(w, StandCostHarness.StandSeed.POLAND, true);
			for (StandCostHarness.Site site : StandCostHarness.sites("young")) {
				if (site.scale() != scale) {
					continue;
				}
				w.prepare(site, 3);
				AgeClass stage = AgeClass.byId(site.name().substring(0, site.name().indexOf('_')));
				assertEquals(stage, f.stands.youngStage(site.x(), site.z()), site.toString());
				StandCostHarness.Timers one = new StandCostHarness.Timers(false, true);
				long h1 = StandCostHarness.run(w, List.of(site), 3, StandCostHarness.StandSeed.POLAND, 1, one, GENERATED.palette, true);
				long h4 = StandCostHarness.run(w, List.of(site), 3, StandCostHarness.StandSeed.POLAND, 4,
						new StandCostHarness.Timers(false, true), GENERATED.palette, true);
				assertEquals(h1, h4, site + ": one and four threads");
				System.out.printf(Locale.ROOT, "[young] cost site %s %s: %.1f young trees, %.1f planner trees per chunk%n",
						scale.getSerializedName(), site.name(), one.youngTrees.sum() / 9.0, one.trees.sum() / 9.0);
				if (stage != AgeClass.CLEARCUT) {
					assertTrue(one.youngTrees.sum() > 9 * 20, site + ": too few young trees");
				}
			}
		}
	}

	@Test
	void stagesOfTheMapForTheCommands() {
		for (AgeClass stage : AgeClass.young()) {
			assertTrue(stage.isYoung());
			assertEquals(stage, AgeClass.byId(stage.id()));
		}
		for (AgeClass age : AgeClass.grown()) {
			assertFalse(age.isYoung());
		}
		ForestStandMap on = new ForestStandMap(SEED, 1, 0.85).withYoungStands(true);
		int[] at = find(on, AgeClass.PLANTATION);
		assertNotNull(on.standSite(at[0], at[1]));
		assertEquals(on.standKey(at[0], at[1]), on.standKey(at[0] + 20, at[1]), "one stand");
	}

	/** DP-259: the command {@code here} names a young stage only where the old trees of the stand are gone. */
	@Test
	void theCommandNamesTheYoungStageOnlyWhereTheOldTreesAreGone() {
		int pine = code(HabitatBiome.FRESH_PINE_FOREST, Zone.NONE);
		assertEquals(AgeClass.MATURE, YoungStandPlan.ageAt(uniform(null, -1000), SEED, pine, 7, 7), "a grown stand");
		assertEquals(AgeClass.MATURE, YoungStandPlan.ageAt(uniform(AgeClass.CLEARCUT, 40), SEED, pine, 40, 40),
				"the group of old trees around the site of a clearcut");
		for (AgeClass stage : AgeClass.young()) {
			StandMap map = uniform(stage, -1000);
			assertEquals(stage, YoungStandPlan.ageAt(map, SEED, pine, 7, 7));
			assertEquals(AgeClass.MATURE,
					YoungStandPlan.ageAt(map, SEED, code(HabitatBiome.FRESH_PINE_FOREST, Zone.SPRING_AREA), 7, 7),
					stage + ": the old trees of a zone");
		}
		// A beech forest fells in nests: the stage in the nests, the old stand between them.
		StandMap map = uniform(AgeClass.CLEARCUT, -1000);
		int beech = code(HabitatBiome.LOWLAND_BEECH_FOREST, Zone.NONE);
		int nests = 0;
		for (int x = 0; x < 64; x++) {
			for (int z = 0; z < 64; z++) {
				boolean nest = YoungStandPlan.nest(SEED, x, z);
				assertEquals(nest ? AgeClass.CLEARCUT : AgeClass.MATURE, YoungStandPlan.ageAt(map, SEED, beech, x, z),
						"beech forest at " + x + ", " + z);
				nests += nest ? 1 : 0;
			}
		}
		assertTrue(nests > 0 && nests < 64 * 64, "columns in the nests " + nests);
	}

	/** The plans and the crowns of the trees of a stand map, as {@code SimulatedStands} plans them. */
	private static final class Voxels {
		private final StandMap map;
		private final int[] codes;
		private final TreeStandPlan.Stand stand;
		private final CrownTerritories crowns;
		private final CrownTerritories.Session session;
		private final int[] region = new int[Ecotone.SPAN * Ecotone.SPAN];

		Voxels(StandMap map, int[] codes) {
			this.map = map;
			this.codes = codes;
			this.crowns = new CrownTerritories(SEED, map);
			this.stand = new TreeStandPlan.Stand(RAMP, new Noise(SEED).derive("feature.tree_stand.gaps"), 1, map, crowns);
			this.session = crowns.session();
			Arrays.fill(region, codes[0]);
		}

		int[] plan(int a, int b) {
			return TreeStandPlan.of(codes, new int[256], GENERATED.palette, SEED, a, b, stand);
		}

		TreeVoxels voxels(int a, int b, int p) {
			int[] plan = plan(a, b);
			StandVacancies v = new StandVacancies(a, b, plan, new Ecotone.Region(a, b, region, 1), GENERATED.palette, stand,
					new StandVacancies.Neighbors() {
						@Override
						public int waterDepth(int x, int z) {
							return 0;
						}

						@Override
						public float[] ramp(int chunkX, int chunkZ) {
							return RAMP;
						}
					}, new TreeStandPlan.Candidates(SEED), SEED);
			int t = TreeStandPlan.tree(p);
			int c = TreeStandPlan.column(p);
			int x = (a << 4) + (c >> 4);
			int z = (b << 4) + (c & 15);
			CrownLayer layer = TreeStandPlan.layer(p);
			CrownTerritory territory = session.territory(x, z, v);
			AgeClass age = layer == CrownLayer.REGENERATION && map.canopyGap(x, z) ? AgeClass.POLE_STAGE : map.ageClass(x, z);
			return TreeShapePlan.plan(new TreeRequest(GENERATED.species.get(t), layer, age, SEED, x, SimulatedStands.GROUND + 1, z,
					territory, session::candidate, map, (gx, gz) -> SimulatedStands.GROUND, null,
					pl.polishforests.worldgen.tree.TreeSize.ONE, pl.polishforests.worldgen.tree.TreeForm.of(GENERATED.forms.get(t))));
		}
	}
}
