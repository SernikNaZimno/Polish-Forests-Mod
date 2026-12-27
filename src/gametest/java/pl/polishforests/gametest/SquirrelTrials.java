package pl.polishforests.gametest;

import java.util.ArrayList;
import java.util.HashMap;
import java.util.HashSet;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Set;
import java.util.TreeMap;
import java.util.UUID;
import net.fabricmc.fabric.api.client.gametest.v1.context.ClientGameTestContext;
import net.fabricmc.fabric.api.client.gametest.v1.context.TestSingleplayerContext;
import net.minecraft.core.BlockPos;
import net.minecraft.core.Direction;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.tags.BlockTags;
import net.minecraft.util.Mth;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.EntitySpawnReason;
import net.minecraft.world.level.block.Blocks;
import net.minecraft.world.level.block.LeavesBlock;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.phys.AABB;
import net.minecraft.world.phys.Vec3;
import net.minecraft.world.phys.shapes.CollisionContext;
import net.minecraft.world.phys.shapes.Shapes;
import org.jspecify.annotations.Nullable;
import pl.polishforests.block.ModBlocks;
import pl.polishforests.block.TreeTrunk;
import pl.polishforests.command.FaunaSites;
import pl.polishforests.entity.ModEntities;
import pl.polishforests.entity.base.PolishAnimal;
import pl.polishforests.entity.squirrel.RedSquirrel;
import pl.polishforests.entity.squirrel.SquirrelMind;
import pl.polishforests.entity.squirrel.TreeGeometry;
import pl.polishforests.entity.squirrel.TreeMotion;
import pl.polishforests.entity.squirrel.TreeSpace;
import pl.polishforests.worldgen.habitat.HabitatBiome;

/**
 * The trials of the red squirrel in the fauna game test (step FA5, docs/04-pionowy-wycinek.md "Projekt FA5"), numbers
 * only (G.36).
 *
 * <ol>
 * <li><b>Life in the trees</b> ({@link #life}): in a mixed pine forest found by the search of {@code find biome}
 * ({@link FaunaSites#locate}) near the first place of the world (the place itself when none is found), {@value #LIFE_COUNT}
 * squirrels 4-24 blocks around the invisible player, {@value #LIFE_TICKS} ticks at noon, a sample every
 * {@value #LIFE_SAMPLE} ticks: where they are ({@link #where}: on the ground, on a lying log, on a trunk, in a crown), how
 * many are stuck in blocks ({@link #stuck}), the leaps (over a gap too) and the falls with damage. The share in the trees
 * (trunk and crown) must be above 0, no squirrel stuck and no fall with damage.
 * <li><b>Flight up a tree</b> ({@link #flight}): a squirrel on the ground {@value #FLIGHT_FROM_TRUNK} blocks from a trunk
 * of at least 6 blocks, a visible standing player 5 blocks from it on the other side: within {@value #FLIGHT_TICKS} ticks
 * it must flee and be at least 4 blocks up a trunk; the climb time (ticks from the start of the flight to 4 blocks up) is reported.
 * <li><b>A trunk at a rim</b> ({@link #rim}, step H3 of 1.1, DP-282; only with {@code -PfaunaOnly=squirrel_board}): no
 * descent on the side of a trunk over a deep pit, no fall into it.
 * <li><b>Trunks on a step of the ground</b> ({@link #step}, DP-290; only with {@code -PfaunaOnly=squirrel_board}): the
 * squirrels under it, who cannot take them, do not try them in turn without end.
 * <li><b>A hollow with a mossy edge</b> ({@link #hollow}, DP-293; only with {@code -PfaunaOnly=squirrel_board}): the
 * squirrels in it get out over the moss carpets round it.
 * <li><b>A trunk among stumps</b> ({@link #stumps}, DP-292; only with {@code -PfaunaOnly=squirrel_board}): the squirrels on
 * the stumps come down and take the thin trunk.
 * <li><b>Beside a trunk after a load</b> ({@link #loaded}, DP-291; only with {@code -PfaunaOnly=squirrel_board}): a squirrel
 * the world was saved with on a trunk holds on to it again, it does not stay on the step where the trunk narrows or at the
 * edge of the leaves. The same in the forest round the board: squirrels on its trunks just over such places
 * ({@link #perch}), the world saved and opened again ({@link #reopened}).
 * <li><b>MSPT</b> ({@link #mspt}): 40 squirrels around the player in the trees and on the ground, their server ticks timed:
 * at most {@value FaunaTrials#MSPT_BUDGET} ms per squirrel and tick (report only with {@code -PtimingsReportOnly}).
 * </ol>
 * The census of the places ({@link FaunaCensus}) counts the squirrels of the spawners the same way ({@link #where},
 * {@link #stuck}) and needs at least one in every world.
 */
final class SquirrelTrials {
	static final int LIFE_COUNT = 12;
	static final int LIFE_TICKS = 2400;
	static final int LIFE_SAMPLE = 100;
	static final int FLIGHT_FROM_TRUNK = 2;
	static final int FLIGHT_TICKS = 120;
	private static final boolean REPORT_ONLY = Boolean.getBoolean("polishforests.timings.reportOnly");

	private final ClientGameTestContext context;
	private final FaunaCensus census;

	SquirrelTrials(ClientGameTestContext context, FaunaCensus census) {
		this.context = context;
		this.census = census;
	}

	// ------------------------------------------------------------------ where a squirrel is

	/**
	 * Where a squirrel is: {@code trunk}, {@code crown} (in the tree mode, leaves within a block), {@code log}, {@code leaves}, {@code stranded} (high in a
	 * tree without holding on to it, DP-291: some ticks after a load or a fall at most), {@code ground}.
	 */
	static String where(ServerLevel level, RedSquirrel q) {
		if (q.inTree()) {
			return TreeSpace.inCrown(level, q.position()) ? "crown" : "trunk";
		}
		if (q.onGround() && TreeSpace.stranded(level, q.position(), q.getOnPos())) {
			return "stranded";
		}
		BlockState below = level.getBlockState(BlockPos.containing(q.getX(), q.getY() - 0.2, q.getZ()));
		if (TreeSpace.lying(below)) {
			return "log";
		}
		return below.is(BlockTags.LEAVES) ? "leaves" : "ground";
	}

	/**
	 * Whether a squirrel is stuck in blocks: in the tree mode a collision of a block other than leaves in its hitbox (shrunk
	 * by 0.02 blocks), on the ground any collision (leaves included) or vanilla's "in a wall".
	 */
	static boolean stuck(ServerLevel level, RedSquirrel q) {
		return blocker(level, q) != null;
	}

	/** What a stuck squirrel is stuck in ({@link #stuck}): the block and its position, or null when it is not stuck. */
	static @Nullable String blocker(ServerLevel level, RedSquirrel q) {
		AABB box = q.getBoundingBox().deflate(0.02);
		BlockPos at = TreeSpace.collision(level, box, q.inTree());
		if (at == null && !q.inTree() && q.isInWall()) {
			at = BlockPos.containing(q.getEyePosition());
		}
		return at == null ? null : level.getBlockState(at) + " at " + at.toShortString();
	}

	static void resetCounters() {
		TreeMotion.resetCounters();
		SquirrelMind.resetCounters();
		RedSquirrel.FALL_HURT.reset();
		RedSquirrel.FALLS.clear();
	}

	/** The counters of the movement now, in the order of {@link #counters(long[])}: a trial reports the differences. */
	static long[] mark() {
		return new long[] {TreeMotion.CLIMBS.sum(), TreeMotion.CLIMB_TICKS.sum(), TreeMotion.LEAPS.sum(), TreeMotion.GAP_LEAPS.sum(),
				TreeMotion.LOG_RUNS.sum(), TreeMotion.DROPS.sum(), TreeMotion.JUMPS_DOWN.sum(), TreeMotion.ABORTS.sum(), TreeMotion.GRABS.sum(),
				TreeMotion.RESCUES.sum(), SquirrelMind.FLIGHTS.sum(), SquirrelMind.FLIGHTS_TO_TREE.sum(), SquirrelMind.FLIGHT_CLIMB_TICKS.sum(),
				SquirrelMind.GROUND_FLIGHTS.sum(), RedSquirrel.FALL_HURT.sum(), SquirrelMind.ATTACH_FAILS.sum(), SquirrelMind.TO_TREE_TIMEOUTS.sum()};
	}

