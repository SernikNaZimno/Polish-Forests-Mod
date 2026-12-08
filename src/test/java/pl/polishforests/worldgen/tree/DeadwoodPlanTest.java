package pl.polishforests.worldgen.tree;

import static org.junit.jupiter.api.Assertions.assertArrayEquals;
import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNotNull;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.util.ArrayList;
import java.util.EnumMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import org.junit.jupiter.api.Test;
import pl.polishforests.worldgen.habitat.Species;
import pl.polishforests.worldgen.landscape.Noise;
import pl.polishforests.worldgen.norms.CensusGrid;
import pl.polishforests.worldgen.norms.ForestCensus;

/**
 * The dead wood planner (step V11 of docs/04-pionowy-wycinek.md, §5 {@code DeadwoodPlanTest}): valid wood (the parent
 * chain, radii), determinism, logs resting on the ground (step F2, CP1-d: every block lying on the ground has it right
 * below, on rolling ground, on a slope and beside a dip or a pit), nothing in the unknown columns (water, streets, outside the window),
 * each kind counted by the census as it should be, the managed share and the ways of dying of the species.
 */
class DeadwoodPlanTest {
	private static final long SEED = 20260927L;
	private static final int GROUND = 64;
	/** The write window of chunk (0, 0): its eight neighbors. */
	private static final int MIN = -16;
	private static final int MAX = 31;

	private static TreeShapePlan.Ground flat() {
		return (x, z) -> x < MIN || x > MAX || z < MIN || z > MAX ? TreeShapePlan.Ground.UNKNOWN : GROUND;
	}

	/** Rolling ground: ±amplitude blocks, a wavelength of about 14 blocks, unknown outside the window. */
	private static TreeShapePlan.Ground rolling(double amplitude) {
		Noise n = new Noise(SEED).derive("test.deadwood.ground");
		return (x, z) -> x < MIN || x > MAX || z < MIN || z > MAX ? TreeShapePlan.Ground.UNKNOWN
				: GROUND + (int) Math.round(amplitude * n.fbm(x, z, 14, 2, 0.5));
	}

	private static DeadwoodVoxels plan(Species s, DeadwoodPlan.Kind kind, AgeClass age, boolean natural, int x, int z,
			TreeShapePlan.Ground g) {
		return DeadwoodPlan.plan(new DeadwoodPlan.Request(s, kind, CrownLayer.CANOPY, age, natural, SEED, x, g.top(x, z) + 1, z, g));
	}

	@Test
	void everyObjectHasValidWoodInsideTheWindow() {
		Map<DeadwoodPlan.Kind, Integer> empty = new EnumMap<>(DeadwoodPlan.Kind.class);
		int plans = 0;
		for (Species s : SpeciesShape.species()) {
			for (DeadwoodPlan.Kind kind : DeadwoodPlan.Kind.values()) {
				for (AgeClass age : List.of(AgeClass.MATURE, AgeClass.OLD_GROWTH)) {
					for (int k = 0; k < 4; k++) {
						int x = 3 * k + 2;
						int z = 15 - 4 * k;
						DeadwoodVoxels v = plan(s, kind, age, true, x, z, flat());
						plans++;
						if (v.empty()) {
							// Step F6: the thin stem of the rowan (a tree of the subcanopy in a stand) gives no log of 2 px.
							if (!SpeciesShape.understory(s)) {
								empty.merge(kind, 1, Integer::sum);
							}
							continue;
						}
						checkWood(v, flat());
					}
				}
			}
		}
		int perKind = plans / DeadwoodPlan.Kind.values().length;
		for (Map.Entry<DeadwoodPlan.Kind, Integer> e : empty.entrySet()) {
			assertTrue(e.getValue() <= perKind / 20, e.getKey() + ": " + e.getValue() + " empty plans of " + perKind);
		}
		// The pole stage has the dead wood of the previous generation (its own stems are about 1 px thin).
		assertEquals(AgeClass.MATURE, DeadwoodPlan.deadAge(AgeClass.POLE_STAGE, false));
		assertEquals(AgeClass.OLD_GROWTH, DeadwoodPlan.deadAge(AgeClass.MATURE, true));
	}

