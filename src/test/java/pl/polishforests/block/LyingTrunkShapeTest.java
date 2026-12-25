package pl.polishforests.block;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertSame;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.util.HashMap;
import java.util.Map;
import net.minecraft.core.BlockPos;
import net.minecraft.core.Direction;
import net.minecraft.world.level.BlockGetter;
import net.minecraft.world.level.EmptyBlockGetter;
import net.minecraft.world.level.block.Blocks;
import net.minecraft.world.level.block.RotatedPillarBlock;
import net.minecraft.world.level.block.entity.BlockEntity;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.material.FluidState;
import net.minecraft.world.phys.AABB;
import net.minecraft.world.phys.shapes.BooleanOp;
import net.minecraft.world.phys.shapes.Shapes;
import net.minecraft.world.phys.shapes.VoxelShape;
import org.jspecify.annotations.Nullable;
import org.junit.jupiter.api.BeforeAll;
import org.junit.jupiter.api.Test;
import pl.polishforests.entity.squirrel.TreeGeometry;
import pl.polishforests.entity.squirrel.TreeSpace;

/**
 * Thin trunks lying on the ground (step H1 of version 1.1, docs/07 §2.3; remark of the review of F2): a horizontal trunk
 * with ground under it whose chain does not hang from an upright stem that goes on below rests on the bottom of its block in the outline, the
 * collision and the drawing ({@link TrunkShapes#restingDrop}, {@link TrunkJoints}); branches of a crown, trunks over air,
 * water or leaves, the root flares and the underground root do not; outside a world the prism of the state cache is
 * unchanged.
 */
class LyingTrunkShapeTest {
	private static final BlockPos O = new BlockPos(0, 64, 0);

	@BeforeAll
	static void registries() {
		GameRegistries.bootstrap();
	}

	/** A fallen log along x on dirt: blocks at x = -2 … 2, the parents towards -x (the base), the end at -3 is air. */
	private static Map<BlockPos, BlockState> log(TrunkBlock trunk, int r) {
		Map<BlockPos, BlockState> world = new HashMap<>();
		for (int x = -2; x <= 2; x++) {
			world.put(O.offset(x, 0, 0), trunk.state(r, Direction.WEST));
			world.put(O.offset(x, -1, 0), Blocks.DIRT.defaultBlockState());
		}
		world.put(O.offset(-3, -1, 0), Blocks.DIRT.defaultBlockState());
		return world;
	}

	@Test
	void aLogOnTheGroundRestsOnTheBottomOfItsBlock() {
		TrunkBlock trunk = ModBlocks.trunk(TreeTrunk.OAK);
		for (int r = TrunkBlock.MIN_RADIUS; r <= TrunkBlock.MAX_RADIUS; r++) {
			Map<BlockPos, BlockState> world = log(trunk, r);
			BlockGetter level = TrunkWorlds.getter(world);
			for (int x = -2; x <= 2; x++) {
				BlockPos p = O.offset(x, 0, 0);
				assertEquals(8 - r, TrunkShapes.restingDrop(level, p, world.get(p)), "r" + r + " x" + x);
				AABB outline = TrunkShapes.outline(world.get(p), level, p).bounds();
				assertEquals(0, outline.minY, 1e-9, "outline r" + r + " x" + x);
				assertEquals(2 * r / 16.0, outline.maxY, 1e-9, "outline r" + r + " x" + x);
				if (r > TrunkBlock.MIN_RADIUS) {
					// The collision is the outline (lying twigs of radius 1 do not collide, as before).
					assertEquals(outline, TrunkShapes.collision(world.get(p), level, p).bounds(), "collision r" + r + " x" + x);
				}
			}
		}
	}

