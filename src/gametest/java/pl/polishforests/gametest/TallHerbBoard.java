package pl.polishforests.gametest;

import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import net.fabricmc.fabric.api.client.gametest.v1.context.ClientGameTestContext;
import net.fabricmc.fabric.api.client.gametest.v1.context.TestSingleplayerContext;
import net.fabricmc.fabric.api.client.gametest.v1.screenshot.TestScreenshotOptions;
import net.minecraft.client.renderer.block.BlockStateModelSet;
import net.minecraft.client.renderer.texture.MissingTextureAtlasSprite;
import net.minecraft.core.BlockPos;
import net.minecraft.core.Direction;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.Identifier;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.InteractionResult;
import net.minecraft.world.item.BlockItem;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.context.BlockPlaceContext;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.Blocks;
import net.minecraft.world.level.block.DoublePlantBlock;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.block.state.properties.DoubleBlockHalf;
import net.minecraft.world.phys.BlockHitResult;
import net.minecraft.world.phys.Vec3;
import pl.polishforests.block.GroundPlant;
import pl.polishforests.block.ModBlocks;
import pl.polishforests.block.SeasonalTallHerbBlock;

/**
 * Step C3 (CP-D.10, part of {@code -Pgametest=vegetation}, realistic scale): the block test and the board of the tall
 * nettle and the tall yellow iris. Every block state has a block model that is not the missing model and a particle sprite
 * that is not the missing texture. On a platform high over the spawn, for each plant: the item placed on grass sets both
 * halves; breaking the lower half removes the upper one and breaking the upper half the lower one; the plant cannot stand
 * on stone and its upper half cannot stand alone; the plant is not withdrawn in the summer date of the test (its outline
 * is there). Four plants of each stay in a row for one screenshot {@code tall_herbs_board} (no judgment of the look, G.36
 * U-1: only that the board exists and the counts). Step PD1 (B3-5 (b)): in the row beside each, leaves or a log written in
 * the place of the upper half turn the lower half into the one-block form, without a drop; leaves over a whole herb
 * leave it tall.
 */
final class TallHerbBoard {
	static final GroundPlant[] PLANTS = {GroundPlant.TALL_NETTLE, GroundPlant.TALL_YELLOW_IRIS};
	/** Height of the platform. */
	static final int Y = 300;
	/** West edge of the platform (away from the Tatra plant board at x 0 … 7). */
	static final int X0 = 20;

	private TallHerbBoard() {
	}

	/** The model check (client), the block test and the board with its screenshot; the problems go to {@code failures}. */
	static void run(ClientGameTestContext context, TestSingleplayerContext sp, List<String> report, List<String> failures) {
		List<String> problems = new ArrayList<>();
		int[] states = new int[1];
		context.runOnClient(mc -> {
			BlockStateModelSet models = mc.getModelManager().getBlockStateModelSet();
			Identifier missing = MissingTextureAtlasSprite.getLocation();
			for (GroundPlant g : PLANTS) {
				Block b = ModBlocks.ground(g);
				Identifier key = BuiltInRegistries.BLOCK.getKey(b);
				for (BlockState s : b.getStateDefinition().getPossibleStates()) {
					states[0]++;
					if (models.get(s) == models.missingModel()) {
						problems.add(key + ": missing block model for " + s);
					} else if (models.getParticleMaterial(s).sprite().contents().name().equals(missing)) {
						problems.add(key + ": the particle sprite of " + s + " is the missing texture");
					}
				}
			}
		});
		List<String> serverProblems = sp.getServer().computeOnServer(s -> build(s.overworld()));
		problems.addAll(serverProblems);
		sp.getServer().runCommand(String.format(Locale.ROOT, "tp @a %d %d %d 0 40", X0 + 3, Y + 4, -5));
		context.waitTicks(60);
		context.takeScreenshot(TestScreenshotOptions.of("tall_herbs_board").disableCounterPrefix().withSize(1280, 720));
		report.add(String.format(Locale.ROOT, "C3 tall herb board: %d plants, %d block states checked, %d problems%s", PLANTS.length,
				states[0], problems.size(), problems.isEmpty() ? "" : ": " + problems.subList(0, Math.min(6, problems.size()))));
		if (!problems.isEmpty()) {
			failures.add("C3 tall herb board: " + problems);
		}
	}