	/** Falls with damage since the mark. */
	static long fallsSince(long[] since) {
		return RedSquirrel.FALL_HURT.sum() - since[14];
	}

	/** Step H3 (DP-282): the falls with damage after the first {@code from} of them, each with its place, depth and trunk. */
	static String falls(long from) {
		List<String> all = List.copyOf(RedSquirrel.FALLS);
		return String.join("; ", all.subList((int) Math.min(from, all.size()), all.size()));
	}

	/** The counters of the squirrels' movement since the census of the world began, as one line. */
	static String counters() {
		return counters(new long[17]);
	}

	/** The counters of the squirrels' movement since the mark, as one line. */
	static String counters(long[] since) {
		long[] n = mark();
		for (int i = 0; i < n.length; i++) {
			n[i] -= since[i];
		}
		return String.format(Locale.ROOT, "climbs %d (%d ticks up), leaps %d (over a gap %d), runs onto a log %d, drops %d, jumps down %d,"
				+ " aborted legs %d, trunks taken from the crown %d, rescues from the leaves %d, flights %d (up a tree %d, mean climb %.1f"
				+ " ticks; on the ground %d), runs to a trunk not taken %d (time over %d), falls with damage %d", n[0], n[1], n[2], n[3], n[4],
				n[5], n[6], n[7], n[8], n[9], n[10], n[11], n[11] == 0 ? Double.NaN : n[12] / (double) n[11], n[13], n[15], n[16], n[14])
				+ (n[14] > 0 ? " (" + falls(since[14]) + ")" : "");
	}

	// ------------------------------------------------------------------ life in the trees

	/** Step H2 of track HG (1.1, DP-245): the world seeds whose board of step DR2 ran in this run. */
	private final java.util.Set<Long> boardSeeds = new java.util.HashSet<>();

	/** Every trial of the squirrel at one place of a world (the MSPT scene apart). */
	void all(TestSingleplayerContext sp, String label, int x, int z) {
		int[] at = mixedPine(sp, x, z);
		life(sp, label, at[0], at[1]);
		flight(sp, label, at[0], at[1]);
		// Step DR2 (R-M3-13): the new trees of the step, the slender aspen and the sessile oak, on a cleared board. Step H2 of
		// track HG (1.1, DP-245): once per world seed of a run (the four "Poland" worlds share the seed of the slice: the same
		// planner with the same seed, a cleared board, the same trial; the vanilla world has its own seed).
		long seed = sp.getServer().computeOnServer(s -> s.overworld().getSeed());
		if (boardSeeds.add(seed)) {
			board(sp, label, at[0], at[1]);
		} else {
			census.line("%s squirrels: the board of step DR2 already ran with seed %d in this run (DP-245)", label, seed);
		}
	}

	/** The nearest mixed pine forest to the place (the search of find biome), or the place itself. */
	private int[] mixedPine(TestSingleplayerContext sp, int x, int z) {
		double[] at = sp.getServer().computeOnServer(s -> FaunaSites.locate(s.overworld(), HabitatBiome.MIXED_PINE_FOREST, x, z));
		if (at == null) {
			census.line("squirrels: no mixed pine forest found near %d %d, trials at the place", x, z);
			return new int[] {x, z};
		}
		return new int[] {(int) Math.floor(at[0]), (int) Math.floor(at[1])};
	}

	/** Places up to n squirrels 4-24 blocks around the player on valid places of the spawners. */
	static List<RedSquirrel> place(TestSingleplayerContext sp, int n) {
		return sp.getServer().computeOnServer(s -> {
			ServerLevel level = s.overworld();
			ServerPlayer p = level.players().getFirst();
			List<RedSquirrel> out = new ArrayList<>();
			for (int i = 0; i < n; i++) {
				double angle = Math.PI * 2 * i / n;
				double d = 4 + 20.0 * ((i * 7) % n) / n;
				Vec3 at = FaunaCensus.trialSpot(level, ModEntities.redSquirrel(), p.getBlockX() + (int) Math.round(Math.cos(angle) * d),
						p.getBlockZ() + (int) Math.round(Math.sin(angle) * d));
				RedSquirrel q = ModEntities.redSquirrel().create(level, EntitySpawnReason.COMMAND);
				q.snapTo(at.x, at.y, at.z, level.getRandom().nextFloat() * 360, 0);
				q.finalizeSpawn(level, level.getCurrentDifficultyAt(q.blockPosition()), EntitySpawnReason.COMMAND, null);
				level.addFreshEntity(q);
				out.add(q);
			}
			return out;
		});
	}

	void life(TestSingleplayerContext sp, String label, int x, int z) {
		FaunaCensus.teleport(sp, x, z);
		context.waitTicks(200);
		long[] since = sp.getServer().computeOnServer(s -> mark());
		List<RedSquirrel> squirrels = place(sp, LIFE_COUNT);
		watch(sp, label + " squirrels in a mixed pine forest at " + x + " " + z, label, squirrels, since);
	}

	/**
	 * Watches squirrels for {@value #LIFE_TICKS} ticks: where they are every {@value #LIFE_SAMPLE} ticks, whether one is
	 * stuck in blocks or fell with damage (fails), and at least one sample on a trunk or in a crown; then removes them.
	 */
	private void watch(TestSingleplayerContext sp, String title, String label, List<RedSquirrel> squirrels, long[] since) {
		watch(sp, title, label, squirrels, since, () -> { });
	}

	/** {@link #watch} with a hook after each sample (on the client thread). */
	private void watch(TestSingleplayerContext sp, String title, String label, List<RedSquirrel> squirrels, long[] since,
			Runnable sample) {
		Map<String, Integer> where = new TreeMap<>();
		int samples = 0;
		List<String> stuck = new ArrayList<>();
		for (int t = 0; t < LIFE_TICKS; t += LIFE_SAMPLE) {
			context.waitTicks(LIFE_SAMPLE);
			sp.getServer().runOnServer(s -> {
				ServerLevel level = s.overworld();
				for (RedSquirrel q : squirrels) {
					if (!q.isAlive()) {
						continue;
					}
					where.merge(where(level, q), 1, Integer::sum);
					String in = blocker(level, q);
					if (in != null) {
						stuck.add(String.format(Locale.ROOT, "at %.2f %.2f %.2f (%s, %s) in %s", q.getX(), q.getY(), q.getZ(), q.motionKind(),
								where(level, q), in));
					}
				}
			});
			samples++;
			sample.run();
		}
		int all = where.values().stream().mapToInt(Integer::intValue).sum();
		int inTrees = where.getOrDefault("trunk", 0) + where.getOrDefault("crown", 0);
		long alive = sp.getServer().computeOnServer(s -> squirrels.stream().filter(Entity::isAlive).count());
		census.line("%s: %d placed (%d alive after %d ticks), %d samples: %s; in the trees %.1f%%"
				+ " (trunk %.1f%%, crown %.1f%%); stuck %d; %s", title, squirrels.size(), alive, LIFE_TICKS, samples, where,
				100.0 * inTrees / Math.max(1, all), 100.0 * where.getOrDefault("trunk", 0) / Math.max(1, all),
				100.0 * where.getOrDefault("crown", 0) / Math.max(1, all), stuck.size(), counters(since));
		if (inTrees == 0) {
			census.fail("%s: no squirrel on a trunk or in a crown in %d samples", label, samples);
		}
		if (!stuck.isEmpty()) {
			census.fail("%s: squirrels stuck in blocks %d times: %s", label, stuck.size(), String.join("; ", stuck.subList(0,
					Math.min(5, stuck.size()))));
		}
		long hurt = fallsSince(since);
		if (hurt > 0) {
			census.fail("%s: %d falls of squirrels with damage: %s", label, hurt, falls(since[14]));
		}
		sp.getServer().runOnServer(s -> squirrels.forEach(Entity::discard));
	}

	// ------------------------------------------------------------------ the board of the trees of step DR2

	/** Step DR2: the trees of the board, their place from its center (x, z) and species. */
	private static final int[][] BOARD_TREES = {{0, 0}, {9, 3}, {-8, 5}, {3, -9}, {-6, -7}, {10, -6}, {-10, -2}};
	private static final int BOARD_HALF = 16;
	private static final int BOARD_CLEAR = 44;