	@Test
	void branchesOfACrownAndTrunksWithoutGroundStayCentered() {
		TrunkBlock trunk = ModBlocks.trunk(TreeTrunk.HORNBEAM);
		int r = 3;
		// A branch over dirt that grows from an upright stem (two blocks out from it).
		Map<BlockPos, BlockState> world = new HashMap<>();
		world.put(O.offset(-1, 0, 0), trunk.state(5, Direction.DOWN));
		world.put(O.offset(-1, -1, 0), trunk.state(5, Direction.DOWN));
		world.put(O, trunk.state(r, Direction.WEST));
		world.put(O.east(), trunk.state(r, Direction.WEST));
		world.put(O.below(), Blocks.DIRT.defaultBlockState());
		world.put(O.offset(1, -1, 0), Blocks.DIRT.defaultBlockState());
		assertCentered(world, O.east(), r);
		assertCentered(world, O, r);
		// The same from an upright full log.
		world.put(O.offset(-1, 0, 0), Blocks.OAK_LOG.defaultBlockState().setValue(RotatedPillarBlock.AXIS, Direction.Axis.Y));
		assertCentered(world, O, r);
		// A lying full log at the end of the chain: the thin log lies.
		world.put(O.offset(-1, 0, 0), Blocks.OAK_LOG.defaultBlockState().setValue(RotatedPillarBlock.AXIS, Direction.Axis.X));
		assertEquals(8 - r, TrunkShapes.restingDrop(TrunkWorlds.getter(world), O, world.get(O)));
		// Over air, water, leaves or a plant: no ground.
		for (BlockState below : new BlockState[] {Blocks.AIR.defaultBlockState(), Blocks.WATER.defaultBlockState(),
				ModBlocks.leaves(TreeFoliage.of(pl.polishforests.worldgen.habitat.Species.HORNBEAM)).defaultBlockState(),
				Blocks.SHORT_GRASS.defaultBlockState()}) {
			Map<BlockPos, BlockState> w = log(trunk, r);
			w.put(O.below(), below);
			assertCentered(w, O, r);
			// The chain beyond a block without ground hangs: the blocks past it keep their place too.
			assertCentered(w, O.east(), r);
		}
		// Over another trunk: a beam on its post, which it joins.
		Map<BlockPos, BlockState> beam = log(trunk, r);
		beam.put(O.below(), trunk.state(4, Direction.DOWN));
		assertEquals(0, TrunkShapes.restingDrop(TrunkWorlds.getter(beam), O, beam.get(O)));
		assertEquals(0, TrunkShapes.outline(beam.get(O), TrunkWorlds.getter(beam), O).bounds().minY, 1e-9);
		assertCentered(beam, O.east(), r);
	}

	/** Rails from a post on the ground lie beside its foot, whatever their length; a stem that goes on below holds its branch up. */
	@Test
	void railsOfAPostOnTheGroundLieBesideItsFoot() {
		TrunkBlock trunk = ModBlocks.trunk(TreeTrunk.ASH);
		for (BlockState post : new BlockState[] {trunk.state(4, Direction.DOWN), Blocks.OAK_LOG.defaultBlockState()}) {
			for (int r = TrunkBlock.MIN_RADIUS; r <= TrunkBlock.MAX_RADIUS; r++) {
				Map<BlockPos, BlockState> world = log(trunk, r);
				world.put(O.offset(-3, 0, 0), post);
				BlockGetter level = TrunkWorlds.getter(world);
				for (int x = -2; x <= 2; x++) {
					BlockPos p = O.offset(x, 0, 0);
					assertEquals(8 - r, TrunkShapes.restingDrop(level, p, world.get(p)), post + " r" + r + " x" + x);
				}
				if (post.getBlock() == trunk) {
					// The post holds the rail at its foot, from bark to bark, as thick as the thinner of the two.
					int a = Math.min(4, r);
					AABB arm = TrunkShapes.outline(post, level, O.offset(-3, 0, 0)).toAabbs().stream().filter(b -> b.maxX == 1).reduce(AABB::minmax)
							.orElseThrow();
					assertEquals(0, arm.minY, 1e-9, "r" + r);
					assertEquals(2 * a / 16.0, arm.maxY, 1e-9, "r" + r);
				}
				// The post goes on below: the same rail is a branch. From x = 0 another section begins, from which the walk sees one
				// block past the border and not the stem: there the rail lies (DP-242). A trunk of the mod, since no tag tells a
				// full log from the ground in these tests.
				world.put(O.offset(-3, -1, 0), trunk.state(5, Direction.DOWN));
				assertCentered(world, O.offset(-2, 0, 0), r);
				assertCentered(world, O.offset(-1, 0, 0), r);
				assertEquals(8 - r, TrunkShapes.restingDrop(level, O, world.get(O)), post + " r" + r);
			}
		}
	}