	/** The platform, the block test of each plant and its row of four for the screenshot; returns the problems. */
	private static List<String> build(ServerLevel level) {
		List<String> problems = new ArrayList<>();
		level.getChunk(X0 >> 4, 0);
		for (int x = X0 - 1; x <= X0 + 8; x++) {
			for (int z = -1; z <= 2 * PLANTS.length + 1; z++) {
				level.setBlock(new BlockPos(x, Y, z), Blocks.GRASS_BLOCK.defaultBlockState(), Block.UPDATE_ALL);
				for (int dy = 1; dy <= 3; dy++) {
					level.setBlock(new BlockPos(x, Y + dy, z), Blocks.AIR.defaultBlockState(), Block.UPDATE_ALL);
				}
			}
		}
		for (int i = 0; i < PLANTS.length; i++) {
			GroundPlant g = PLANTS[i];
			SeasonalTallHerbBlock block = (SeasonalTallHerbBlock) ModBlocks.ground(g);
			int z = 2 * i;
			// Placing with the item: both halves.
			for (int k = 0; k < 6; k++) {
				BlockPos pos = new BlockPos(X0 + k, Y + 1, z);
				if (!placeWithItem(level, block, pos)) {
					problems.add(g.id() + ": the item did not place the plant at " + pos.toShortString());
					continue;
				}
				if (!paired(level, block, pos)) {
					problems.add(g.id() + ": the item left " + level.getBlockState(pos) + " / " + level.getBlockState(pos.above()));
				}
			}
			// Breaking either half removes both.
			BlockPos lowerBroken = new BlockPos(X0 + 4, Y + 1, z);
			level.destroyBlock(lowerBroken, false);
			if (!level.getBlockState(lowerBroken).isAir() || !level.getBlockState(lowerBroken.above()).isAir()) {
				problems.add(g.id() + ": breaking the lower half left " + level.getBlockState(lowerBroken.above()));
			}
			BlockPos upperBroken = new BlockPos(X0 + 5, Y + 2, z);
			level.destroyBlock(upperBroken, false);
			if (!level.getBlockState(upperBroken).isAir() || !level.getBlockState(upperBroken.below()).isAir()) {
				problems.add(g.id() + ": breaking the upper half left " + level.getBlockState(upperBroken.below()));
			}
			// Survival: not on stone, the upper half not alone.
			BlockPos stone = new BlockPos(X0 + 7, Y, z);
			level.setBlock(stone, Blocks.STONE.defaultBlockState(), Block.UPDATE_ALL);
			if (block.defaultBlockState().canSurvive(level, stone.above())) {
				problems.add(g.id() + ": survives on stone");
			}
			BlockState upper = block.defaultBlockState().setValue(DoublePlantBlock.HALF, DoubleBlockHalf.UPPER);
			if (upper.canSurvive(level, new BlockPos(X0 + 6, Y + 1, z))) {
				problems.add(g.id() + ": the upper half survives without its lower half");
			}
			// In the summer of the test the plant has its outline (the phases: GroundPhasesTest).
			BlockPos standing = new BlockPos(X0, Y + 1, z);
			if (level.getBlockState(standing).getShape(level, standing).isEmpty() && !block.withdrawn(level, standing)) {
				problems.add(g.id() + ": no outline while not withdrawn");
			}
			underWood(level, block, z + 1, problems);
		}
		// Step PD1: the turns drop nothing.
		int items = level.getEntitiesOfClass(net.minecraft.world.entity.item.ItemEntity.class,
				new net.minecraft.world.phys.AABB(X0 - 2, Y, -2, X0 + 10, Y + 6, 2 * PLANTS.length + 3)).size();
		if (items > 0) {
			problems.add("the block test dropped " + items + " items (step PD1: the turn into the one-block form drops nothing)");
		}
		return problems;
	}

