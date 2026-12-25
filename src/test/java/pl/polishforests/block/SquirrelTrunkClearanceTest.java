package pl.polishforests.block;

import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import net.minecraft.core.BlockPos;
import net.minecraft.core.Direction;
import net.minecraft.world.level.BlockGetter;
import net.minecraft.world.level.block.Blocks;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.phys.AABB;
import net.minecraft.world.phys.shapes.BooleanOp;
import net.minecraft.world.phys.shapes.Shapes;
import net.minecraft.world.phys.shapes.VoxelShape;
import org.junit.jupiter.api.BeforeAll;
import org.junit.jupiter.api.Test;
import pl.polishforests.entity.squirrel.RedSquirrel;
import pl.polishforests.entity.squirrel.TreeGeometry;

/**
 * Review of FA5, round 1: a red squirrel clinging to an upright trunk of the mod at any height keeps its hitbox off the
 * live collision of the trunk ({@link TrunkShapes}), also past a step where the trunk narrows going up (the lower block's
 * core reaches 8 + r px into it) or widens (the upper block's core starts r px below its center), and it clings right at
 * the widest bark its box spans (no extra air). The clinging distance is {@link TreeGeometry#columnHalfOver} with
 * {@link TreeGeometry#blockHalfOver} and the arms of {@link TrunkJoints}, as {@code TreeSpace.halfOver} reads them from a
 * world. The old rule (the radius of the block at feet + 0.2) put the box into the wider core below a 7 to 6 step.
 */
class SquirrelTrunkClearanceTest {
	private static double HEIGHT;
	private static final double HALF = TreeGeometry.HALF_WIDTH;

	@BeforeAll
	static void registries() {
		GameRegistries.bootstrap();
		HEIGHT = RedSquirrel.PROFILE.height();
	}

	@Test
	void clingingClearsEveryStepOfATaperingTrunk() {
		int[][] columns = {
				{7, 7, 6, 6, 5, 5, 4}, {7, 6, 5, 4, 3, 2, 1}, {7, 5, 3, 1}, {6, 5, 4, 4, 2}, {5, 4, 3, 2}, {3, 2, 1, 1},
				// widening going up (a player's build, a regrown stem): a thin neck between the cores
				{2, 4, 6, 7}, {4, 4, 6, 3, 5}};
		for (int[] radii : columns) {
			BlockGetter level = world(radii);
			List<VoxelShape> shapes = column(level, radii.length);
			int top = radii.length - 1;
			// the heights of the feet a climb or a descent passes, off the 1/16 grid of the shapes
			for (double y = 0.0013; y <= top + 1.0 - HEIGHT * 0.5; y += 0.005) {
				double half = TreeGeometry.columnHalfOver(0, top, y, y + HEIGHT, (by, f0, f1) -> blockHalf(level, by, f0, f1));
				for (Direction side : Direction.Plane.HORIZONTAL) {
					double[] xz = TreeGeometry.clingXZ(0, 0, side, half);
					String where = java.util.Arrays.toString(radii) + " y=" + String.format("%.4f", y) + " " + side;
					assertFalse(hits(shapes, box(xz, y)), "clinging box in the trunk at " + where);
					if (y >= top + 0.5) {
						continue; // above the core of the top block: the bare tip, nothing to touch
					}
					// right at the bark: a little more than the gap inwards and it touches the trunk
					double in = TreeGeometry.BARK_GAP + 0.002;
					double[] closer = {xz[0] - side.getStepX() * in, xz[1] - side.getStepZ() * in};
					assertTrue(hits(shapes, box(closer, y)), "clinging box farther from the bark than the gap at " + where);
				}
			}
		}
	}

	@Test
	void theOldRuleOverlappedTheCoreBelowASevenToSixStep() {
		int[] radii = {7, 6, 6};
		List<VoxelShape> shapes = column(world(radii), radii.length);
		boolean overlapped = false;
		for (double y = 0.0013; y < 2.0; y += 0.005) {
			int by = Math.clamp((long) Math.floor(y + 0.2), 0, radii.length - 1);
			double[] xz = TreeGeometry.clingXZ(0, 0, Direction.NORTH, TreeGeometry.trunkHalf(radii[by]));
			overlapped |= hits(shapes, box(xz, y));
		}
		assertTrue(overlapped, "the old clinging rule should have overlapped the wider core below the step");
	}

	/** An upright column of trunk blocks of the radii at (0, 0) on stone, each the parent of the one above. */
	private static BlockGetter world(int[] radii) {
		Map<BlockPos, BlockState> states = new HashMap<>();
		states.put(BlockPos.ZERO.below(), Blocks.STONE.defaultBlockState());
		for (int i = 0; i < radii.length; i++) {
			states.put(BlockPos.ZERO.above(i), ModBlocks.trunk(TreeTrunk.OAK).state(radii[i], Direction.DOWN));
		}
		return TrunkWorlds.getter(states);
	}

	/** The collision of each block of the column. */
	private static List<VoxelShape> column(BlockGetter level, int blocks) {
		List<VoxelShape> out = new ArrayList<>();
		for (int i = 0; i < blocks; i++) {
			BlockPos p = BlockPos.ZERO.above(i);
			out.add(TrunkShapes.collision(level.getBlockState(p), level, p).move(0, i, 0));
		}
		return out;
	}

	private static double blockHalf(BlockGetter level, int by, double f0, double f1) {
		BlockPos p = BlockPos.ZERO.above(by);
		BlockState s = level.getBlockState(p);
		long key = TrunkJoints.key(s, level, p);
		return TreeGeometry.blockHalfOver(TreeGeometry.trunkHalf(s.getValue(TrunkBlock.RADIUS)), TreeGeometry.trunkHalf(TrunkJoints
				.armRadius(key, Direction.DOWN)), TreeGeometry.trunkHalf(TrunkJoints.armRadius(key, Direction.UP)), f0, f1);
	}

	private static AABB box(double[] xz, double y) {
		return new AABB(xz[0] - HALF, y, xz[1] - HALF, xz[0] + HALF, y + HEIGHT, xz[1] + HALF);
	}

	private static boolean hits(List<VoxelShape> shapes, AABB box) {
		VoxelShape b = Shapes.create(box);
		for (VoxelShape s : shapes) {
			if (Shapes.joinIsNotEmpty(s, b, BooleanOp.AND)) {
				return true;
			}
		}
		return false;
	}
}
