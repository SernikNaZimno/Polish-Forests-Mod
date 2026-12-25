package pl.polishforests.block;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertSame;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import net.minecraft.core.BlockPos;
import net.minecraft.core.Direction;
import net.minecraft.world.level.BlockGetter;
import net.minecraft.world.level.EmptyBlockGetter;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.block.state.properties.BlockStateProperties;
import net.minecraft.world.phys.AABB;
import net.minecraft.world.phys.shapes.CollisionContext;
import net.minecraft.world.phys.shapes.VoxelShape;
import org.junit.jupiter.api.BeforeAll;
import org.junit.jupiter.api.Test;

/**
 * The outline and the collision of the thin trunks (step P1 of docs/04-pionowy-wycinek.md, {@link TrunkShapes}; that they are
 * the drawing is checked by {@link TrunkJointsTest}):
 * <ul>
 * <li>a straight trunk fills its block along its axis, a tip ends r px past the center;</li>
 * <li>the collision drops only the twigs of radius 1 that are not upright;</li>
 * <li>outside a world (the state cache with the empty block getter, the chunk regions of world generation) the shapes are
 * the prism of before P1, so the light, the heightmaps and the generated world do not change;</li>
 * <li>the shape table returns the same shape object for the same neighbors (no allocation on a hit).</li>
 * </ul>
 */
class TrunkOutlineTest {
	@BeforeAll
	static void registries() {
		GameRegistries.bootstrap();
	}

	@Test
	void straightTrunkKeepsThePrismAndTipsEndPastTheCenter() {
		TrunkBlock trunk = ModBlocks.trunk(TreeTrunk.SCOTS_PINE);
		BlockPos o = new BlockPos(5, 70, -3);
		for (int r = TrunkBlock.MIN_RADIUS; r <= TrunkBlock.MAX_RADIUS; r++) {
			Map<BlockPos, BlockState> world = new HashMap<>();
			world.put(o, trunk.state(r, Direction.DOWN));
			world.put(o.above(), trunk.state(r, Direction.DOWN));
			assertEquals(TrunkBlock.shape(Direction.DOWN, r).bounds(), TrunkShapes.outline(world.get(o), TrunkWorlds.getter(world), o).bounds(), "r" + r);
			world.remove(o.above());
			AABB tip = TrunkShapes.outline(world.get(o), TrunkWorlds.getter(world), o).bounds();
			assertEquals((8 + r) / 16.0, tip.maxY, 1e-9, "tip r" + r);
			assertEquals(0, tip.minY, 1e-9, "tip r" + r);
		}
	}

	@Test
	void twigsOfRadiusOneDoNotCollideUnlessUpright() {
		TrunkBlock trunk = ModBlocks.trunk(TreeTrunk.HORNBEAM);
		BlockPos o = new BlockPos(0, 64, 0);
		// A lying twig: outline yes, collision no.
		Map<BlockPos, BlockState> world = new HashMap<>();
		world.put(o, trunk.state(1, Direction.WEST));
		assertFalse(TrunkShapes.outline(world.get(o), TrunkWorlds.getter(world), o).isEmpty());
		assertTrue(TrunkShapes.collision(world.get(o), TrunkWorlds.getter(world), o).isEmpty());
		// An upright stem of radius 1 collides.
		world.put(o, trunk.state(1, Direction.DOWN));
		assertFalse(TrunkShapes.collision(world.get(o), TrunkWorlds.getter(world), o).isEmpty());
		// A branch of radius 3 with a twig on its side: the twig's half arm is in the outline, not in the collision.
		world.put(o, trunk.state(3, Direction.WEST));
		world.put(o.north(), trunk.state(1, Direction.SOUTH));
		AABB outline = TrunkShapes.outline(world.get(o), TrunkWorlds.getter(world), o).bounds();
		AABB collision = TrunkShapes.collision(world.get(o), TrunkWorlds.getter(world), o).bounds();
		assertEquals(0, outline.minZ, 1e-9);
		assertEquals((8 - 3) / 16.0, collision.minZ, 1e-9);
		// Standing on a branch of radius 2: its top is solid.
		world.clear();
		world.put(o, trunk.state(2, Direction.WEST));
		world.put(o.east(), trunk.state(2, Direction.WEST));
		assertEquals((8 + 2) / 16.0, TrunkShapes.collision(world.get(o), TrunkWorlds.getter(world), o).bounds().maxY, 1e-9);
	}