	/**
	 * Step DR2 of docs/05-m3-drzewa.md (R-M3-13: the squirrel on the new shapes): a cleared board of grass at the place
	 * with five mature aspens (the slender stem, a high crown of few ascending branches) and two sessile oaks of the
	 * planner, {@value #LIFE_COUNT} squirrels among them, watched as in {@link #life}: none stuck, none hurt by a fall,
	 * some in the trees, and at least one sample on an aspen.
	 */
	void board(TestSingleplayerContext sp, String label, int x, int z) {
		int y = sp.getServer().computeOnServer(s -> {
			ServerLevel level = s.overworld();
			for (int cx = (x - BOARD_HALF) >> 4; cx <= (x + BOARD_HALF) >> 4; cx++) {
				for (int cz = (z - BOARD_HALF) >> 4; cz <= (z + BOARD_HALF) >> 4; cz++) {
					level.getChunk(cx, cz);
				}
			}
			// Step H3: the ground, not the top of a trunk in the column (the board would float in the crowns of the forest)
			int top = BoarTrials.groundY(level, x, z);
			BlockPos.MutableBlockPos p = new BlockPos.MutableBlockPos();
			for (int dx = -BOARD_HALF; dx <= BOARD_HALF; dx++) {
				for (int dz = -BOARD_HALF; dz <= BOARD_HALF; dz++) {
					for (int dy = -4; dy < BOARD_CLEAR; dy++) {
						net.minecraft.world.level.block.state.BlockState b = dy >= 0 ? net.minecraft.world.level.block.Blocks.AIR.defaultBlockState()
								: dy == -1 ? net.minecraft.world.level.block.Blocks.GRASS_BLOCK.defaultBlockState()
								: net.minecraft.world.level.block.Blocks.DIRT.defaultBlockState();
						level.setBlock(p.set(x + dx, top + dy, z + dz), b, 2);
					}
				}
			}
			for (int i = 0; i < BOARD_TREES.length; i++) {
				pl.polishforests.worldgen.habitat.Species species = i < 5 ? pl.polishforests.worldgen.habitat.Species.ASPEN
						: pl.polishforests.worldgen.habitat.Species.SESSILE_OAK;
				pl.polishforests.worldgen.tree.TreeVoxels v = pl.polishforests.worldgen.tree.TreeShapePlan.plan(
						new pl.polishforests.worldgen.tree.TreeRequest(species, pl.polishforests.worldgen.tree.CrownLayer.CANOPY,
								pl.polishforests.worldgen.tree.AgeClass.MATURE, level.getSeed(), x + BOARD_TREES[i][0], top,
								z + BOARD_TREES[i][1]));
				pl.polishforests.worldgen.feature.ProceduralTreeFeature.write(level, v, species,
						pl.polishforests.worldgen.tree.CrownLayer.CANOPY, pl.polishforests.worldgen.tree.AgeClass.MATURE);
			}
			return top;
		});
		sp.getServer().runCommand(String.format(Locale.ROOT, "tp @a %.2f %d %.2f", x + 0.5, y, z + BOARD_HALF - 2.5));
		context.waitTicks(100);
		long[] since = sp.getServer().computeOnServer(s -> mark());
		List<RedSquirrel> squirrels = sp.getServer().computeOnServer(s -> {
			ServerLevel level = s.overworld();
			List<RedSquirrel> out = new ArrayList<>();
			for (int i = 0; i < LIFE_COUNT; i++) {
				int[] t = BOARD_TREES[i % BOARD_TREES.length];
				RedSquirrel q = ModEntities.redSquirrel().create(level, EntitySpawnReason.COMMAND);
				q.snapTo(x + t[0] + (i < BOARD_TREES.length ? 4.5 : -3.5), y, z + t[1] + 0.5, level.getRandom().nextFloat() * 360, 0);
				q.finalizeSpawn(level, level.getCurrentDifficultyAt(q.blockPosition()), EntitySpawnReason.COMMAND, null);
				level.addFreshEntity(q);
				out.add(q);
			}
			return out;
		});
		// Samples on an aspen trunk: a squirrel in the tree mode within a block of the stem of one of the five aspens.
		int[] onAspen = {0};
		Runnable count = () -> sp.getServer().runOnServer(s -> {
			for (RedSquirrel q : squirrels) {
				if (q.isAlive() && q.inTree()) {
					for (int i = 0; i < 5; i++) {
						if (Math.abs(q.getX() - (x + BOARD_TREES[i][0] + 0.5)) <= 1.5 && Math.abs(q.getZ() - (z + BOARD_TREES[i][1] + 0.5)) <= 1.5) {
							onAspen[0]++;
							break;
						}
					}
				}
			}
		});
		watch(sp, label + " squirrels on the board of 5 aspens and 2 sessile oaks at " + x + " " + y + " " + z + " (step DR2)", label, squirrels,
				since, count);
		census.line("%s squirrels on the board of step DR2: %d samples on an aspen stem", label, onAspen[0]);
		if (onAspen[0] == 0) {
			census.fail("%s: no squirrel on the stem of an aspen of the board of step DR2", label);
		}
	}

	/**
	 * Step H3 (DP-238): the board, the trunk at a rim, the trunks on a step of the ground (DP-290), the hollow with a mossy edge
	 * (DP-293), the trunk among stumps (DP-292) and the squirrels beside a trunk after a load (DP-291) alone, at the mixed pine
	 * forest nearest to the place. Returns the center of the board.
	 */
	int[] boardOnly(TestSingleplayerContext sp, String label, int x, int z) {
		int[] at = mixedPine(sp, x, z);
		FaunaCensus.teleport(sp, at[0], at[1]);
		context.waitTicks(200);
		board(sp, label, at[0], at[1]);
		rim(sp, label, at[0], at[1]);
		step(sp, label, at[0], at[1]);
		hollow(sp, label, at[0], at[1]);
		stumps(sp, label, at[0], at[1]);
		loaded(sp, label, at[0], at[1]);
		return at;
	}

	/** Step H3: the trunk at the rim of a pit: its place from the center of the board, its height, the depth of the pit. */
	private static final int RIM_AT = 12;
	private static final int RIM_TRUNK = 12;
	private static final int RIM_PIT = 50;
	private static final int RIM_COUNT = 6;
	private static final int RIM_TICKS = 400;

