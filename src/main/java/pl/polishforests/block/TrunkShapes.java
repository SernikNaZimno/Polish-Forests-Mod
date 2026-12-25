package pl.polishforests.block;

import java.util.ArrayList;
import java.util.List;
import net.minecraft.core.BlockPos;
import net.minecraft.core.Direction;
import net.minecraft.world.level.BlockGetter;
import net.minecraft.world.level.Level;
import net.minecraft.tags.BlockTags;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.LeavesBlock;
import net.minecraft.world.level.block.RotatedPillarBlock;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.phys.shapes.Shapes;
import net.minecraft.world.phys.shapes.VoxelShape;

/**
 * The outline and the collision of the thin trunks, the roots and the root flares in a world: the boxes of
 * {@link TrunkJoints}, from which the drawing ({@link TrunkMesh}) is made too, so the crosshair hits what one sees
 * (decision I.50 of docs/00; before it the drawing reached half a block into the parent and the outline followed it only to
 * a px, step P1 of docs/04-pionowy-wycinek.md).
 *
 * <p>The block state does not hold the neighbors (no new properties of the frozen trunk blocks, PW-11), so the shape reads
 * the six around it. It does so only in a {@link Level} (the server's and the client's worlds: the crosshair, entity
 * movement): the state cache of vanilla computes the light, the face support, the solidity of the heightmaps and the
 * full-block flags once per state with an empty block getter, and world generation runs in regions of chunks; those keep
 * the prism of {@link TrunkBlock#shape} exactly as before (default choice P1-g), so light, heightmaps and the generated
 * world do not change. A neighbor in a chunk that is not loaded counts as air.
 *
 * <p>Collision: as the outline, except the twigs: a part of radius 1 that is not upright (a horizontal arm of 2 × 2 px
 * among the leaves) does not collide, as vanilla's thin plants, so a player is not stopped by it; upright stems of radius
 * 1 (the pole stage, a stem of a shrub) collide (default choice P1-h). One can stand on every branch of radius 2 and more.
 * Nor does the end of a post that goes on to a torch or the like on it ({@link TrunkJoints#collisionTop}).
 *
 * <p>Lying trunks (step H1 of version 1.1, docs/07 §2.3; remark of the review of F2): a horizontal thin trunk that lies
 * on the ground ({@link #restingDrop}: ground right below it, and its chain of horizontal blocks ends without hanging from a
 * stem that goes on below) rests on the bottom of its block, {@code 8 - r} px lower than a branch, so a fallen log of
 * radius r touches the ground instead of floating over it. Nothing in the world changes (same blocks and states).
 *
 * <p>Cost: the shapes are a pure function of the {@link TrunkJoints#key}; those of a key are built once and kept in a
 * direct-mapped table of {@value #CACHE_SIZE} entries, so a lookup reads the neighbor states and allocates nothing for a
 * trunk without ground under it and beside it.
 */
public final class TrunkShapes {
	/** Entries of the shape table (a power of 2). */
	static final int CACHE_SIZE = 1 << 13;
	private static final Entry[] CACHE = new Entry[CACHE_SIZE];
	/** Longest chain of horizontal trunk blocks {@link #restingDrop} follows towards its end. */
	static final int MAX_CHAIN = 32;
	/** Largest radius (px) of wood that creeps over the ground: the stems of the dwarf mountain pine ({@code CreepingShrubPlan}). */
	static final int CREEPING = 2;

	private record Entry(long key, VoxelShape outline, VoxelShape collision) {
	}

	private TrunkShapes() {
	}

	/** The outline of the trunk {@code state} at {@code pos} with its neighbors in {@code level}. */
	public static VoxelShape outline(BlockState state, BlockGetter level, BlockPos pos) {
		return entry(TrunkJoints.key(state, level, pos)).outline;
	}

	/** The collision shape of the trunk {@code state} at {@code pos} with its neighbors in {@code level}. */
	public static VoxelShape collision(BlockState state, BlockGetter level, BlockPos pos) {
		return entry(TrunkJoints.key(state, level, pos)).collision;
	}