	@Test
	void theBaseOfALogAndItsRootStubPointAtEachOther() {
		TrunkBlock trunk = ModBlocks.trunk(TreeTrunk.SCOTS_PINE);
		Map<BlockPos, BlockState> world = log(trunk, 4);
		// The stub behind the base points back at the base (as DeadwoodPlan.log lays it): the chain ends there.
		world.put(O.offset(-3, 0, 0), trunk.state(3, Direction.EAST));
		BlockGetter level = TrunkWorlds.getter(world);
		assertEquals(4, TrunkShapes.restingDrop(level, O.offset(2, 0, 0), world.get(O.offset(2, 0, 0))));
		assertEquals(5, TrunkShapes.restingDrop(level, O.offset(-3, 0, 0), world.get(O.offset(-3, 0, 0))));
	}

	@Test
	void childrenOfALyingLogFollowIt() {
		TrunkBlock trunk = ModBlocks.trunk(TreeTrunk.OAK);
		Map<BlockPos, BlockState> world = log(trunk, 5);
		// A lying limb to the north on dirt and an upright stub on top.
		world.put(O.north(), trunk.state(2, Direction.SOUTH));
		world.put(O.offset(0, -1, -1), Blocks.DIRT.defaultBlockState());
		world.put(O.above(), trunk.state(2, Direction.DOWN));
		BlockGetter level = TrunkWorlds.getter(world);
		AABB outline = TrunkShapes.outline(world.get(O), level, O).bounds();
		// The limb's arm lies on the bottom, the stub's arm goes from the log up to the top of the block.
		assertEquals(0, outline.minZ, 1e-9);
		assertEquals(0, outline.minY, 1e-9);
		assertEquals(1, outline.maxY, 1e-9);
		AABB limb = TrunkShapes.outline(world.get(O.north()), level, O.north()).bounds();
		assertEquals(0, limb.minY, 1e-9);
		assertEquals(4 / 16.0, limb.maxY, 1e-9);
		// The upright stub's own block is as before.
		assertEquals(0, TrunkShapes.outline(world.get(O.above()), level, O.above()).bounds().minY, 1e-9);
		// A limb without ground under it keeps its place; its arm in the log is the centered one.
		world.remove(O.offset(0, -1, -1));
		assertEquals(0, TrunkShapes.restingDrop(TrunkWorlds.getter(world), O.north(), world.get(O.north())));
		assertEquals(0, TrunkShapes.outline(world.get(O), TrunkWorlds.getter(world), O).bounds().minY, 1e-9);
		assertEquals((8 - 2) / 16.0 + 0, minYOfNorthArm(world), 1e-9);
	}

	/** Where a squirrel runs onto a lying log is the top of its hitbox, on the ground and in the air. */
	@Test
	void theTopOfALyingLogIsTheTopOfItsHitbox() {
		for (int r = TrunkBlock.MIN_RADIUS + 1; r <= TrunkBlock.MAX_RADIUS; r++) {
			Map<BlockPos, BlockState> world = log(ModBlocks.trunk(TreeTrunk.SPRUCE), r);
			BlockGetter level = TrunkWorlds.getter(world);
			assertEquals(TrunkShapes.collision(world.get(O), level, O).bounds().maxY, TreeSpace.lyingTop(level, O, world.get(O)), 1e-9);
			world.remove(O.below());
			assertEquals(TrunkShapes.collision(world.get(O), level, O).bounds().maxY, TreeSpace.lyingTop(level, O, world.get(O)), 1e-9);
		}
	}