	/** Parents face-adjacent and earlier, radii 1-7, every block above the ground of a known column. */
	private static void checkWood(DeadwoodVoxels v, TreeShapePlan.Ground g) {
		TreeVoxels t = v.wood();
		int roots = 0;
		for (int i = 0; i < t.woodCount(); i++) {
			assertTrue(t.radius(i) >= 1 && t.radius(i) <= 7, "radius " + t.radius(i));
			int x = t.x() + t.woodX(i);
			int z = t.z() + t.woodZ(i);
			int top = g.top(x, z);
			assertTrue(top != TreeShapePlan.Ground.UNKNOWN, v.kind() + ": wood in an unknown column " + x + ", " + z);
			assertTrue(t.y() + t.woodY(i) > top, v.kind() + ": wood in the ground at " + x + ", " + z);
			int p = t.parentIndex(i);
			if (p < 0) {
				// One root; a broken tree has two pieces, the snag and its top lying beside it.
				roots++;
				assertTrue(i == 0 || v.kind() == DeadwoodPlan.Kind.BROKEN && roots == 2, v.kind() + ": a second root at " + i);
				continue;
			}
			assertTrue(p < i, "parent before child");
			int[] step = TreeVoxels.STEP[t.parent(i)];
			assertEquals(t.woodX(p), t.woodX(i) + step[0], "parent x");
			assertEquals(t.woodY(p), t.woodY(i) + step[1], "parent y");
			assertEquals(t.woodZ(p), t.woodZ(i) + step[2], "parent z");
		}
		for (int s : v.soil()) {
			assertTrue(g.top(t.x() + v.x(s), t.z() + v.z(s)) != TreeShapePlan.Ground.UNKNOWN, "soil in an unknown column");
		}
		for (int p : v.pit()) {
			assertTrue(g.top(t.x() + v.x(p), t.z() + v.z(p)) != TreeShapePlan.Ground.UNKNOWN, "pit in an unknown column");
		}
	}

	@Test
	void plansAreDeterministic() {
		for (DeadwoodPlan.Kind kind : DeadwoodPlan.Kind.values()) {
			DeadwoodVoxels a = plan(Species.OAK, kind, AgeClass.OLD_GROWTH, true, 5, 9, rolling(3));
			DeadwoodVoxels b = plan(Species.OAK, kind, AgeClass.OLD_GROWTH, true, 5, 9, rolling(3));
			assertEquals(a.wood(), b.wood(), kind.name());
			assertArrayEquals(a.soil(), b.soil());
			assertArrayEquals(a.pit(), b.pit());
			assertArrayEquals(a.cover(), b.cover());
			assertEquals(a.direction(), b.direction());
		}
	}

	/**
	 * Lying stems on rolling ground of ±1.5 and ±3 blocks (review of V11, round 1: a log one block above lower ground along
	 * its length reads as a fence rail; step F2 of docs/06-wersja-1-0.md, CP1-d: no lying wood in the air at all): every
	 * block of the stem and every block marked {@link DeadwoodVoxels#resting} (limbs turned flat, the stub of roots) has
	 * the ground right below it.
	 */
	@Test
	void logsRestOnRollingGround() {
		for (double amplitude : new double[] {1.5, 3}) {
			TreeShapePlan.Ground g = rolling(amplitude);
			Noise pick = new Noise(SEED).derive("test.deadwood.positions");
			int objects = 0;
			int planned = 0;
			int lyingBlocks = 0;
			int overDip = 0;
			int withDip = 0;
			for (DeadwoodPlan.Kind kind : new DeadwoodPlan.Kind[] {DeadwoodPlan.Kind.LOG, DeadwoodPlan.Kind.BROKEN,
					DeadwoodPlan.Kind.WINDTHROW}) {
				for (int k = 0; k < 150; k++) {
					int x = (int) (pick.unit(k, kind.ordinal(), 1) * 16);
					int z = (int) (pick.unit(k, kind.ordinal(), 2) * 16);
					Species s = new ArrayList<>(SpeciesShape.species()).get(k % SpeciesShape.species().size());
					DeadwoodVoxels v = plan(s, kind, k % 3 == 0 ? AgeClass.MATURE : AgeClass.OLD_GROWTH, k % 2 == 0, x, z, g);
					planned++;
					if (v.empty() || v.direction() < 0) {
						continue;
					}
					checkWood(v, g);
					int[] air = DeadwoodGrid.lyingAir(v, g);
					int n = air.length;
					if (n == 0) {
						continue;
					}
					objects++;
					lyingBlocks += n;
					int ok = 0;
					int ones = 0;
					int run = 0;
					String where = String.format(Locale.ROOT, "%s of %s at %d, %d (±%.1f)", kind, s, x, z, amplitude);
					for (int a : air) {
						assertTrue(a <= 1, where + ": over " + a + " blocks of air");
						ok += a == 0 ? 1 : 0;
						ones += a == 1 ? 1 : 0;
						run = a == 1 ? run + 1 : 0;
						assertTrue(run <= DeadwoodPlan.MAX_GAP_RUN, where + ": " + run + " blocks in a row over a dip");
					}
					assertEquals(0, air[n - 1], where + ": the tip hangs");
					assertTrue(ok >= DeadwoodPlan.MIN_RESTING * n - 1e-9, where + ": " + ok + " of " + n + " blocks rest");
					assertRest(v, g, where);
					overDip += ones;
					withDip += ones > 0 ? 1 : 0;
				}
			}
			assertTrue(objects > 300, "lying objects planned: " + objects);
			System.out.printf(Locale.ROOT, "[deadwood] rolling ground ±%.1f: %d lying objects of %d plans, %d blocks (%.1f per object), "
					+ "%.1f%% blocks over one block of air, %.1f%% objects with such a block%n", amplitude, objects, planned, lyingBlocks,
					lyingBlocks / (double) objects, 100.0 * overDip / lyingBlocks, 100.0 * withDip / objects);
		}
	}