	/**
	 * Step H3 of track HG (1.1, DP-282): a trunk at the rim of a pit deeper than a harmless fall, dug into the board of
	 * {@link #board} on the east side of a trunk of vanilla logs. Squirrels hold on to the trunk over the pit and are told
	 * to go down on that side: the descent must be refused there. Then their mind has them for {@value #RIM_TICKS} ticks:
	 * none may fall with damage and none may end in the pit.
	 */
	void rim(TestSingleplayerContext sp, String label, int x, int z) {
		int tx = x + RIM_AT;
		int tz = z + RIM_AT;
		long[] since = sp.getServer().computeOnServer(s -> mark());
		int[] base = {0};
		List<RedSquirrel> squirrels = sp.getServer().computeOnServer(s -> {
			ServerLevel level = s.overworld();
			int y0 = BoarTrials.groundY(level, tx, tz);
			base[0] = y0;
			BlockPos.MutableBlockPos p = new BlockPos.MutableBlockPos();
			// the pit, 3 x 3 columns right beside the trunk, in a shell of stone (no water or cave opens into it)
			for (int dx = 0; dx <= 4; dx++) {
				for (int dz = -2; dz <= 2; dz++) {
					boolean pit = dx >= 1 && dx <= 3 && Math.abs(dz) <= 1;
					for (int y = y0 - RIM_PIT - 1; y < y0; y++) {
						level.setBlock(p.set(tx + dx, y, tz + dz), (pit && y >= y0 - RIM_PIT ? net.minecraft.world.level.block.Blocks.AIR
								: net.minecraft.world.level.block.Blocks.STONE).defaultBlockState(), 2);
					}
				}
			}
			// air around the trunk (a crown of the board may reach here), then the trunk
			for (int dx = -2; dx <= 4; dx++) {
				for (int dz = -2; dz <= 2; dz++) {
					for (int y = y0; y < y0 + RIM_TRUNK + 3; y++) {
						level.setBlock(p.set(tx + dx, y, tz + dz), net.minecraft.world.level.block.Blocks.AIR.defaultBlockState(), 2);
					}
				}
			}
			for (int y = y0; y < y0 + RIM_TRUNK; y++) {
				level.setBlock(p.set(tx, y, tz), net.minecraft.world.level.block.Blocks.OAK_LOG.defaultBlockState(), 2);
			}
			TreeSpace.Trunk trunk = TreeSpace.trunkAt(level, new BlockPos(tx, y0, tz));
			List<RedSquirrel> out = new ArrayList<>();
			for (int i = 0; i < RIM_COUNT; i++) {
				RedSquirrel q = ModEntities.redSquirrel().create(level, EntitySpawnReason.COMMAND);
				q.snapTo(tx + 1.5, y0 + 1 + i, tz + 0.5, 0, 0);
				level.addFreshEntity(q);
				if (trunk == null || !q.motion().attach(trunk, net.minecraft.core.Direction.EAST)) {
					q.discard();
					continue;
				}
				out.add(q);
			}
			return out;
		});
		int[] told = {0};
		int[] taken = {0};
		java.util.Set<RedSquirrel> done = new java.util.HashSet<>();
		double[] lowest = {Double.MAX_VALUE};
		for (int t = 0; t < RIM_TICKS; t++) {
			context.waitTicks(1);
			sp.getServer().runOnServer(s -> {
				for (RedSquirrel q : squirrels) {
					lowest[0] = Math.min(lowest[0], q.getY());
					TreeMotion m = q.motion();
					if (!done.contains(q) && m.active() && !m.busy() && m.side() == net.minecraft.core.Direction.EAST) {
						done.add(q);
						told[0]++;
						taken[0] += m.descend(TreeMotion.CLIMB_SPEED) ? 1 : 0;
					}
				}
			});
		}
		String end = sp.getServer().computeOnServer(s -> {
			Map<String, Integer> where = new TreeMap<>();
			squirrels.forEach(q -> where.merge(q.isAlive() ? where(s.overworld(), q) : "dead", 1, Integer::sum));
			return where.toString();
		});
		census.line("%s squirrels at the rim of a pit of %d blocks at %d %d %d: %d on the trunk over the pit, told to go down %d, went %d,"
				+ " lowest %.1f blocks from the rim in %d ticks, at the end %s; %s", label, RIM_PIT, tx, base[0], tz, squirrels.size(), told[0],
				taken[0], lowest[0] - base[0], RIM_TICKS, end, counters(since));
		if (told[0] == 0) {
			census.fail("%s squirrels at the rim: no squirrel could be told to go down over the pit", label);
		}
		if (taken[0] > 0 || lowest[0] < base[0] - RedSquirrel.SAFE_FALL || fallsSince(since) > 0) {
			census.fail("%s squirrels at the rim: %d went down over the pit, lowest %.1f blocks from the rim, falls with damage %d: %s", label,
					taken[0], lowest[0] - base[0], fallsSince(since), falls(since[14]));
		}
		sp.getServer().runOnServer(s -> squirrels.forEach(Entity::discard));
	}

	/** DP-290: the step of the ground: its place from the center of the board, its height and its two trunks. */
	private static final int STEP_X = -12;
	private static final int STEP_Z = 11;
	private static final int STEP_HEIGHT = 2;
	private static final int STEP_TRUNK = 8;
	private static final int STEP_COUNT = 6;
	private static final int STEP_TICKS = 800;
	/** Tries a squirrel may make: each of the two trunks once in the 200 ticks it leaves a refused trunk out. */
	private static final int STEP_TRIES = 2 * (STEP_TICKS / 200 + 1);

	/**
	 * DP-290 (1.1, the control census of rc.2): two trunks at the edge of a step of the ground {@value #STEP_HEIGHT} blocks
	 * high, too high to jump, and {@value #STEP_COUNT} squirrels at its foot at night, when they want to rest up a tree. The
	 * trunks are within their reach, but the places at the bark are in the ground of the step: every try fails. With only the
	 * last refused trunk remembered they tried the two in turn, every 10 ticks; now each trunk is left out for a while, and
	 * a squirrel with no trunk to choose feeds on the ground and moves on.
	 */
	void step(TestSingleplayerContext sp, String label, int x, int z) {
		int sx = x + STEP_X;
		int sz = z + STEP_Z;
		SeasonDates.setTimeOfDay(sp, 18_000, label);
		long[] since = sp.getServer().computeOnServer(s -> mark());
		int[] ground = {0};
		List<RedSquirrel> squirrels = sp.getServer().computeOnServer(s -> {
			ServerLevel level = s.overworld();
			int y0 = BoarTrials.groundY(level, sx, sz);
			ground[0] = y0;
			BlockPos.MutableBlockPos p = new BlockPos.MutableBlockPos();
			for (int dx = -4; dx <= 4; dx++) {
				for (int dz = -5; dz <= 5; dz++) {
					boolean high = Math.abs(dx) <= 2 && dz >= 0 && dz <= 3;
					for (int dy = 0; dy < STEP_HEIGHT + STEP_TRUNK + 3; dy++) {
						level.setBlock(p.set(sx + dx, y0 + dy, sz + dz), (high && dy < STEP_HEIGHT ? net.minecraft.world.level.block.Blocks.GRASS_BLOCK
								: net.minecraft.world.level.block.Blocks.AIR).defaultBlockState(), 2);
					}
				}
			}
			for (int dx = -1; dx <= 1; dx += 2) {
				for (int dy = 0; dy < STEP_TRUNK; dy++) {
					level.setBlock(p.set(sx + dx, y0 + STEP_HEIGHT + dy, sz), pl.polishforests.block.ModBlocks.trunk(pl.polishforests.block.TreeTrunk.OAK)
							.state(5, net.minecraft.core.Direction.DOWN), 2);
				}
			}
			List<RedSquirrel> out = new ArrayList<>();
			for (int i = 0; i < STEP_COUNT; i++) {
				RedSquirrel q = ModEntities.redSquirrel().create(level, EntitySpawnReason.COMMAND);
				q.snapTo(sx - 0.5 + i % 3, y0, sz - 0.5 - i / 3, 0, 0);
				q.finalizeSpawn(level, level.getCurrentDifficultyAt(q.blockPosition()), EntitySpawnReason.COMMAND, null);
				level.addFreshEntity(q);
				out.add(q);
			}
			return out;
		});
		context.waitTicks(STEP_TICKS);
		String end = sp.getServer().computeOnServer(s -> {
			Map<String, Integer> where = new TreeMap<>();
			squirrels.forEach(q -> where.merge(q.isAlive() ? where(s.overworld(), q) : "dead", 1, Integer::sum));
			return where.toString();
		});
		long tried = sp.getServer().computeOnServer(s -> SquirrelMind.ATTACH_FAILS.sum() - since[15]);
		int most = STEP_COUNT * STEP_TRIES;
		census.line("%s squirrels under a step of %d blocks with two trunks on it at %d %d %d: %d for %d ticks at night, tried a trunk in vain %d"
				+ " times (at most %d), at the end %s; %s", label, STEP_HEIGHT, sx, ground[0], sz, squirrels.size(), STEP_TICKS, tried, most, end,
				counters(since));
		if (tried == 0) {
			census.fail("%s squirrels under a step: none tried a trunk on the step in vain, the trial shows nothing", label);
		} else if (tried > most) {
			census.fail("%s squirrels under a step: they tried the trunks on the step in vain %d times, at most %d expected (DP-290)", label, tried,
					most);
		}
		sp.getServer().runOnServer(s -> squirrels.forEach(Entity::discard));
		SeasonDates.setTimeOfDay(sp, 6_000, label);
	}

	/** DP-293: the hollow, in the place of {@link #step}: its half width, how far the thin trunk stands from its middle, the trunk's height. */
	private static final int HOLLOW_HALF = 2;
	private static final int HOLLOW_TO_TRUNK = 6;
	private static final int HOLLOW_TRUNK = 16;
	private static final int HOLLOW_TICKS = 400;