	private static Entry entry(long key) {
		int i = (int) (key * 0x9E3779B97F4A7C15L >>> 64 - Integer.numberOfTrailingZeros(CACHE_SIZE));
		Entry e = CACHE[i];
		if (e != null && e.key == key) {
			return e;
		}
		// A miss: build the shapes of the key (pure function, so a racing thread builds the same) and keep them.
		e = build(key);
		CACHE[i] = e;
		return e;
	}

	private static Entry build(long key) {
		List<VoxelShape> outline = new ArrayList<>();
		List<VoxelShape> collision = new ArrayList<>();
		double top = TrunkJoints.collisionTop(key);
		for (TrunkJoints.Box b : TrunkJoints.boxes(key)) {
			VoxelShape part = Block.box(b.x0(), b.y0(), b.z0(), b.x1(), b.y1(), b.z1());
			outline.add(part);
			if (b.collides() && b.y0() < top) {
				collision.add(b.y1() <= top || b.flare() ? part : Block.box(b.x0(), b.y0(), b.z0(), b.x1(), top, b.z1()));
			}
		}
		return new Entry(key, union(outline), union(collision));
	}

	/**
	 * Step H1 of version 1.1: how many px a horizontal thin trunk is drawn and shaped lower because it lies on the ground (8
	 * - r, so it rests on the bottom of its block), or 0. It lies when it is a horizontal segment of a block that
	 * {@link TrunkBlock#liesOnGround()}, there is ground right below it ({@link #ground}) and its chain towards the parent
	 * does not hang: following the parents through horizontal trunks with ground under each, the chain ends at a block that
	 * is no trunk (the end of a log, a broken top, a lying full log), at an upright trunk or full log that stands on the
	 * ground itself (a post and its rails, the base of a creeping shrub), at an upright trunk that stands on a horizontal one
	 * (a step of the ground that the wood climbs), at two blocks pointing at each other (the base of a fallen log and its
	 * root stub, the collar of a windthrow, also over its pit), or after {@value #MAX_CHAIN} blocks; an upright stem that
	 * goes on below, a horizontal trunk without ground under it or a flare or root on the way keep the branch where it is
	 * drawn in a crown. Wood as thin as the stems of the creeping shrubs (at most {@value #CREEPING} px) creeps: a hollow on
	 * the way does not hold it up, nor does a base of two such blocks, the upper of which climbs the first step. A neighbor
	 * in a chunk that is not loaded ends the chain. Reads only the world, so the server, the client and the model agree.
	 */
	public static int restingDrop(BlockGetter level, BlockPos pos, BlockState state) {
		return restingDrop(level, pos, state, pos);
	}

	/**
	 * {@link #restingDrop} for the block at {@code pos}, where the walk is bounded by the section of {@code anchor} (the
	 * block being meshed or shaped): it stops, taking the log as resting, when the next block leaves the section grown by one
	 * block. The chunk-meshing views read only the section grown by 2 blocks (Sodium; vanilla 16), and anything beyond reads
	 * as air there, so the rule must not look further for the server, the client and the model to agree. A branch over ground
	 * whose stem stands more than a block past the border of the section therefore lies: where two trunks over ground meet at
	 * that border, they may differ in height, and each draws its end ({@link TrunkJoints}, DP-242 of docs/04).
	 */
	static int restingDrop(BlockGetter level, BlockPos pos, BlockState state, BlockPos anchor) {
		if (!overGround(level, pos, state)) {
			return 0;
		}
		int r = state.getValue(TrunkBlock.RADIUS);
		int drop = 8 - r;
		Level world = level instanceof Level l ? l : null;
		BlockPos.MutableBlockPos at = pos.mutable();
		BlockPos.MutableBlockPos below = new BlockPos.MutableBlockPos();
		Direction p = state.getValue(TrunkBlock.PARENT);
		int minX = (anchor.getX() >> 4 << 4) - 1;
		int minY = (anchor.getY() >> 4 << 4) - 1;
		int minZ = (anchor.getZ() >> 4 << 4) - 1;
		// Whether the last trunk of the way has no ground under it (only creeping wood goes on there).
		boolean hollow = false;
		for (int k = 0; k < MAX_CHAIN; k++) {
			at.move(p);
			if (at.getX() < minX || at.getX() > minX + 17 || at.getY() < minY || at.getY() > minY + 17 || at.getZ() < minZ
					|| at.getZ() > minZ + 17 || world != null && !world.hasChunkAt(at)) {
				break;
			}
			BlockState s = level.getBlockState(at);
			BlockState under = level.getBlockState(below.setWithOffset(at, Direction.DOWN));
			boolean grounded = ground(under);
			if (!(s.getBlock() instanceof TrunkBlock trunk)) {
				// The end of the chain, unless it is an upright full log (a thick stem the branch grows from) that goes on below.
				boolean stem = !grounded && s.hasProperty(RotatedPillarBlock.AXIS) && s.getValue(RotatedPillarBlock.AXIS) == Direction.Axis.Y;
				return hollow || stem ? 0 : drop;
			}
			if (!trunk.liesOnGround()) {
				return 0;
			}
			Direction next = s.getValue(TrunkBlock.PARENT);
			if (next == p.getOpposite()) {
				return drop;
			}
			if (next.getAxis() == Direction.Axis.Y) {
				return grounded || next == Direction.DOWN && climbs(level, below, under, r) ? drop : 0;
			}
			if (!grounded && r > CREEPING) {
				return 0;
			}
			hollow = !grounded;
			p = next;
		}
		return hollow ? 0 : drop;
	}

