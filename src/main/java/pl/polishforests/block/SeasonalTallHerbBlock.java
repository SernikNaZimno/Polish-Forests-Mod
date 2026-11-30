package pl.polishforests.block;

import net.minecraft.core.BlockPos;
import net.minecraft.core.Direction;
import net.minecraft.tags.BlockTags;
import net.minecraft.util.RandomSource;
import net.minecraft.world.item.context.BlockPlaceContext;
import net.minecraft.world.level.BlockGetter;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.LevelReader;
import net.minecraft.world.level.ScheduledTickAccess;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.Blocks;
import net.minecraft.world.level.block.DoublePlantBlock;
import net.minecraft.world.level.block.state.BlockBehaviour;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.block.state.properties.DoubleBlockHalf;
import net.minecraft.world.level.redstone.Orientation;
import net.minecraft.world.phys.shapes.CollisionContext;
import net.minecraft.world.phys.shapes.Shapes;
import net.minecraft.world.phys.shapes.VoxelShape;
import org.jspecify.annotations.Nullable;
import pl.polishforests.season.GroundPhases;
import pl.polishforests.season.SeasonPhase;

/**
 * A herb of two blocks (step C3 of docs/04-pionowy-wycinek.md, CP-D.10, {@link GroundPlant.Kind#TALL_HERB}: the tall
 * nettle and the tall yellow iris): the lower and upper half of vanilla's double plant (placing, the item that sets both
 * halves, breaking either half removes the other, the lower half needs the ground of a plant, the upper half its lower
 * half), crosses with baked colors like the one-block {@link SeasonalHerbBlock}, without a seasonal block state: the client
 * draws the phases of the one-block plant ({@link GroundPlant#phases()}, PW-8 (a)) from the column, so both halves are
 * always in the same phase. While the plant has withdrawn (from November) neither half has an outline and a block placed
 * in either half replaces it (rule R12, as {@link SeasonalHerbBlock}); the other half then goes as vanilla's double plants
 * do. No water property: the halves are never waterlogged (the iris stands on land by the water).
 *
 * <p>Step PD1 (B3-5 (b), docs/00 G.79; C3-c): under leaves or a log ({@link #woodOver}) the herb is one block. The column
 * layer places the one-block form ({@link GroundPlant#oneBlockForm}) where wood already takes the place of the upper half,
 * and the lower half turns into it ({@link #updateShape}) when wood comes there later: a crown or dead wood of a neighbor
 * chunk decorated after the herb (it writes over the upper half, which is in {@code minecraft:replaceable_by_trees}; the
 * post-processing of the chunk then turns the lower half), or a tree grown from a sapling in a world. Both ways give the
 * same block, so the floor does not depend on the order of the chunks. The turn drops nothing and leaves no half alone;
 * a herb whose upper half a player breaks (air above) goes as before, both halves.
 */
public class SeasonalTallHerbBlock extends DoublePlantBlock {
	/** The lower half: 14 px wide, the whole block (the stems go on into the upper half). */
	private static final VoxelShape LOWER = Block.column(14.0, 0.0, 16.0);
	/** The upper half: 14 px wide, 14 px high (the plant ends a little under two blocks). */
	private static final VoxelShape UPPER = Block.column(14.0, 0.0, 14.0);

	private final GroundPlant plant;

	public SeasonalTallHerbBlock(GroundPlant plant, BlockBehaviour.Properties properties) {
		super(properties);
		this.plant = plant;
	}

	public GroundPlant plant() {
		return plant;
	}

	/**
	 * Whether the plant is withdrawn now (false where the getter is not a level: generation, meshing). Both halves stand in
	 * one column, so they answer alike.
	 */
	public boolean withdrawn(BlockGetter level, BlockPos pos) {
		return level instanceof Level l && GroundPhases.withdrawn(plant, SeasonPhase.step(l), pos.getX(), pos.getZ());
	}

	/**
	 * Step PD1: whether a block in the place of the upper half makes the herb one block: leaves or a log (a crown, a
	 * branch, a trunk, dead wood).
	 */
	public static boolean woodOver(BlockState above) {
		return above.is(BlockTags.LEAVES) || above.is(BlockTags.LOGS);
	}

	/** Step PD1: the one-block form of this herb (the nettle, the yellow iris), the state the column layer places. */
	public BlockState oneBlock() {
		return ModBlocks.ground(plant.oneBlockForm()).defaultBlockState();
	}

	/**
	 * Step PD1: the lower half turns into the one-block form when wood takes the place of its upper half (air if that form
	 * cannot stand there, which the lower half's own ground rule already excludes); otherwise as vanilla's double plant.
	 */
	@Override
	protected BlockState updateShape(BlockState state, LevelReader level, ScheduledTickAccess ticks, BlockPos pos,
			Direction direction, BlockPos neighborPos, BlockState neighbor, RandomSource random) {
		if (direction == Direction.UP && state.getValue(HALF) == DoubleBlockHalf.LOWER && woodOver(neighbor)) {
			BlockState one = oneBlock();
			return one.canSurvive(level, pos) ? one : Blocks.AIR.defaultBlockState();
		}
		return super.updateShape(state, level, ticks, pos, direction, neighborPos, neighbor, random);
	}

	/**
	 * Step PD1 (stage 2): a tree grown from a sapling writes its logs and leaves with the flags of the generation (19,
	 * {@code UPDATE_KNOWN_SHAPE}: neighbor updates, no shape updates), so {@link #updateShape} never sees it; the neighbor
	 * update turns the lower half the same way (the one-block form, air if it cannot stand, no drop). The generation sends
	 * no neighbor updates (its post-processing calls {@link #updateShape}), so the floor of new chunks does not change.
	 */
	@Override
	protected void neighborChanged(BlockState state, Level level, BlockPos pos, Block neighborBlock, @Nullable Orientation orientation,
			boolean movedByPiston) {
		if (!level.isClientSide() && state.getValue(HALF) == DoubleBlockHalf.LOWER && woodOver(level.getBlockState(pos.above()))) {
			BlockState one = oneBlock();
			level.setBlock(pos, one.canSurvive(level, pos) ? one : Blocks.AIR.defaultBlockState(), Block.UPDATE_ALL);
			return;
		}
		super.neighborChanged(state, level, pos, neighborBlock, orientation, movedByPiston);
	}

	@Override
	protected VoxelShape getShape(BlockState state, BlockGetter level, BlockPos pos, CollisionContext context) {
		if (withdrawn(level, pos)) {
			return Shapes.empty();
		}
		return (state.getValue(HALF) == DoubleBlockHalf.LOWER ? LOWER : UPPER).move(state.getOffset(pos));
	}

	@Override
	protected boolean canBeReplaced(BlockState state, BlockPlaceContext context) {
		return withdrawn(context.getLevel(), context.getClickedPos()) || super.canBeReplaced(state, context);
	}
}