	/**
	 * DP-293 (1.1, the census after the fix of DP-292): a hollow of the ground one block deep, moss carpets on the ground all
	 * round it, and four squirrels in it at night, when they want to rest up a tree. Every way to a trunk leads over the edge,
	 * which is 1/16 block higher than a block there. With a step height of one block they stood below it for minutes; within
	 * {@value #HOLLOW_TICKS} ticks every squirrel must be out of the hollow or up a trunk.
	 */
	void hollow(TestSingleplayerContext sp, String label, int x, int z) {
		int hx = x + STEP_X;
		int hz = z + STEP_Z;
		SeasonDates.setTimeOfDay(sp, 18_000, label);
		long[] since = sp.getServer().computeOnServer(s -> mark());
		int[] ground = {0};
		List<RedSquirrel> squirrels = sp.getServer().computeOnServer(s -> {
			ServerLevel level = s.overworld();
			int y0 = BoarTrials.groundY(level, hx, hz - 5);
			ground[0] = y0;
			BlockPos.MutableBlockPos p = new BlockPos.MutableBlockPos();
			for (int dx = -4; dx <= 4; dx++) {
				for (int dz = -5; dz <= 5; dz++) {
					int out = Math.max(Math.abs(dx), Math.abs(dz)) - HOLLOW_HALF;
					for (int dy = STEP_HEIGHT + STEP_TRUNK + 3; dy >= 0; dy--) {
						level.setBlock(p.set(hx + dx, y0 + dy, hz + dz), Blocks.AIR.defaultBlockState(), 2);
					}
					level.setBlock(p.set(hx + dx, y0 - 2, hz + dz), (out <= 0 ? Blocks.GRASS_BLOCK : Blocks.DIRT).defaultBlockState(), 2);
					level.setBlock(p.set(hx + dx, y0 - 1, hz + dz), (out <= 0 ? Blocks.AIR : Blocks.GRASS_BLOCK).defaultBlockState(), 2);
					if (out == 1) {
						level.setBlock(p.set(hx + dx, y0, hz + dz), ModBlocks.forestMossCarpet().defaultBlockState(), 2);
					}
				}
			}
			for (int dy = 0; dy < HOLLOW_TRUNK; dy++) {
				level.setBlock(p.set(hx + HOLLOW_TO_TRUNK, y0 + dy, hz), ModBlocks.trunk(TreeTrunk.OAK).state(4, Direction.DOWN), 2);
			}
			List<RedSquirrel> out = new ArrayList<>();
			for (Direction side : Direction.Plane.HORIZONTAL) {
				RedSquirrel q = ModEntities.redSquirrel().create(level, EntitySpawnReason.COMMAND);
				q.snapTo(hx + 0.5 + 1.5 * side.getStepX(), y0 - 1, hz + 0.5 + 1.5 * side.getStepZ(), 0, 0);
				q.finalizeSpawn(level, level.getCurrentDifficultyAt(q.blockPosition()), EntitySpawnReason.COMMAND, null);
				level.addFreshEntity(q);
				out.add(q);
			}
			return out;
		});
		int[] left = new int[squirrels.size()];
		for (int t = 1; t <= HOLLOW_TICKS; t++) {
			int now = t;
			context.waitTicks(1);
			sp.getServer().runOnServer(s -> {
				for (int i = 0; i < left.length; i++) {
					RedSquirrel q = squirrels.get(i);
					left[i] = left[i] == 0 && (q.inTree() || q.onGround() && q.getY() >= ground[0]) ? now : left[i];
				}
			});
		}
		List<String> end = sp.getServer().computeOnServer(s -> {
			List<String> out = new ArrayList<>();
			for (int i = 0; i < left.length; i++) {
				RedSquirrel q = squirrels.get(i);
				out.add(left[i] > 0 ? "out after " + left[i] + " ticks" : String.format(Locale.ROOT, "in the hollow, at %.2f %.2f from its middle, %s",
						q.getX() - hx - 0.5, q.getZ() - hz - 0.5, q.mind().describe()));
			}
			return out;
		});
		long all = java.util.Arrays.stream(left).filter(t -> t > 0).count();
		census.line("%s squirrels in a hollow one block deep with a mossy edge at %d %d %d: %d of %d got out within %d ticks at night: %s; %s", label, hx,
				ground[0], hz, all, left.length, HOLLOW_TICKS, end, counters(since));
		if (all < left.length) {
			census.fail("%s squirrels in a hollow: only %d of %d got out over the mossy edge (DP-293)", label, all, left.length);
		}
		sp.getServer().runOnServer(s -> squirrels.forEach(Entity::discard));
		SeasonDates.setTimeOfDay(sp, 6_000, label);
	}

	/** DP-292: the thin trunk among stumps: its place from the center of the board, its height, the way to a stump. */
	private static final int STUMPS_X = 10;
	private static final int STUMPS_Z = 11;
	private static final int STUMPS_TRUNK = 16;
	private static final int STUMPS_AWAY = 3;
	private static final int STUMPS_TICKS = 400;

	/**
	 * DP-292 (1.1): a thin trunk with a stump on every side, just out of reach, and a squirrel on each stump at night, when it
	 * wants to rest up a tree. It walked to the point at the bark, which lies in the trunk's own block, and the navigation
	 * moves such a target up to the top of the tree: no place was nearer to that than the stump, so it stayed there for
	 * minutes. Now it walks to the cell beside the trunk ({@link TreeSpace#footing}): within {@value #STUMPS_TICKS} ticks
	 * every squirrel must take a trunk.
	 */
	void stumps(TestSingleplayerContext sp, String label, int x, int z) {
		int tx = x + STUMPS_X;
		int tz = z + STUMPS_Z;
		SeasonDates.setTimeOfDay(sp, 18_000, label);
		long[] since = sp.getServer().computeOnServer(s -> mark());
		int[] ground = {0};
		List<RedSquirrel> squirrels = sp.getServer().computeOnServer(s -> {
			ServerLevel level = s.overworld();
			int y0 = BoarTrials.groundY(level, tx, tz);
			ground[0] = y0;
			BlockPos.MutableBlockPos p = new BlockPos.MutableBlockPos();
			for (int dx = -STUMPS_AWAY - 1; dx <= STUMPS_AWAY + 1; dx++) {
				for (int dz = -STUMPS_AWAY - 1; dz <= STUMPS_AWAY + 1; dz++) {
					for (int dy = 0; dy < STUMPS_TRUNK + 3; dy++) {
						level.setBlock(p.set(tx + dx, y0 + dy, tz + dz), Blocks.AIR.defaultBlockState(), 2);
					}
				}
			}
			for (int dy = 0; dy < STUMPS_TRUNK; dy++) {
				level.setBlock(p.set(tx, y0 + dy, tz), ModBlocks.trunk(TreeTrunk.OAK).state(4, Direction.DOWN), 2);
			}
			List<RedSquirrel> out = new ArrayList<>();
			for (Direction side : Direction.Plane.HORIZONTAL) {
				p.set(tx, y0, tz).move(side, STUMPS_AWAY);
				BlockState stump = ModBlocks.trunk(TreeTrunk.OAK).state(3, Direction.DOWN);
				level.setBlock(p, stump, 2);
				double top = stump.getCollisionShape(level, p, CollisionContext.empty()).max(Direction.Axis.Y);
				RedSquirrel q = ModEntities.redSquirrel().create(level, EntitySpawnReason.COMMAND);
				q.snapTo(p.getX() + 0.5, y0 + top, p.getZ() + 0.5, 0, 0);
				q.finalizeSpawn(level, level.getCurrentDifficultyAt(q.blockPosition()), EntitySpawnReason.COMMAND, null);
				level.addFreshEntity(q);
				out.add(q);
			}
			return out;
		});
		int[] taken = new int[squirrels.size()];
		for (int t = 1; t <= STUMPS_TICKS; t++) {
			int now = t;
			context.waitTicks(1);
			sp.getServer().runOnServer(s -> {
				for (int i = 0; i < taken.length; i++) {
					taken[i] = taken[i] == 0 && squirrels.get(i).inTree() ? now : taken[i];
				}
			});
		}
		List<String> end = sp.getServer().computeOnServer(s -> {
			List<String> out = new ArrayList<>();
			for (int i = 0; i < taken.length; i++) {
				RedSquirrel q = squirrels.get(i);
				out.add(taken[i] > 0 ? "on a trunk after " + taken[i] + " ticks" : String.format(Locale.ROOT, "not on a trunk, now %.1f blocks"
						+ " from it at %.2f over the ground, %s", TreeGeometry.horizontal(q.position(), new Vec3(tx + 0.5, 0, tz + 0.5)),
						q.getY() - ground[0], q.mind().describe()));
			}
			return out;
		});
		long all = java.util.Arrays.stream(taken).filter(t -> t > 0).count();
		census.line("%s squirrels on stumps %d blocks from a thin trunk at %d %d %d: %d of %d took a trunk within %d ticks at night: %s; %s", label,
				STUMPS_AWAY, tx, ground[0], tz, all, taken.length, STUMPS_TICKS, end, counters(since));
		if (all < taken.length) {
			census.fail("%s squirrels on stumps: only %d of %d took a trunk, the others stay where they are (DP-292)", label, all, taken.length);
		}
		sp.getServer().runOnServer(s -> squirrels.forEach(Entity::discard));
		SeasonDates.setTimeOfDay(sp, 6_000, label);
	}