	/** Step F2: every lying stem block is marked resting, and every resting block has the ground right below it. */
	private static int assertRest(DeadwoodVoxels v, TreeShapePlan.Ground g, String where) {
		TreeVoxels t = v.wood();
		for (int i : v.lyingStem()) {
			assertTrue(v.resting()[i], where + ": a stem block not marked resting");
		}
		int n = 0;
		for (int i = 0; i < t.woodCount(); i++) {
			if (v.resting()[i]) {
				int x = t.x() + t.woodX(i);
				int z = t.z() + t.woodZ(i);
				assertEquals(t.y() + t.woodY(i) - 1, g.top(x, z), where + ": a lying block without ground below at " + x + ", " + z);
				n++;
			}
		}
		return n;
	}

	/**
	 * Step F2 (CP1-d) on a slope: the ground rises one block every two columns to the east. A log never lies down the
	 * slope over the steps (the chain would end after two blocks); the lying wood goes along the contour, and every block
	 * of it lying on the ground has the ground right below it (until F2 a log on a slope could lie at the level of its base
	 * over a fifth of its length over air).
	 */
	@Test
	void onASlopeLogsLieAlongTheContourOnTheGround() {
		TreeShapePlan.Ground g = (x, z) -> x < MIN || x > MAX || z < MIN || z > MAX ? TreeShapePlan.Ground.UNKNOWN
				: GROUND + Math.floorDiv(x, 2);
		int lying = 0;
		int resting = 0;
		for (Species s : List.of(Species.OAK, Species.BEECH, Species.SCOTS_PINE, Species.SPRUCE, Species.BIRCH)) {
			for (DeadwoodPlan.Kind kind : List.of(DeadwoodPlan.Kind.LOG, DeadwoodPlan.Kind.BROKEN, DeadwoodPlan.Kind.WINDTHROW)) {
				for (int k = 0; k < 8; k++) {
					int x = 2 + k;
					int z = 3 + k;
					DeadwoodVoxels v = plan(s, kind, AgeClass.OLD_GROWTH, true, x, z, g);
					if (v.empty() || v.direction() < 0) {
						continue;
					}
					String where = kind + " of " + s + " at " + x + ", " + z;
					checkWood(v, g);
					assertTrue(v.direction() == TreeVoxels.NORTH || v.direction() == TreeVoxels.SOUTH, where + ": down the slope");
					resting += assertRest(v, g, where);
					lying++;
				}
			}
		}
		assertTrue(lying > 60, "lying objects on the slope: " + lying);
		assertTrue(resting >= DeadwoodPlan.MIN_LOG * lying, "resting blocks: " + resting);
	}