	/** A squirrel that runs onto a root flare stands on its steps: nothing in its box, the bark right under its feet. */
	@Test
	void theTopOfARootFlareIsUnderTheFeetOfTheSquirrel() {
		double half = TreeGeometry.HALF_WIDTH;
		for (RootFlare kind : new RootFlare[] {RootFlare.OAK, RootFlare.SPRUCE}) {
			for (int stage = 1; stage <= FlareProfile.MAX_STAGE; stage++) {
				for (Direction d : Direction.Plane.HORIZONTAL) {
					Map<BlockPos, BlockState> world = new HashMap<>();
					world.put(O, ModBlocks.flare(kind).state(stage, d));
					BlockGetter level = TrunkWorlds.getter(world);
					double top = TreeSpace.lyingTop(level, O, world.get(O));
					VoxelShape shape = TrunkShapes.collision(world.get(O), level, O);
					String what = kind + " stage " + stage + " " + d + ": top " + top;
					assertFalse(hits(shape, new AABB(0.5 - half, top + 1e-4, 0.5 - half, 0.5 + half, top + 0.4, 0.5 + half)), what + " is inside");
					assertTrue(hits(shape, new AABB(0.5 - half, top - 1e-3, 0.5 - half, 0.5 + half, top + 0.4, 0.5 + half)), what + " is in the air");
				}
			}
		}
	}

	private static boolean hits(VoxelShape shape, AABB box) {
		return Shapes.joinIsNotEmpty(shape, Shapes.create(box), BooleanOp.AND);
	}

	/** Two lying logs side by side join on the ground, a lying log and the foot of a standing trunk too, a branch over it not. */
	@Test
	void lyingLogsJoinTheirNeighborsOnTheGround() {
		TrunkBlock trunk = ModBlocks.trunk(TreeTrunk.BEECH);
		Map<BlockPos, BlockState> world = log(trunk, 5);
		BlockGetter level = TrunkWorlds.getter(world);
		for (int x = -3; x <= 3; x++) {
			for (int z = -1; z <= 1; z++) {
				world.put(O.offset(x, -1, z), Blocks.DIRT.defaultBlockState());
			}
		}
		// A thinner log beside it, laid the other way round.
		world.put(O.north(), trunk.state(3, Direction.EAST));
		assertEquals(new AABB(5 / 16.0, 0, 0, 11 / 16.0, 6 / 16.0, 3 / 16.0), northArm(world, O));
		// A post on the ground beside the log: the arm goes on the ground from bark to bark.
		world.put(O.north(), trunk.state(4, Direction.DOWN));
		assertEquals(new AABB(4 / 16.0, 0, 0, 12 / 16.0, 8 / 16.0, 3 / 16.0), northArm(world, O));
		assertEquals(1, TrunkShapes.outline(world.get(O.north()), level, O.north()).bounds().maxZ, 1e-9);
		// A post that stands on another trunk has no foot there.
		world.put(O.offset(0, -1, -1), trunk.state(4, Direction.DOWN));
		assertEquals(3 / 16.0, TrunkShapes.outline(world.get(O), level, O).bounds().minZ, 1e-9);
		assertEquals(12 / 16.0, TrunkShapes.outline(world.get(O.north()), level, O.north()).bounds().maxZ, 1e-9);
	}

	/** The arm of the block at p towards the north (the boxes of its outline that reach the north face). */
	private static AABB northArm(Map<BlockPos, BlockState> world, BlockPos p) {
		return TrunkShapes.outline(world.get(p), TrunkWorlds.getter(world), p).toAabbs().stream().filter(b -> b.minZ == 0)
				.reduce(AABB::minmax).orElseThrow();
	}