	/** DP-291: the trunks of {@link #loaded}: their places from the center of the board (the second at -x), their blocks, those under the step. */
	private static final int LOADED_X = -13;
	private static final int LOADED_Z = -13;
	private static final int LOADED_TRUNK = 14;
	private static final int LOADED_WIDE = 7;
	private static final int LOADED_TICKS = 100;

	/**
	 * DP-291 (1.1): squirrels as a loaded world has them. The tree mode is not saved, so a squirrel saved on a trunk is beside
	 * it on the ground mode and falls: after 1.5 blocks it catches the trunk ({@link TreeMotion#tryCatch}), but when something
	 * stopped it sooner, it stood there for good, high over the ground and in reach of no trunk's foot. Two trunks: one that
	 * narrows by 1 px under the squirrels (a step 1/16 block wide), one of an even thickness with leaves beside it, whose
	 * edge their hitbox meets. Each has a squirrel on two opposite sides (squirrels on neighboring sides touch and push one
	 * another off the step). Within {@value #LOADED_TICKS} ticks all must hold on to their trunk.
	 */
	void loaded(TestSingleplayerContext sp, String label, int x, int z) {
		int tz = z + LOADED_Z;
		List<String> starts = new ArrayList<>();
		List<RedSquirrel> squirrels = sp.getServer().computeOnServer(s -> {
			ServerLevel level = s.overworld();
			BlockPos.MutableBlockPos p = new BlockPos.MutableBlockPos();
			List<RedSquirrel> out = new ArrayList<>();
			for (boolean step : new boolean[] {true, false}) {
				int tx = x + (step ? LOADED_X : -LOADED_X);
				int y0 = BoarTrials.groundY(level, tx, tz);
				for (int dx = -3; dx <= 3; dx++) {
					for (int dz = -3; dz <= 3; dz++) {
						for (int dy = 0; dy < LOADED_TRUNK + 3; dy++) {
							level.setBlock(p.set(tx + dx, y0 + dy, tz + dz), Blocks.AIR.defaultBlockState(), 2);
						}
					}
				}
				for (int dy = 0; dy < LOADED_TRUNK; dy++) {
					level.setBlock(p.set(tx, y0 + dy, tz), ModBlocks.trunk(TreeTrunk.OAK).state(step && dy < LOADED_WIDE ? 3 : 2, Direction.DOWN), 2);
				}
				for (Direction side : new Direction[] {Direction.EAST, Direction.WEST}) {
					if (!step) {
						level.setBlock(p.set(tx, y0 + LOADED_WIDE - 1, tz).move(side), Blocks.OAK_LEAVES.defaultBlockState()
								.setValue(LeavesBlock.PERSISTENT, true), 2);
					}
					RedSquirrel q = ModEntities.redSquirrel().create(level, EntitySpawnReason.COMMAND);
					double[] at = TreeGeometry.clingXZ(tx, tz, side, TreeGeometry.trunkHalf(2));
					q.snapTo(at[0], y0 + LOADED_WIDE + 0.5, at[1], 0, 0);
					level.addFreshEntity(q);
					out.add(q);
					starts.add((step ? "over the step" : "over the edge of leaves") + " " + side + " at " + tx + " " + y0 + " " + tz);
				}
				strandedPlaces(level, label, tx, y0, tz, step);
			}
			return out;
		});
		int[] held = new int[squirrels.size()];
		for (int t = 1; t <= LOADED_TICKS; t++) {
			int now = t;
			context.waitTicks(1);
			sp.getServer().runOnServer(s -> {
				for (int i = 0; i < held.length; i++) {
					held[i] = held[i] == 0 && squirrels.get(i).inTree() ? now : held[i];
				}
			});
		}
		List<String> end = sp.getServer().computeOnServer(s -> {
			List<String> out = new ArrayList<>();
			for (int i = 0; i < held.length; i++) {
				RedSquirrel q = squirrels.get(i);
				out.add(starts.get(i) + ": " + (held[i] > 0 ? "on the trunk after " + held[i] + " ticks" : String.format(Locale.ROOT,
						"not on the trunk, %.2f blocks over the ground, %s", q.getY() - BoarTrials.groundY(s.overworld(), q.getBlockX(), q.getBlockZ()),
						q.mind().describe())));
			}
			return out;
		});
		long all = java.util.Arrays.stream(held).filter(t -> t > 0).count();
		census.line("%s squirrels beside a trunk after a load: %d started %.1f blocks up, %d held on to it within %d ticks: %s", label, held.length,
				LOADED_WIDE + 0.5, all, LOADED_TICKS, end);
		if (all < held.length) {
			census.fail("%s squirrels beside a trunk after a load: only %d of %d hold on to it, the others stay high over the ground (DP-291)", label,
					all, held.length);
		}
		sp.getServer().runOnServer(s -> squirrels.forEach(Entity::discard));
	}

	/** DP-291: what {@link TreeSpace#stranded} says of the places at a trunk of {@link #loaded} and of two lying logs put beside it. */
	private void strandedPlaces(ServerLevel level, String label, int tx, int y0, int tz, boolean step) {
		int on = y0 + LOADED_WIDE - 1;
		double[] bark = TreeGeometry.clingXZ(tx, tz, Direction.EAST, TreeGeometry.trunkHalf(2));
		BlockState log = Blocks.OAK_LOG.defaultBlockState().setValue(net.minecraft.world.level.block.RotatedPillarBlock.AXIS, Direction.Axis.X);
		level.setBlock(new BlockPos(tx + 2, y0, tz + 2), log, 2);
		level.setBlock(new BlockPos(tx + 2, y0 + 4, tz - 2), log, 2);
		Map<String, Boolean> right = new TreeMap<>();
		if (step) {
			right.put("on the step of the trunk", TreeSpace.stranded(level, new Vec3(bark[0], on + 1, bark[1]), new BlockPos(tx, on, tz)));
			right.put("on a step 2 blocks over the ground", !TreeSpace.stranded(level, new Vec3(bark[0], y0 + 2, bark[1]), new BlockPos(tx, y0 + 1, tz)));
		} else {
			right.put("at the edge of leaves", TreeSpace.stranded(level, new Vec3(bark[0], on + 1, bark[1]), new BlockPos(tx + 1, on, tz)));
			right.put("on top of leaves", !TreeSpace.stranded(level, new Vec3(tx + 1.5, on + 1, tz + 0.5), new BlockPos(tx + 1, on, tz)));
		}
		right.put("on the ground at the trunk", !TreeSpace.stranded(level, new Vec3(bark[0], y0, bark[1]), new BlockPos(tx, y0 - 1, tz)));
		right.put("on a log on the ground", !TreeSpace.stranded(level, new Vec3(tx + 2.5, y0 + 1, tz + 2.5), new BlockPos(tx + 2, y0, tz + 2)));
		right.put("on a log in the air", TreeSpace.stranded(level, new Vec3(tx + 2.5, y0 + 5, tz - 1.5), new BlockPos(tx + 2, y0 + 4, tz - 2)));
		right.forEach((where, ok) -> {
			if (!ok) {
				census.fail("%s squirrels beside a trunk after a load: the place %s is taken wrongly (DP-291)", label, where);
			}
		});
	}

	/** DP-291: the squirrels of {@link #perch}: how far from the center of the board, how many, how high over the foot of their trunks. */
	private static final int PERCH_RADIUS = 60;
	private static final int PERCH_COUNT = 40;
	private static final int PERCH_HEIGHT = 5;