	@Test
	void outsideAWorldTheShapesAreThePrismAsBeforeP1() {
		List<TrunkBlock> blocks = new ArrayList<>(ModBlocks.trunks().values());
		blocks.addAll(ModBlocks.strippedTrunks().values());
		blocks.add(ModBlocks.treeRoot());
		for (TrunkBlock b : blocks) {
			for (BlockState s : b.getStateDefinition().getPossibleStates()) {
				VoxelShape prism = TrunkBlock.shape(s.getValue(TrunkBlock.PARENT), s.getValue(TrunkBlock.RADIUS));
				assertSame(prism, s.getShape(EmptyBlockGetter.INSTANCE, BlockPos.ZERO), s.toString());
				assertSame(prism, s.getCollisionShape(EmptyBlockGetter.INSTANCE, BlockPos.ZERO), s.toString());
				// It hides no face of a neighbor: the prism is not the drawing, and two trunks would hide the ends of each other.
				assertTrue(s.getOcclusionShape().isEmpty(), s.toString());
				assertFalse(s.isSolidRender(), s.toString());
				// A region of world generation is a block getter, not a level: the prism, whatever the neighbors.
				Map<BlockPos, BlockState> world = new HashMap<>();
				world.put(BlockPos.ZERO, s);
				assertSame(prism, s.getShape(TrunkWorlds.getter(world), BlockPos.ZERO, CollisionContext.empty()), s.toString());
				assertSame(prism, s.getBlockSupportShape(TrunkWorlds.getter(world), BlockPos.ZERO), s.toString());
			}
		}
		// The light comes from the cached prism (the heightmaps of 26.3 go by the tag #blocks_motion_in_heightmap).
		BlockState thick = ModBlocks.trunk(TreeTrunk.OAK).state(TrunkBlock.MAX_RADIUS, Direction.DOWN);
		assertTrue(thick.propagatesSkylightDown());
		assertFalse(thick.isCollisionShapeFullBlock(EmptyBlockGetter.INSTANCE, BlockPos.ZERO));
	}

	@Test
	void flaresAndChildrenOfOtherKinds() {
		BlockPos o = new BlockPos(0, 64, 0);
		TrunkBlock trunk = ModBlocks.trunk(TreeTrunk.OAK);
		RootFlareBlock flare = ModBlocks.flare(RootFlare.OAK);
		Map<BlockPos, BlockState> world = new HashMap<>();
		BlockGetter level = TrunkWorlds.getter(world);
		world.put(o, trunk.state(5, Direction.DOWN));
		world.put(o.above(), trunk.state(5, Direction.DOWN));
		VoxelShape straight = TrunkShapes.outline(world.get(o), level, o);
		assertEquals(TrunkBlock.shape(Direction.DOWN, 5).bounds(), straight.bounds());
		// A root flare growing from the trunk base starts at its bark: the base carries it to the face of its block.
		world.put(o.east(), flare.state(3, Direction.WEST));
		assertEquals(1.0, TrunkShapes.outline(world.get(o), level, o).bounds().maxX, 1e-9);
		// A flare that grows from elsewhere does not touch the trunk.
		world.put(o.east(), flare.state(3, Direction.NORTH));
		assertSame(straight, TrunkShapes.outline(world.get(o), level, o));
		// A stripped child is a trunk as any other.
		world.put(o.east(), ModBlocks.stripped(StrippedTrunk.OAK).state(2, Direction.WEST));
		VoxelShape branched = TrunkShapes.outline(world.get(o), level, o);
		assertEquals(1.0, branched.bounds().maxX, 1e-9);
		// The same neighbors give the same shape object, also for a waterlogged trunk.
		assertSame(branched, TrunkShapes.outline(world.get(o), level, o));
		world.put(o, trunk.state(5, Direction.DOWN).setValue(BlockStateProperties.WATERLOGGED, true));
		assertSame(branched, TrunkShapes.outline(world.get(o), level, o));
	}
}
