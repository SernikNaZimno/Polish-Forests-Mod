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
 * The outline and the collision of a thin trunk as it is drawn (step P1 of docs/04-pionowy-wycinek.md, hitboxes): the
 * model of a {@link TrunkBlock} of radius r draws, inside its own block, the core (a cube of r around the center) and the
 * half arm towards its parent, and each child (a face neighbor that is a trunk whose parent is this block) draws its own
 * arm of its radius from its center to the center of this block, so half of it lies here. The shape of a block in a world
 * is the union of exactly these parts: a tip ends r px past the center, an elbow has no stub beyond its bend, a fork shows
 * the thinner arms of its children (until P1 every block had a prism through the whole block along its parent axis, 8 − r
 * px longer than drawn at tips and elbows, and the side arms of a fork could not be targeted).
 *
 * <p>The block state does not hold the children (no new properties of the frozen trunk blocks, PW-11), so the shape reads
 * the six neighbors. It does so only in a {@link Level} (the server's and the client's worlds: the crosshair, entity
 * movement): the state cache of vanilla computes the occlusion, the light, the face support, the solidity of the heightmaps
 * and the full-block flags once per state with an empty block getter, and world generation runs in regions of chunks;
 * those keep the prism of {@link TrunkBlock#shape} exactly as before (default choice P1-g), so light, heightmaps and the
 * generated world do not change. A neighbor in a chunk that is not loaded counts as no child.
 *
 * <p>Collision: as the outline, except the twigs: a part of radius 1 that is not upright (a horizontal arm of 2 × 2 px
 * among the leaves) does not collide, as vanilla's thin plants, so a player is not stopped by it; upright stems of radius
 * 1 (the pole stage, a stem of a shrub) collide (default choice P1-h). One can stand on every branch of radius 2 and more.
 *
 * <p>Lying trunks (step H1 of version 1.1, docs/07 §2.3; remark of the review of F2): a horizontal thin trunk that lies
 * on the ground ({@link #restingDrop}: ground right below it, and its chain of horizontal blocks ends without hanging from an
 * upright stem) is drawn and shaped resting on the bottom of its block, {@code 8 - r} px lower than a branch, so a fallen
 * log of radius r touches the ground instead of floating over it. Nothing in the world changes (same blocks and states);
 * the client model ({@code TrunkModels}) moves the drawing by the same {@link #restingDrop}, and an upright child on a
 * lowered log stretches its arm down to the lowered center ({@link #armDrop}), as its part of the outline does here.
 *
 * <p>Cost: the shape is a pure function of a 29-bit key (radius, parent, the radius of the child on each side or 0, whether
 * the block and each horizontal child lies on the ground); the shapes of a key are built once and kept in a direct-mapped
 * table of {@value #CACHE_SIZE} entries, so a lookup reads the neighbor states and allocates nothing for a trunk without
 * ground under it (a miss builds the union of at most seven boxes once).
 */
public final class TrunkShapes {
	/** Entries of the shape table (a power of 2). */
	static final int CACHE_SIZE = 1 << 13;
	private static final Direction[] DIRECTIONS = Direction.values();
	private static final Entry[] CACHE = new Entry[CACHE_SIZE];
	private static final ThreadLocal<BlockPos.MutableBlockPos> SCRATCH = ThreadLocal.withInitial(BlockPos.MutableBlockPos::new);
	/** Bit of the key: the block lies on the ground (H1). */
	private static final int LYING = 1 << 24;
	/** First bit of the key for the horizontal children that lie on the ground (one per horizontal side, by 3D value - 2). */
	private static final int LYING_CHILD = 25;
	/** Longest chain of horizontal trunk blocks {@link #restingDrop} follows towards its end. */
	static final int MAX_CHAIN = 32;

	private record Entry(int key, VoxelShape outline, VoxelShape collision) {
	}

	private TrunkShapes() {
	}

	/** The outline of the trunk {@code state} at {@code pos} with its children in {@code level}. */
	public static VoxelShape outline(BlockState state, BlockGetter level, BlockPos pos) {
		return entry(key(state, level, pos)).outline;
	}

	/** The collision shape of the trunk {@code state} at {@code pos} with its children in {@code level}. */
	public static VoxelShape collision(BlockState state, BlockGetter level, BlockPos pos) {
		return entry(key(state, level, pos)).collision;
	}

	/** The outline of a key ({@link #key(int, Direction, int[])}). */
	static VoxelShape outline(int key) {
		return entry(key).outline;
	}

	/** The collision shape of a key. */
	static VoxelShape collision(int key) {
		return entry(key).collision;
	}

	/**
	 * The key of a trunk: radius - 1 (bits 0-2), the parent's {@link Direction#get3DDataValue()} (bits 3-5), for each side
	 * d the radius of the child on that side or 0 (3 bits from bit 6 + 3 · d), whether the block lies on the ground (bit 24)
	 * and for each horizontal side whether the child there lies on the ground (bit 25 + d - 2).
	 */
	static int key(BlockState state, BlockGetter level, BlockPos pos) {
		Direction parent = state.getValue(TrunkBlock.PARENT);
		int key = state.getValue(TrunkBlock.RADIUS) - 1 | parent.get3DDataValue() << 3;
		boolean lying = restingDrop(level, pos, state) > 0;
		if (lying) {
			key |= LYING;
		}
		BlockPos.MutableBlockPos n = SCRATCH.get();
		int cx = pos.getX() >> 4;
		int cz = pos.getZ() >> 4;
		Level world = level instanceof Level l ? l : null;
		for (Direction d : DIRECTIONS) {
			if (d == parent) {
				continue;
			}
			n.setWithOffset(pos, d);
			if (world != null && ((n.getX() >> 4) != cx || (n.getZ() >> 4) != cz) && !world.hasChunkAt(n)) {
				continue;
			}
			BlockState s = level.getBlockState(n);
			if (s.getBlock() instanceof TrunkBlock t && s.getValue(TrunkBlock.PARENT) == d.getOpposite() && t.drawsArm(s)) {
				key |= s.getValue(TrunkBlock.RADIUS) << 6 + 3 * d.get3DDataValue();
				// A horizontal child of a lying block lies too when it has ground under it (its chain runs through this block).
				if (lying && d.getAxis() != Direction.Axis.Y && t.liesOnGround() && ground(level.getBlockState(n.move(Direction.DOWN)))) {
					key |= 1 << LYING_CHILD + d.get3DDataValue() - 2;
				}
			}
		}
		return key;
	}

	/** The key of a trunk of the radius with the parent and the radius of the child on each side (by 3D data value, 0 = none). */
	static int key(int radius, Direction parent, int[] children) {
		int key = radius - 1 | parent.get3DDataValue() << 3;
		for (Direction d : DIRECTIONS) {
			if (d != parent) {
				key |= Math.clamp(children[d.get3DDataValue()], 0, TrunkBlock.MAX_RADIUS) << 6 + 3 * d.get3DDataValue();
			}
		}
		return key;
	}

	private static Entry entry(int key) {
		int i = key * 0x9E3779B9 >>> 32 - Integer.numberOfTrailingZeros(CACHE_SIZE);
		Entry e = CACHE[i];
		if (e != null && e.key == key) {
			return e;
		}
		// A miss: build the shapes of the key (pure function, so a racing thread builds the same) and keep them.
		e = build(key);
		CACHE[i] = e;
		return e;
	}

	private static Entry build(int key) {
		int radius = (key & 7) + 1;
		Direction parent = Direction.from3DDataValue(key >> 3 & 7);
		List<VoxelShape> outline = new ArrayList<>();
		List<VoxelShape> collision = new ArrayList<>();
		boolean lying = (key & LYING) != 0;
		VoxelShape own = part(parent, radius, radius, lying ? 8 - radius : 0);
		outline.add(own);
		if (collides(parent, radius)) {
			collision.add(own);
		}
		for (Direction d : DIRECTIONS) {
			int r = key >> 6 + 3 * d.get3DDataValue() & 7;
			if (r == 0) {
				continue;
			}
			VoxelShape arm;
			if (lying && d == Direction.UP) {
				// An upright child on a lying block reaches down to its lowered center.
				arm = part(d, r, 8 - radius, 0);
			} else {
				boolean low = d.getAxis() != Direction.Axis.Y && (key >> LYING_CHILD + d.get3DDataValue() - 2 & 1) != 0;
				arm = part(d, r, 0, low ? 8 - r : 0);
			}
			outline.add(arm);
			if (collides(d, r)) {
				collision.add(arm);
			}
		}
		return new Entry(key, union(outline), union(collision));
	}

	/** Whether a part of the radius along the axis of d collides: all but the twigs of radius 1 that are not upright. */
	static boolean collides(Direction d, int radius) {
		return radius > TrunkBlock.MIN_RADIUS || d.getAxis() == Direction.Axis.Y;
	}

	/**
	 * A box of the radius around the axis of d from the face of the block on side d to {@code past} px beyond the center (0 =
	 * a child's half arm, r = the own half arm with the core), {@code drop} px lower (H1: a lying horizontal part).
	 */
	static VoxelShape part(Direction d, int radius, int past, int drop) {
		double[] lo = {8 - radius, 8 - radius - drop, 8 - radius};
		double[] hi = {8 + radius, 8 + radius - drop, 8 + radius};
		int a = d.getAxis().ordinal();
		if (d.getAxisDirection() == Direction.AxisDirection.POSITIVE) {
			lo[a] = 8 - past;
			hi[a] = 16;
		} else {
			lo[a] = 0;
			hi[a] = 8 + past;
		}
		return Block.box(lo[0], lo[1], lo[2], hi[0], hi[1], hi[2]);
	}

	/**
	 * Step H1 of version 1.1: how many px a horizontal thin trunk is drawn and shaped lower because it lies on the ground (8
	 * - r, so it rests on the bottom of its block), or 0. It lies when it is a horizontal segment of a block that
	 * {@link TrunkBlock#liesOnGround()}, there is ground right below it ({@link #ground}) and its chain towards the parent
	 * does not hang from an upright stem: following the parents through horizontal trunks with ground under each, the chain
	 * ends at a block that is no trunk (the end of a log, a broken top, a lying full log), at two blocks pointing at each
	 * other (the base of a fallen log and its root stub, the collar of a windthrow), or after {@value #MAX_CHAIN} blocks;
	 * an upright trunk or full log, a horizontal trunk without ground under it or a flare or root on the way keep the branch
	 * where it is drawn in a crown. A neighbor in a chunk that is not loaded ends the chain. Reads only the world, so the
	 * server, the client and the model agree.
	 */
	public static int restingDrop(BlockGetter level, BlockPos pos, BlockState state) {
		return restingDrop(level, pos, state, pos);
	}

	/**
	 * {@link #restingDrop} for the block at {@code pos}, where the walk is bounded by the section of {@code anchor} (the
	 * block being meshed or shaped): it stops, taking the log as resting, when the next block leaves the section grown by one
	 * block. The chunk-meshing views read only the section grown by 2 blocks (Sodium; vanilla 16), and anything beyond reads
	 * as air there, so the rule must not look further for the server, the client and the model to agree.
	 */
	private static int restingDrop(BlockGetter level, BlockPos pos, BlockState state, BlockPos anchor) {
		if (!lies(state) || !ground(level.getBlockState(pos.below()))) {
			return 0;
		}
		int drop = 8 - state.getValue(TrunkBlock.RADIUS);
		Level world = level instanceof Level l ? l : null;
		BlockPos.MutableBlockPos at = pos.mutable();
		BlockPos.MutableBlockPos below = new BlockPos.MutableBlockPos();
		Direction p = state.getValue(TrunkBlock.PARENT);
		int minX = (anchor.getX() >> 4 << 4) - 1;
		int minY = (anchor.getY() >> 4 << 4) - 1;
		int minZ = (anchor.getZ() >> 4 << 4) - 1;
		for (int k = 0; k < MAX_CHAIN; k++) {
			at.move(p);
			if (at.getX() < minX || at.getX() > minX + 17 || at.getY() < minY || at.getY() > minY + 17 || at.getZ() < minZ
					|| at.getZ() > minZ + 17) {
				return drop;
			}
			if (world != null && !world.hasChunkAt(at)) {
				return drop;
			}
			BlockState s = level.getBlockState(at);
			if (!(s.getBlock() instanceof TrunkBlock)) {
				// The end of the chain, unless it is an upright full log (a thick stem the branch grows from).
				return s.hasProperty(RotatedPillarBlock.AXIS) && s.getValue(RotatedPillarBlock.AXIS) == Direction.Axis.Y ? 0 : drop;
			}
			Direction next = s.getValue(TrunkBlock.PARENT);
			if (!lies(s) || !ground(level.getBlockState(below.setWithOffset(at, Direction.DOWN)))) {
				return 0;
			}
			if (next == p.getOpposite()) {
				return drop;
			}
			p = next;
		}
		return drop;
	}

	/**
	 * Step H1: for an upright trunk standing on a lying one (parent down), how many px its arm into the parent reaches
	 * further down to the parent's lowered center ({@link #restingDrop} of the block below), or 0.
	 */
	public static int armDrop(BlockGetter level, BlockPos pos, BlockState state) {
		if (state.getValue(TrunkBlock.PARENT) != Direction.DOWN) {
			return 0;
		}
		BlockPos down = pos.below();
		return restingDrop(level, down, level.getBlockState(down), pos);
	}

	/** Whether the state is a horizontal segment of a thin trunk that can lie on the ground. */
	private static boolean lies(BlockState state) {
		return state.getBlock() instanceof TrunkBlock t && t.liesOnGround() && state.getValue(TrunkBlock.PARENT).getAxis() != Direction.Axis.Y;
	}

	/**
	 * Whether a block is ground a trunk can lie on: anything solid but leaves, wood, plants and fluids (as the support of
	 * lying deadwood in step F2, without the wood: a branch over another trunk is no log on the ground).
	 */
	static boolean ground(BlockState below) {
		return !below.isAir() && below.getFluidState().isEmpty() && !below.canBeReplaced() && !(below.getBlock() instanceof LeavesBlock)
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