	/**
	 * DP-291: squirrels on the trunks of the forest round the board, for a world about to be saved: up to {@value #PERCH_COUNT},
	 * each on its own trunk at a place where the fall of a loaded squirrel ends after less than a block, on a step of the
	 * trunk or at the edge of leaves. Returns those that hold on to their trunk.
	 */
	Set<UUID> perch(TestSingleplayerContext sp, String label, int x, int z) {
		return sp.getServer().computeOnServer(s -> {
			ServerLevel level = s.overworld();
			Set<UUID> out = new HashSet<>();
			List<Vec3> taken = new ArrayList<>();
			int trunks = 0;
			for (int dx = -PERCH_RADIUS; dx <= PERCH_RADIUS; dx++) {
				for (int dz = -PERCH_RADIUS; dz <= PERCH_RADIUS; dz++) {
					if (Math.max(Math.abs(dx), Math.abs(dz)) <= BOARD_HALF + 1 || out.size() >= PERCH_COUNT || !level.hasChunkAt(new BlockPos(x + dx, 0,
							z + dz))) {
						continue;
					}
					TreeSpace.Trunk t = TreeSpace.trunkAt(level, new BlockPos(x + dx, BoarTrials.groundY(level, x + dx, z + dz), z + dz));
					if (t == null || t.height() < 2 * PERCH_HEIGHT) {
						continue;
					}
					trunks++;
					RedSquirrel q = ModEntities.redSquirrel().create(level, EntitySpawnReason.COMMAND);
					Vec3 at = overLedge(level, t, q);
					if (at == null || taken.stream().anyMatch(o -> o.distanceTo(at) < 2)) {
						continue;
					}
					q.snapTo(at.x, at.y, at.z, 0, 0);
					q.finalizeSpawn(level, level.getCurrentDifficultyAt(q.blockPosition()), EntitySpawnReason.COMMAND, null);
					level.addFreshEntity(q);
					if (q.motion().grab(1)) {
						out.add(q.getUUID());
						taken.add(at);
					} else {
						q.discard();
					}
				}
			}
			census.line("%s squirrels of a saved world: %d put on the trunks round the board, each just over a step of its trunk or the edge of leaves"
					+ " (%d trunks looked at)", label, out.size(), trunks);
			return out;
		});
	}

	/** The lowest place on the trunk, at least {@value #PERCH_HEIGHT} blocks up, from which a squirrel falls 0.1-0.9 blocks and not onto a crown, or null. */
	private static @Nullable Vec3 overLedge(ServerLevel level, TreeSpace.Trunk t, RedSquirrel q) {
		for (double y = t.baseY() + PERCH_HEIGHT; y < t.topY(); y += 0.25) {
			for (Direction side : Direction.Plane.HORIZONTAL) {
				double[] xz = TreeGeometry.clingXZ(t.x(), t.z(), side, TreeSpace.halfOver(level, t, y, y + q.getBbHeight()));
				Vec3 at = new Vec3(xz[0], y, xz[1]);
				AABB box = TreeSpace.box(at, q.getBbWidth(), q.getBbHeight());
				if (!TreeSpace.free(level, box)) {
					continue;
				}
				double fall = -Shapes.collide(Direction.Axis.Y, box, level.getBlockCollisions(null, box.expandTowards(0, -1, 0)), -1);
				if (fall >= 0.1 && fall <= 0.9 && !level.getBlockState(BlockPos.containing(at.x, y - fall - 0.2, at.z)).is(BlockTags.LEAVES)) {
					return at;
				}
			}
		}
		return null;
	}

	/** DP-291: ticks from the opening of the saved world to the two looks at its squirrels. */
	private static final int REOPENED_FIRST = 200;
	private static final int REOPENED_LAST = 1200;

	/**
	 * DP-291 (1.1): the world of the trials saved with squirrels on its trunks ({@link #perch}) and opened again: none may stay
	 * high in a tree without holding on to it, at the same place {@value #REOPENED_FIRST} and {@value #REOPENED_LAST} ticks after
	 * the opening.
	 */
	void reopened(TestSingleplayerContext sp, String label, Set<UUID> saved) {
		long[] since = sp.getServer().computeOnServer(s -> mark());
		context.waitTicks(REOPENED_FIRST);
		Map<UUID, Vec3> first = new HashMap<>();
		String then = sp.getServer().computeOnServer(s -> look(s.overworld(), saved, first));
		context.waitTicks(REOPENED_LAST - REOPENED_FIRST);
		Map<UUID, Vec3> last = new HashMap<>();
		String now = sp.getServer().computeOnServer(s -> look(s.overworld(), saved, last));
		List<String> left = new ArrayList<>();
		sp.getServer().runOnServer(s -> last.forEach((id, at) -> {
			if (first.containsKey(id) && first.get(id).distanceTo(at) < 0.1 && s.overworld().getEntity(id) instanceof RedSquirrel q) {
				left.add(String.format(Locale.ROOT, "%.2f %.2f %.2f on %s, %s", at.x, at.y, at.z, net.minecraft.core.registries.BuiltInRegistries.BLOCK.getKey(
						s.overworld().getBlockState(q.getOnPos()).getBlock()), q.mind().describe()));
			}
		}));
		census.line("%s squirrels of a saved world: %d held on to a trunk at the save; %d ticks after the opening %s; after %d ticks %s; %d stay high in a"
				+ " tree without holding on %s; %s", label, saved.size(), REOPENED_FIRST, then, REOPENED_LAST, now, left.size(), left, counters(since));
		if (saved.size() < PERCH_COUNT / 2) {
			census.fail("%s squirrels of a saved world: only %d held on to a trunk at the save, too few to show anything", label, saved.size());
		}
		if (!left.isEmpty()) {
			census.fail("%s squirrels of a saved world: %d of %d stay high in a tree without holding on to it (DP-291)", label, left.size(), saved.size());
		}
	}

	/** Where the squirrels are now, as a count of each place; those high in a tree without holding on to it go into {@code high}. */
	private static String look(ServerLevel level, Set<UUID> of, Map<UUID, Vec3> high) {
		Map<String, Integer> out = new TreeMap<>();
		for (UUID id : of) {
			if (!(level.getEntity(id) instanceof RedSquirrel q)) {
				out.merge("not loaded", 1, Integer::sum);
				continue;
			}
			String at = where(level, q);
			if (!q.inTree() && q.getY() - BoarTrials.groundY(level, q.getBlockX(), q.getBlockZ()) > 2.5) {
				at = "high, not holding on";
				high.put(id, q.position());
			}
			out.merge(at, 1, Integer::sum);
		}
		return out.toString();
	}

	// ------------------------------------------------------------------ flight up a tree

	/** Step H3 (DP-281): the largest distance of the trunk of the flight trial from the place, and the step to other places. */
	private static final int FLIGHT_RADIUS = 28;
	private static final int FLIGHT_ELSEWHERE = 96;

	/**
	 * A trunk of at least 6 blocks 6-{@value #FLIGHT_RADIUS} blocks from the player with a place on the ground {@value #FLIGHT_FROM_TRUNK}
	 * blocks from it at its base, nearest first, or null. Every column of the ring is looked at (trunksNear stops one ring
	 * after the nearest trunk, which in a forest is closer than 6 blocks), its base within 4 blocks of the ground at the player's
	 * column (step H3: not of his feet, he may stand on the top of a trunk, where no base was near: DP-281), and
	 * the ground 5 blocks further out (where the trial player stands) within 2 blocks of the squirrel's.
	 */
	private static int @Nullable [] flightSpot(ServerLevel level, ServerPlayer p) {
		BlockPos.MutableBlockPos pos = new BlockPos.MutableBlockPos();
		int ground = BoarTrials.groundY(level, p.getBlockX(), p.getBlockZ());
		for (int r = 6; r <= FLIGHT_RADIUS; r++) {
			for (int dx = -r; dx <= r; dx++) {
				for (int dz = -r; dz <= r; dz++) {
					if (Math.max(Math.abs(dx), Math.abs(dz)) != r) {
						continue;
					}
					for (int dy = -4; dy <= 4; dy++) {
						pos.set(p.getBlockX() + dx, ground + dy, p.getBlockZ() + dz);
						if (!TreeSpace.upright(level.getBlockState(pos))) {
							continue;
						}
						TreeSpace.Trunk t = TreeSpace.trunkAt(level, pos);
						if (t == null || t.height() < 6 || Math.abs(t.baseY() - ground) > 4) {
							break;
						}
						for (int[] side : new int[][] {{1, 0}, {-1, 0}, {0, 1}, {0, -1}}) {
							int x = t.x() + side[0] * FLIGHT_FROM_TRUNK;
							int z = t.z() + side[1] * FLIGHT_FROM_TRUNK;
							Vec3 at = pl.polishforests.entity.spawn.FaunaSpawner.placeUncounted(level, ModEntities.redSquirrel(), x, z);
							// the player's ground 5 blocks further out near the squirrel's (not on a rock, a hill or a stump)
							int px = Mth.floor(x + 0.5 + side[0] * 5);
							int pz = Mth.floor(z + 0.5 + side[1] * 5);
							int py = level.getHeight(net.minecraft.world.level.levelgen.Heightmap.Types.MOTION_BLOCKING_NO_LEAVES, px, pz);
							if (at != null && Math.abs(at.y - t.baseY()) <= 1 && Math.abs(py - at.y) <= 2) {
								return new int[] {x, z, t.x(), t.z()};
							}
						}
						break;
					}
				}
			}
		}
		return null;
	}