	@Test
	void flaresRootsAndTheStateCacheAreUnchanged() {
		Map<BlockPos, BlockState> world = new HashMap<>();
		world.put(O.below(), Blocks.DIRT.defaultBlockState());
		world.put(O, ModBlocks.flare(RootFlare.OAK).state(3, Direction.WEST));
		assertEquals(0, TrunkShapes.restingDrop(TrunkWorlds.getter(world), O, world.get(O)));
		world.put(O, ModBlocks.treeRoot().state(2, Direction.WEST));
		assertEquals(0, TrunkShapes.restingDrop(TrunkWorlds.getter(world), O, world.get(O)));
		// The state cache and the face support keep the prism, whatever lies under the block.
		BlockState lying = ModBlocks.trunk(TreeTrunk.OAK).state(4, Direction.WEST);
		world.put(O, lying);
		assertSame(TrunkBlock.shape(Direction.WEST, 4), lying.getShape(EmptyBlockGetter.INSTANCE, BlockPos.ZERO));
		assertSame(TrunkBlock.shape(Direction.WEST, 4), lying.getBlockSupportShape(TrunkWorlds.getter(world), O));
		// An upright trunk on dirt: no drop.
		world.put(O, ModBlocks.trunk(TreeTrunk.OAK).state(4, Direction.DOWN));
		assertEquals(0, TrunkShapes.restingDrop(TrunkWorlds.getter(world), O, world.get(O)));
	}

	/** The bottom of the outline of the log block at O inside its north quarter (the limb's half arm). */
	private static double minYOfNorthArm(Map<BlockPos, BlockState> world) {
		return TrunkShapes.outline(world.get(O), TrunkWorlds.getter(world), O).toAabbs().stream().filter(b -> b.minZ == 0).mapToDouble(b -> b.minY)
				.min().orElseThrow();
	}

	private static void assertCentered(Map<BlockPos, BlockState> world, BlockPos p, int r) {
		BlockGetter level = TrunkWorlds.getter(world);
		assertEquals(0, TrunkShapes.restingDrop(level, p, world.get(p)), p.toString());
		assertEquals((8 - r) / 16.0, TrunkShapes.outline(world.get(p), level, p).bounds().minY, 1e-9, p.toString());
	}

	/** A long log across a section border: the rule reads only the section grown by 2 blocks, as the meshing views do. */
	@Test
	void theRuleStaysInsideTheSectionGrownByTwoBlocks() {
		TrunkBlock trunk = ModBlocks.trunk(TreeTrunk.OAK);
		Map<BlockPos, BlockState> world = new HashMap<>();
		for (int x = -20; x <= 40; x++) {
			world.put(O.offset(x, 0, 0), trunk.state(4, Direction.WEST));
			world.put(O.offset(x, -1, 0), Blocks.DIRT.defaultBlockState());
		}
		BlockGetter all = TrunkWorlds.getter(world);
		for (int sx : new int[] {-16, 0, 16}) {
			BlockGetter window = new BlockGetter() {
				@Override
				public @Nullable BlockEntity getBlockEntity(BlockPos pos) {
					return null;
				}

				@Override
				public BlockState getBlockState(BlockPos pos) {
					if (pos.getX() < sx - 2 || pos.getX() > sx + 17 || pos.getZ() < -2 || pos.getZ() > 17 || pos.getY() < 64 - 2
							|| pos.getY() > 64 + 17) {
						throw new IllegalStateException("read outside the window: " + pos);
					}
					return all.getBlockState(pos);
				}

				@Override
				public FluidState getFluidState(BlockPos pos) {
					return getBlockState(pos).getFluidState();
				}

				@Override
				public int getHeight() {
					return 384;
				}

				@Override
				public int getMinY() {
					return -64;
				}
			};
			for (int x = sx; x < sx + 16; x++) {
				BlockPos p = O.offset(x, 0, 0);
				assertEquals(4, TrunkShapes.restingDrop(window, p, world.get(p)), p.toString());
				assertEquals(TrunkJoints.key(world.get(p), all, p), TrunkJoints.key(world.get(p), window, p), p.toString());
			}
		}
	}}