	/**
	 * Step F2 (CP1-d) beside a dip and a pit: in a corridor one column wide running east (the ground on both sides and
	 * behind the base two blocks higher), a column four blocks east of the base one block lower (a dip a log bridged until
	 * F2) or three blocks lower (a pit): the chain ends before it, nothing lies over it at the base level, and limbs turned
	 * flat do not lie on the higher ground beside.
	 */
	@Test
	void besideADipOrAPitTheChainEndsBeforeIt() {
		for (int depth : new int[] {1, 3}) {
			TreeShapePlan.Ground g = (x, z) -> x < MIN || x > MAX || z < MIN || z > MAX ? TreeShapePlan.Ground.UNKNOWN
					: z != 8 || x < 8 ? GROUND + 2 : x == 12 ? GROUND - depth : GROUND;
			DeadwoodPlan.Request probe = new DeadwoodPlan.Request(Species.OAK, DeadwoodPlan.Kind.LOG, CrownLayer.CANOPY,
					AgeClass.OLD_GROWTH, true, SEED, 8, GROUND + 1, 8, g);
			assertEquals(4, DeadwoodPlan.fit(probe, TreeVoxels.EAST, 0, 12), "fit before the dip of " + depth);
			assertEquals(1, DeadwoodPlan.fit(probe, TreeVoxels.WEST, 0, 12), "fit into the higher ground: the base column only");
			int lying = 0;
			for (Species s : List.of(Species.OAK, Species.BEECH, Species.SCOTS_PINE, Species.SPRUCE, Species.HORNBEAM)) {
				for (DeadwoodPlan.Kind kind : List.of(DeadwoodPlan.Kind.LOG, DeadwoodPlan.Kind.WINDTHROW)) {
					DeadwoodVoxels v = plan(s, kind, AgeClass.OLD_GROWTH, true, 8, 8, g);
					if (v.empty() || v.direction() < 0) {
						continue;
					}
					String where = kind + " of " + s + " (dip " + depth + ")";
					checkWood(v, g);
					assertEquals(TreeVoxels.EAST, v.direction(), where);
					assertRest(v, g, where);
					TreeVoxels t = v.wood();
					for (int i = 0; i < t.woodCount(); i++) {
						assertFalse(t.woodY(i) == 0 && t.x() + t.woodX(i) >= 12, where + ": wood at the base level over the dip or past it");
					}
					lying++;
				}
			}
			assertTrue(lying >= 5, "lying objects in the corridor: " + lying);
		}
	}

	/**
	 * Review of F1, round 1 (DP-127): a log whose chain is cut at a taken block (a neighbor chunk's tree written first)
	 * keeps no moss or litter beside the unwritten rest: every kept cover block lies beside a written stem block, so the
	 * cover never lands on the free forest floor away from the wood, whatever the order of the chunks.
	 */
	@Test
	void coverOnlyBesideWrittenWoodOfACutLog() {
		int cut = 0;
		int dropped = 0;
		for (Species s : List.of(Species.BEECH, Species.OAK, Species.SCOTS_PINE)) {
			for (DeadwoodPlan.Kind kind : List.of(DeadwoodPlan.Kind.LOG, DeadwoodPlan.Kind.WINDTHROW)) {
				for (int k = 0; k < 6; k++) {
					DeadwoodVoxels v = plan(s, kind, AgeClass.OLD_GROWTH, true, 4 + 2 * k, 6 + k, flat());
					int[] stem = v.lyingStem();
					if (stem.length < 4) {
						continue;
					}
					TreeVoxels t = v.wood();
					assertEquals(v.cover().length, v.coverWood().length);
					// Nothing taken: every cover block is kept.
					boolean[] all = v.writable(i -> true);
					for (int i = 0; i < v.cover().length; i++) {
						assertTrue(v.coverKept(i, all));
					}
					// The chain taken at its middle block.
					int blocked = stem[stem.length / 2];
					boolean[] written = v.writable(i -> i != blocked);
					assertFalse(written[blocked]);
					assertFalse(written[stem[stem.length - 1]], "the rest of the chain after the taken block is left out");
					cut++;
					for (int i = 0; i < v.cover().length; i++) {
						int c = v.cover()[i];
						int w = v.coverWood()[i];
						// The cover lies beside its stem block (one block across the fall direction).
						assertEquals(1, Math.abs(v.x(c) - t.woodX(w)) + Math.abs(v.z(c) - t.woodZ(w)));
						if (!v.coverKept(i, written)) {
							dropped++;
							continue;
						}
						boolean beside = false;
						for (int j = 0; j < t.woodCount() && !beside; j++) {
							beside = written[j] && Math.max(Math.abs(v.x(c) - t.woodX(j)), Math.abs(v.z(c) - t.woodZ(j))) <= 1
									&& t.woodY(j) <= 1;
						}
						assertTrue(beside, "kept cover beside written wood: " + s + " " + kind);
					}
				}
			}
		}
		assertTrue(cut > 10, "cut logs " + cut);
		assertTrue(dropped > 0, "cover dropped beside the unwritten rest");
	}