	void flight(TestSingleplayerContext sp, String label, int x, int z) {
		FaunaCensus.teleport(sp, x, z);
		context.waitTicks(200);
		long[] since = sp.getServer().computeOnServer(s -> mark());
		int[] spot = sp.getServer().computeOnServer(s -> flightSpot(s.overworld(), s.overworld().players().getFirst()));
		for (int[] d : new int[][] {{1, 0}, {-1, 0}, {0, 1}, {0, -1}}) {
			if (spot != null) {
				break;
			}
			// Step H3 (DP-281): the next mixed pine forest place that way
			int[] at = mixedPine(sp, x + d[0] * FLIGHT_ELSEWHERE, z + d[1] * FLIGHT_ELSEWHERE);
			census.line("%s squirrel flight: no trunk with a place next to it near, on to %d %d", label, at[0], at[1]);
			FaunaCensus.teleport(sp, at[0], at[1]);
			context.waitTicks(200);
			spot = sp.getServer().computeOnServer(s -> flightSpot(s.overworld(), s.overworld().players().getFirst()));
		}
		if (spot == null) {
			census.fail("%s squirrel flight: no trunk of 6 blocks with a place next to it within %d blocks of %d %d and of four places %d"
					+ " blocks off", label, FLIGHT_RADIUS, x, z, FLIGHT_ELSEWHERE);
			return;
		}
		flightAt(sp, label, x, z, spot, since);
	}

	/** The flight trial at its spot (the squirrel's column and the trunk's); then back to the place (x, z). */
	private void flightAt(TestSingleplayerContext sp, String label, int x, int z, int[] spot, long[] since) {
		// The player 5 blocks from the squirrel on the side away from the trunk, visible and standing (flight distance 8).
		double dx = spot[0] - spot[2];
		double dz = spot[1] - spot[3];
		double len = Math.max(1e-6, Math.hypot(dx, dz));
		double px = spot[0] + 0.5 + dx / len * 5;
		double pz = spot[1] + 0.5 + dz / len * 5;
		int py = sp.getServer().computeOnServer(s -> s.overworld().getHeight(net.minecraft.world.level.levelgen.Heightmap.Types.MOTION_BLOCKING_NO_LEAVES,
				(int) Math.floor(px), (int) Math.floor(pz)));
		sp.getServer().runCommand("effect clear @a minecraft:invisibility");
		sp.getServer().runCommand(String.format(Locale.ROOT, "tp @a %.2f %d %.2f", px, py, pz));
		RedSquirrel q = sp.getServer().computeOnServer(s -> {
			ServerLevel level = s.overworld();
			Vec3 at = pl.polishforests.entity.spawn.FaunaSpawner.placeUncounted(level, ModEntities.redSquirrel(), spot[0], spot[1]);
			RedSquirrel r = ModEntities.redSquirrel().create(level, EntitySpawnReason.COMMAND);
			r.snapTo(at.x, at.y, at.z, 0, 0);
			level.addFreshEntity(r);
			return r;
		});
		double groundY = q.getY();
		double[] best = {0};
		boolean[] fled = {false};
		double[] dist = {Double.MAX_VALUE};
		List<String> goals = new ArrayList<>();
		for (int t = 0; t < FLIGHT_TICKS; t += 5) {
			context.waitTicks(5);
			sp.getServer().runOnServer(s -> {
				fled[0] |= q.isFleeing();
				dist[0] = Math.min(dist[0], q.distanceTo(s.overworld().players().getFirst()));
				if (q.inTree()) {
					best[0] = Math.max(best[0], q.getY() - groundY);
				}
				String g = String.format(Locale.ROOT, "%s at %.1f %.1f %.1f", q.mind().describe(), q.getX(), q.getY(), q.getZ());
				if (goals.isEmpty() || !goals.getLast().startsWith(q.mind().describe() + " at")) {
					goals.add(g);
				}
			});
		}
		String end = sp.getServer().computeOnServer(s -> String.format(Locale.ROOT, "squirrel at %.1f %.1f %.1f, %s, state %s",
				q.getX(), q.getY(), q.getZ(), where(s.overworld(), q), q.state().id()));
		census.line("%s squirrel flight: trunk at %d %d, squirrel %d blocks from it, player 5 blocks away (nearest %.1f): fleeing %s, highest"
				+ " %.1f blocks up a trunk in %d ticks; %s; %s", label, spot[2], spot[3], FLIGHT_FROM_TRUNK, dist[0], fled[0], best[0], FLIGHT_TICKS, end,
				counters(since));
		if (best[0] < 4 || !fled[0]) {
			census.fail("%s: the squirrel did not flee up a tree (fleeing %s, highest %.1f blocks up a trunk); goals: %s", label, fled[0], best[0],
					String.join("; ", goals.subList(0, Math.min(10, goals.size()))));
		}
		sp.getServer().runOnServer(s -> q.discard());
		sp.getServer().runCommand("effect give @a minecraft:invisibility infinite 0 true");
		FaunaCensus.teleport(sp, x, z);
	}

	// ------------------------------------------------------------------ MSPT

	void mspt(TestSingleplayerContext sp, String label, int x, int z) {
		int[] at = mixedPine(sp, x, z);
		FaunaCensus.teleport(sp, at[0], at[1]);
		context.waitTicks(200);
		// Only squirrels tick in the timing: the other animals of the mod around are removed.
		sp.getServer().runOnServer(s -> {
			ServerLevel level = s.overworld();
			List<Entity> other = new ArrayList<>();
			level.getAllEntities().forEach(e -> {
				if (e instanceof PolishAnimal<?> && !(e instanceof RedSquirrel)) {
					other.add(e);
				}
			});
			other.forEach(Entity::discard);
		});
		List<RedSquirrel> squirrels = place(sp, 40);
		// Let them climb first: the timing covers squirrels in the trees and on the ground.
		context.waitTicks(400);
		String spread = sp.getServer().computeOnServer(s -> {
			Map<String, Integer> where = new TreeMap<>();
			squirrels.stream().filter(Entity::isAlive).forEach(q -> where.merge(where(s.overworld(), q), 1, Integer::sum));
			return where.toString();
		});
		sp.getServer().runOnServer(s -> PolishAnimal.setTiming(true));
		context.waitTicks(FaunaTrials.MSPT_TICKS);
		double[] t = sp.getServer().computeOnServer(s -> {
			PolishAnimal.setTiming(false);
			return new double[] {PolishAnimal.TICK_NANOS.sum() / 1e6, PolishAnimal.TICKS.sum()};
		});
		double perAnimal = t[1] == 0 ? Double.NaN : t[0] / t[1];
		long all = sp.getServer().computeOnServer(s -> (long) s.overworld().getEntities(ModEntities.redSquirrel(), Entity::isAlive).size());
		census.line("%s MSPT red squirrel: 40 trial squirrels (%d loaded; at the start %s), %.0f animal ticks in %d ticks: %.4f ms per animal"
				+ " and tick (budget %.2f)%s", label, all, spread, t[1], FaunaTrials.MSPT_TICKS, perAnimal, FaunaTrials.MSPT_BUDGET,
				REPORT_ONLY ? "; report only (-PtimingsReportOnly)" : "");
		if (!(perAnimal <= FaunaTrials.MSPT_BUDGET) && !REPORT_ONLY) {
			census.fail("%s MSPT %.4f ms per red squirrel and tick above %.2f", label, perAnimal, FaunaTrials.MSPT_BUDGET);
		}
		sp.getServer().runOnServer(s -> squirrels.forEach(Entity::discard));
	}
}