	/**
	 * Step PD1 (B3-5 (b)): in the row {@code z}, wood coming into the place of the upper half (leaves of a crown, a log, as
	 * a tree grown from a sapling writes them with neighbor updates) turns the lower half into the one-block form, with
	 * nothing left in the place of the upper half but the wood; leaves one block higher (over a whole herb, as under the
	 * crowns of old saves) leave the herb as it is; leaves written without shape updates (flags 19, a tree grown from a
	 * sapling, {@code ProceduralTreeFeature}) turn it too (neighbor update, stage 2 of PD1).
	 */
	private static void underWood(ServerLevel level, SeasonalTallHerbBlock block, int z, List<String> problems) {
		String id = block.plant().id();
		BlockState leaves = Blocks.OAK_LEAVES.defaultBlockState().setValue(net.minecraft.world.level.block.LeavesBlock.PERSISTENT, true);
		BlockState[] woods = {leaves, Blocks.OAK_LOG.defaultBlockState()};
		for (int k = 0; k < woods.length; k++) {
			BlockPos pos = new BlockPos(X0 + k, Y + 1, z);
			if (!placeWithItem(level, block, pos) || !paired(level, block, pos)) {
				problems.add(id + ": the item did not place the plant at " + pos.toShortString() + " (step PD1)");
				continue;
			}
			level.setBlock(pos.above(), woods[k], Block.UPDATE_ALL);
			BlockState low = level.getBlockState(pos);
			if (low != block.oneBlock()) {
				problems.add(id + ": under " + woods[k].getBlock().getDescriptionId() + " the lower half became " + low
						+ " instead of the one-block form (step PD1)");
			}
			if (level.getBlockState(pos.above()).getBlock() != woods[k].getBlock()) {
				problems.add(id + ": the wood over the turned herb became " + level.getBlockState(pos.above()) + " (step PD1)");
			}
		}
		BlockPos whole = new BlockPos(X0 + 2, Y + 1, z);
		if (!placeWithItem(level, block, whole)) {
			problems.add(id + ": the item did not place the plant at " + whole.toShortString() + " (step PD1)");
			return;
		}
		level.setBlock(whole.above(2), leaves, Block.UPDATE_ALL);
		if (!paired(level, block, whole)) {
			problems.add(id + ": leaves over the whole herb changed it to " + level.getBlockState(whole) + " / "
					+ level.getBlockState(whole.above()) + " (step PD1)");
		}
		// Stage 2 of PD1: a tree grown from a sapling writes its leaves with the flags of the generation (19: neighbor updates,
		// but no shape updates, UPDATE_KNOWN_SHAPE), so the lower half turns in neighborChanged.
		BlockPos grown = new BlockPos(X0 + 3, Y + 1, z);
		if (!placeWithItem(level, block, grown) || !paired(level, block, grown)) {
			problems.add(id + ": the item did not place the plant at " + grown.toShortString() + " (step PD1)");
		} else {
			level.setBlock(grown.above(), leaves, Block.UPDATE_NEIGHBORS | Block.UPDATE_CLIENTS | Block.UPDATE_KNOWN_SHAPE);
			if (level.getBlockState(grown) != block.oneBlock()) {
				problems.add(id + ": under leaves written as a grown tree writes them the lower half became " + level.getBlockState(grown)
						+ " instead of the one-block form (step PD1)");
			}
		}
		// The one-block form stands on the ground of the tall one: the turned herb survives a neighbor update from below.
		BlockPos turned = new BlockPos(X0, Y + 1, z);
		if (!level.getBlockState(turned).canSurvive(level, turned)) {
			problems.add(id + ": the one-block form cannot stand where the tall one stood (step PD1)");
		}
	}

	/** Places the plant as a player's item does (no player: the item is used up as in survival). */
	private static boolean placeWithItem(ServerLevel level, SeasonalTallHerbBlock block, BlockPos pos) {
		BlockItem item = (BlockItem) block.asItem();
		BlockPos ground = pos.below();
		BlockHitResult hit = new BlockHitResult(Vec3.atCenterOf(ground).add(0, 0.5, 0), Direction.UP, ground, false);
		InteractionResult result = item.place(new BlockPlaceContext(level, null, InteractionHand.MAIN_HAND, new ItemStack(item), hit));
		return result.consumesAction();
	}

	private static boolean paired(ServerLevel level, SeasonalTallHerbBlock block, BlockPos pos) {
		BlockState low = level.getBlockState(pos);
		BlockState high = level.getBlockState(pos.above());
		return low.is(block) && low.getValue(DoublePlantBlock.HALF) == DoubleBlockHalf.LOWER && high.is(block)
				&& high.getValue(DoublePlantBlock.HALF) == DoubleBlockHalf.UPPER;
	}
}