	@Test
	void nothingInUnknownColumns() {
		// A stream across the window (x 10-12 unknown) and the window's edge.
		TreeShapePlan.Ground base = flat();
		TreeShapePlan.Ground g = (x, z) -> x >= 10 && x <= 12 ? TreeShapePlan.Ground.UNKNOWN : base.top(x, z);
		for (DeadwoodPlan.Kind kind : DeadwoodPlan.Kind.values()) {
			for (int x = 0; x < 16; x++) {
				if (x >= 10 && x <= 12) {
					continue;
				}
				DeadwoodVoxels v = plan(Species.SPRUCE, kind, AgeClass.OLD_GROWTH, true, x, 8, g);
				checkWood(v, g);
				for (int c : v.cover()) {
					assertTrue(g.top(v.wood().x() + v.x(c), v.wood().z() + v.z(c)) != TreeShapePlan.Ground.UNKNOWN);
				}
			}
		}
	}

	@Test
	void theCensusCountsEachKind() {
		Map<DeadwoodPlan.Kind, List<ForestCensus.Kind>> expected = Map.of(DeadwoodPlan.Kind.LOG, List.of(ForestCensus.Kind.LOG),
				DeadwoodPlan.Kind.SNAG, List.of(ForestCensus.Kind.SNAG), DeadwoodPlan.Kind.BROKEN,
				List.of(ForestCensus.Kind.LOG, ForestCensus.Kind.SNAG), DeadwoodPlan.Kind.WINDTHROW, List.of(ForestCensus.Kind.LOG),
				DeadwoodPlan.Kind.STUMP, List.of(ForestCensus.Kind.STUMP));
		for (Species s : List.of(Species.OAK, Species.SCOTS_PINE, Species.SPRUCE, Species.BIRCH)) {
			for (DeadwoodPlan.Kind kind : DeadwoodPlan.Kind.values()) {
				for (AgeClass age : List.of(AgeClass.MATURE, AgeClass.OLD_GROWTH)) {
					CensusGrid grid = grid();
					DeadwoodVoxels v = plan(s, kind, age, kind != DeadwoodPlan.Kind.STUMP, 8, 8, flat());
					assertFalse(v.empty(), kind + " of " + s);
					DeadwoodGrid.write(grid, v);
					List<ForestCensus.Kind> kinds = new ArrayList<>(ForestCensus.of(grid).objects().stream().map(ForestCensus.WoodObject::kind)
							.sorted().toList());
					List<ForestCensus.Kind> want = new ArrayList<>(expected.get(kind));
					want.sort(null);
					assertEquals(want, kinds, kind + " of " + s + " " + age);
				}
			}
		}
	}

	@Test
	void aSnagTakesNoLeavesOfTheCrownsAroundIt() {
		CensusGrid grid = grid();
		DeadwoodVoxels v = plan(Species.OAK, DeadwoodPlan.Kind.SNAG, AgeClass.OLD_GROWTH, true, 8, 8, flat());
		// A living tree two blocks away whose crown wraps the snag from 3 blocks up.
		for (int dy = 1; dy <= 14; dy++) {
			grid.setWood(11, dy, 8, true, CensusGrid.trunk(4, Species.HORNBEAM, "polishforests:hornbeam_trunk", TreeVoxels.DOWN));
		}
		for (int x = 4; x <= 14; x++) {
			for (int z = 4; z <= 12; z++) {
				for (int dy = 4; dy <= 14; dy++) {
					if (grid.cell(x, dy, z) == CensusGrid.AIR && Math.abs(x - 11) + Math.abs(z - 8) <= 5) {
						grid.set(x, dy, z, CensusGrid.LEAVES);
					}
				}
			}
		}
		DeadwoodGrid.write(grid, v);
		List<ForestCensus.WoodObject> objects = ForestCensus.of(grid).objects();
		assertEquals(2, objects.size(), objects.toString());
		for (ForestCensus.WoodObject o : objects) {
			if (o.species() == Species.OAK) {
				assertEquals(ForestCensus.Kind.SNAG, o.kind());
			} else {
				assertEquals(ForestCensus.Kind.TREE, o.kind());
			}
		}
	}