	/**
	 * Whether the upright trunk that stands on the block {@code under} at {@code below} is no stem but climbs a step of the
	 * ground: it stands on a horizontal trunk, or it is the second block of the base of a creeping shrub, whose shoot of the
	 * radius r leaves right there. The base is looked at two blocks below the trunk that asks, which is still inside the
	 * window of the meshing views (its section grown by 2 blocks).
	 */
	private static boolean climbs(BlockGetter level, BlockPos below, BlockState under, int r) {
		if (!(under.getBlock() instanceof TrunkBlock)) {
			return false;
		}
		Direction parent = under.getValue(TrunkBlock.PARENT);
		return parent.getAxis() != Direction.Axis.Y
				|| parent == Direction.DOWN && r <= CREEPING && under.getValue(TrunkBlock.RADIUS) <= CREEPING && ground(level.getBlockState(below.below()));
	}

	/** Whether the state is a horizontal thin trunk with ground right below it: it lies unless it hangs from a stem. */
	static boolean overGround(BlockGetter level, BlockPos pos, BlockState state) {
		return lies(state) && ground(level.getBlockState(pos.below()));
	}

	/** Whether the state is a horizontal segment of a thin trunk that can lie on the ground. */
	private static boolean lies(BlockState state) {
		return state.getBlock() instanceof TrunkBlock t && t.liesOnGround() && state.getValue(TrunkBlock.PARENT).getAxis() != Direction.Axis.Y;
	}

	/**
	 * Whether a block is ground a trunk can lie on: anything solid but leaves, wood, plants and fluids (as the support of
	 * lying deadwood in step F2, without the wood: a branch over another trunk is no log on the ground). A torch, a sapling,
	 * a rail or a carpet carries nothing.
	 */
	static boolean ground(BlockState below) {
		return below.isSolid() && below.getFluidState().isEmpty() && !below.canBeReplaced() && !(below.getBlock() instanceof LeavesBlock)
				&& !(below.getBlock() instanceof TrunkBlock) && !below.is(BlockTags.LEAVES) && !below.is(BlockTags.LOGS)
				&& !below.is(BlockTags.REPLACEABLE_BY_TREES) && !below.is(BlockTags.REPLACEABLE);
	}

	private static VoxelShape union(List<VoxelShape> parts) {
		if (parts.isEmpty()) {
			return Shapes.empty();
		}
		VoxelShape s = parts.getFirst();
		for (int k = 1; k < parts.size(); k++) {
			s = Shapes.joinUnoptimized(s, parts.get(k), net.minecraft.world.phys.shapes.BooleanOp.OR);
		}
		return s.optimize();
	}
}
