package pl.polishforests.block;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.util.HashMap;
import java.util.Map;
import net.minecraft.core.BlockPos;
import net.minecraft.core.Direction;
import net.minecraft.world.entity.ai.attributes.Attributes;
import net.minecraft.world.level.EmptyBlockGetter;
import net.minecraft.world.level.block.Blocks;
import net.minecraft.world.level.block.SnowLayerBlock;
import net.minecraft.world.level.block.state.BlockState;
import org.junit.jupiter.api.BeforeAll;
import org.junit.jupiter.api.Test;
import pl.polishforests.entity.squirrel.RedSquirrel;
import pl.polishforests.entity.squirrel.TreeSpace;
import pl.polishforests.entity.squirrel.TreeSpace.Trunk;

/**
 * DP-292 (1.1, the control census of rc.2): the cell a red squirrel walks to when it wants to take a trunk is on the ground
 * beside the trunk. The point at the bark of a thin trunk lies in the trunk's own block, and the ground navigation moves a
 * target in a solid block up to the first block that is not solid: the top of the tree. The squirrel then went to the highest
 * place near it, and one that stood on a stump stayed there. And the steps of the ground on the way there (DP-293).
 */
class SquirrelFootingTest {
	private static final int BASE = 64;
	private static final int BLOCKS = 12;

	@BeforeAll
	static void registries() {
		GameRegistries.bootstrap();
	}

	@Test
	void theFootOfATrunkOfAnyRadiusIsBesideIt() {
		for (int radius = 1; radius <= 7; radius++) {
			Map<BlockPos, BlockState> states = ground(BASE - 1);
			Trunk t = trunk(states, 0, 0, radius);
			for (Direction side : Direction.Plane.HORIZONTAL) {
				assertFoot(states, t, side, side, 0, "radius " + radius);
			}
		}
	}

	@Test
	void itIsOnTheGroundOfThatSide() {
		for (int step = -2; step <= 2; step++) {
			Map<BlockPos, BlockState> states = ground(BASE - 1);
			Trunk t = trunk(states, 0, 0, 4);
			for (int dy = -3; dy <= 2; dy++) {
				states.put(new BlockPos(1, BASE + dy, 0), (dy < step ? Blocks.DIRT : Blocks.AIR).defaultBlockState());
			}
			assertFoot(states, t, Direction.EAST, Direction.EAST, step, "ground " + step);
		}
	}

	@Test
	void aPlantDoesNotRaiseIt() {
		Map<BlockPos, BlockState> states = ground(BASE - 1);
		Trunk t = trunk(states, 0, 0, 3);
		states.put(new BlockPos(1, BASE, 0), Blocks.FERN.defaultBlockState());
		assertFoot(states, t, Direction.EAST, Direction.EAST, 0, "a fern");
	}

	@Test
	void aSideWithoutGroundNearTheBaseIsLeftForTheNext() {
		// another trunk stands there: its cells are solid up to its top
		Map<BlockPos, BlockState> states = ground(BASE - 1);
		Trunk t = trunk(states, 0, 0, 4);
		trunk(states, 1, 0, 4);
		assertFoot(states, t, Direction.EAST, Direction.SOUTH, 0, "a trunk beside");
		// a drop: a run there would end at its bottom
		states = ground(BASE - 1);
		t = trunk(states, 0, 0, 4);
		for (int dy = -10; dy < 0; dy++) {
			states.remove(new BlockPos(0, BASE + dy, -1));
		}
		assertFoot(states, t, Direction.NORTH, Direction.EAST, 0, "a drop");
	}

	/**
	 * DP-293: a carpet on a step lies in the place the squirrel goes to. The navigation looks only at the block under that place,
	 * so it plans the way over the step, and the walk control sees a step of one block. The step height must take the carpet in:
	 * else the squirrel stands below the step, which is too high to step onto and not high enough for a jump.
	 */
	@Test
	void itStepsOntoABlockWithACarpetOnIt() {
		double step = RedSquirrel.createAttributes().build().getValue(Attributes.STEP_HEIGHT);
		for (BlockState on : new BlockState[] {ModBlocks.forestMossCarpet().defaultBlockState(), ModBlocks.sphagnumCarpet().defaultBlockState(),
				Blocks.MOSS_CARPET.defaultBlockState(), Blocks.PALE_MOSS_CARPET.defaultBlockState(),
				Blocks.SNOW.defaultBlockState().setValue(SnowLayerBlock.LAYERS, 2)}) {
			double height = 1 + on.getCollisionShape(EmptyBlockGetter.INSTANCE, BlockPos.ZERO).max(Direction.Axis.Y);
			assertTrue(height > 1, on + " has a shape to step onto");
			assertTrue(step >= height, "step height " + step + ", a block with " + on + " on it is " + height + " blocks high");
		}
	}

	private static void assertFoot(Map<BlockPos, BlockState> states, Trunk t, Direction asked, Direction on, int dy, String what) {
		assertEquals(new BlockPos(t.x() + on.getStepX(), BASE + dy, t.z() + on.getStepZ()),
				TreeSpace.footing(TrunkWorlds.getter(states), t, asked), what + ", asked for " + asked);
	}

	/** Dirt under the height, 7 x 7 blocks round the origin and 12 deep. */
	private static Map<BlockPos, BlockState> ground(int top) {
		Map<BlockPos, BlockState> states = new HashMap<>();
		for (BlockPos p : BlockPos.betweenClosed(-3, top - 11, -3, 3, top, 3)) {
			states.put(p.immutable(), Blocks.DIRT.defaultBlockState());
		}
		return states;
	}

	private static Trunk trunk(Map<BlockPos, BlockState> states, int x, int z, int radius) {
		for (int i = 0; i < BLOCKS; i++) {
			states.put(new BlockPos(x, BASE + i, z), ModBlocks.trunk(TreeTrunk.OAK).state(radius, Direction.DOWN));
		}
		return new Trunk(x, z, BASE, BASE + BLOCKS - 1);
	}
}