	private static CensusGrid grid() {
		CensusGrid g = new CensusGrid(MIN, MIN, MAX - MIN + 1, MAX - MIN + 1, 48);
		for (int x = MIN; x <= MAX; x++) {
			for (int z = MIN; z <= MAX; z++) {
				g.setGround(x, z, GROUND, "minecraft:grass_block");
			}
		}
		return g;
	}

	@Test
	void managedStandsKeepAnEighthOfTheDeadTrees() {
		int kept = 0;
		int n = 40_000;
		for (int i = 0; i < n; i++) {
			assertNotNull(DeadwoodPlan.deadTree(SEED, Species.OAK, true, i % 200, i / 200));
			if (DeadwoodPlan.deadTree(SEED, Species.OAK, false, i % 200, i / 200) != null) {
				kept++;
			}
		}
		assertEquals(DeadwoodPlan.MANAGED_KEEP, kept / (double) n, 0.01);
		StandMap natural = StandMap.uniform(AgeClass.MATURE, true);
		assertNull(DeadwoodPlan.request(SEED, Species.OAK, true, natural, 0, GROUND + 1, 0, flat()), "no stumps in a natural stand");
		assertEquals(DeadwoodPlan.Kind.STUMP, DeadwoodPlan.request(SEED, Species.OAK, true, StandMap.uniform(AgeClass.MATURE, false), 0,
				GROUND + 1, 0, flat()).kind());
	}

	@Test
	void speciesDieTheirOwnWay() {
		Map<Species, Map<DeadwoodPlan.Kind, Integer>> counts = new EnumMap<>(Species.class);
		for (Species s : List.of(Species.SPRUCE, Species.OAK, Species.HORNBEAM, Species.BIRCH)) {
			Map<DeadwoodPlan.Kind, Integer> c = new EnumMap<>(DeadwoodPlan.Kind.class);
			for (int i = 0; i < 20_000; i++) {
				c.merge(DeadwoodPlan.deadTree(SEED, s, true, i % 150, i / 150), 1, Integer::sum);
			}
			counts.put(s, c);
		}
		assertTrue(counts.get(Species.SPRUCE).get(DeadwoodPlan.Kind.WINDTHROW) > 3 * counts.get(Species.OAK).get(DeadwoodPlan.Kind.WINDTHROW),
				"spruces are thrown by the wind: " + counts);
		assertTrue(counts.get(Species.OAK).get(DeadwoodPlan.Kind.SNAG) > counts.get(Species.HORNBEAM).get(DeadwoodPlan.Kind.SNAG),
				"oaks stand long as snags: " + counts);
		assertTrue(counts.get(Species.BIRCH).get(DeadwoodPlan.Kind.BROKEN) > counts.get(Species.HORNBEAM).get(DeadwoodPlan.Kind.BROKEN),
				"birches break: " + counts);
	}

	@Test
	void aWindthrowHasItsRootPlateAndPit() {
		for (Species s : List.of(Species.SPRUCE, Species.OAK, Species.SCOTS_PINE)) {
			DeadwoodVoxels v = plan(s, DeadwoodPlan.Kind.WINDTHROW, AgeClass.OLD_GROWTH, true, 8, 8, flat());
			assertTrue(v.direction() >= 0, s + ": lying");
			assertTrue(v.soil().length >= 6, s + ": root plate of " + v.soil().length + " blocks");
			assertTrue(v.pit().length >= 3, s + ": pit of " + v.pit().length + " columns");
			int[] f = TreeVoxels.STEP[v.direction()];
			for (int c : v.soil()) {
				// The plate stands on edge in the plane of the base, across the fall direction.
				assertEquals(0, v.x(c) * f[0] + v.z(c) * f[2], s + ": soil off the plate's plane");
			}
			for (int p : v.pit()) {
				assertTrue(v.x(p) * f[0] + v.z(p) * f[2] < 0, s + ": the pit lies behind the plate");
			}
		}
	}
}
