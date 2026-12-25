package pl.polishforests.block;

import java.util.ArrayList;
import java.util.List;
import net.minecraft.core.BlockPos;
import net.minecraft.core.Direction;
import net.minecraft.world.level.BlockGetter;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.block.Blocks;
import net.minecraft.world.level.block.LeavesBlock;
import net.minecraft.world.level.block.VegetationBlock;
import net.minecraft.world.level.block.state.BlockState;
import org.jspecify.annotations.Nullable;

/**
 * How the thin trunks, the roots and the root flares join, and the boxes a block of them is made of (decision I.50 of
 * docs/00: they join like fences). The outline and the collision ({@link TrunkShapes}) and the drawing ({@link TrunkMesh})
 * are built from the same boxes, so what the crosshair hits is what one sees.
 *
 * <p><b>The rule.</b> A block fills only its own 16 px: a core (a cube of its radius around the center) and an arm to every
 * neighbor it is joined with, up to the common face, where the neighbor's arm begins; both arms have the thinner of the two
 * radii, so nothing lies inside anything else. Joined are
 * <ul>
 * <li>a trunk with its parent and its children, whatever their radii (the tree itself);</li>
 * <li>any other two trunks or roots side by side when both are at least {@link #LINK_MIN} px thick (radius), as two fences.
 * Thinner ones do not: in a grown forest every fourth pair of touching branch blocks belongs to no common branch, nearly
 * all of them twigs of 1 px, and a rung between each would turn the crowns into lattices;</li>
 * <li>a root flare with the block it grows from and the flares growing from it: the block it grows from carries the start of
 * the flare from the common face to its own core.</li>
 * </ul>
 * Towards a parent that is no trunk (the ground, a full log, air after the parent is broken) a trunk goes on to the face of
 * its block, cut off with its rings; its free end, which otherwise is a tip r px past the center, goes on to the face when
 * a block closes it there (a wall in front of a beam, a torch on a post).
 *
 * <p><b>Lying trunks</b> ({@link TrunkShapes#restingDrop}) have their core on the bottom of the block. Two lying trunks and a
 * lying one beside a standing trunk (its child or not) join on the ground; a child that does not lie joins its lying
 * parent at its own height, with a step up from the parent's core. Other neighbors at two heights do not join. Which trunks
 * lie is looked up in the section of the block that asks, so at the border of two sections each goes on to the face at its
 * own height and draws its end there.
 *
 * <p>All this is a function of the block and its six neighbors, so a joint needs no block state (the saved worlds, the light
 * and the world generation do not know it): {@link #key} reads the neighbors into a number, {@link #boxes} makes the boxes
 * of a number. The boxes never overlap (a later part is cut by the earlier ones), so no two faces of a block lie on each
 * other.
 */
public final class TrunkJoints {
	/** Least radius (px) of two trunks that join although neither is the other's parent. */
	public static final int LINK_MIN = 3;

	// The kind of a block (bits 6-7 of the key).
	private static final int TRUNK = 0;
	private static final int LYING = 1;
	private static final int FIN = 2;
	private static final int FLAT_FIN = 3;
	/** The key of a flare growing from a trunk block (its start is open to the parent). */
	private static final int GROWN = 1 << 8;
	/** First bit of the sides in the key, 8 bits each: what it holds (3), a radius or a stage less 1 (3), {@link #OUTWARD}, {@link #OPEN}. */
	private static final int SIDES = 9;

	// What a side of a block holds.
	private static final int NONE = 0;
	/** An arm in the middle of the block. */
	private static final int ARM = 1;
	/** An arm on the bottom of the block (lying trunks). */
	private static final int LOW_ARM = 2;
	/** The trunk itself going on to the face, without a trunk behind it. */
	private static final int END = 3;
	/** The start of a root flare, or of a flat one, growing on that side. */
	private static final int FLARE = 4;
	private static final int FLAT_FLARE = 5;
	/** The root is towards that side (the bark runs away from the root), not on the other side of the block. */
	private static final int OUTWARD = 1 << 6;
	/** The neighbor goes on with the same section, so the end of the arm is not drawn. */
	private static final int OPEN = 1 << 7;

	private static final Direction[] DIRECTIONS = Direction.values();
	private static final ThreadLocal<BlockPos.MutableBlockPos> SCRATCH = ThreadLocal.withInitial(BlockPos.MutableBlockPos::new);

	private TrunkJoints() {
	}

	/**
	 * A box of a trunk block, px.
	 *
	 * @param open     sides (bits by {@link Direction#get3DDataValue}) on which the neighbor goes on with the same section
	 * @param radius   radius (a flare: the stage) of the part, which chooses its bark and the columns of the texture
	 * @param root     the way to the root along the part, against which the bark runs
	 * @param height   height of the axis of the part (8, a lying part: its radius)
	 * @param flare    whether the part belongs to a root flare (its texture lies on it as on a block)
	 * @param cut      whether the face on the root's side of the block shows the rings
	 * @param collides whether entities collide with the part
	 */
	public record Box(double x0, double y0, double z0, double x1, double y1, double z1, int open, int radius, Direction root,
			double height, boolean flare, boolean cut, boolean collides) {
		/** Where the face on side d lies, px. */
		public double at(Direction d) {
			return switch (d) {
				case DOWN -> y0;
				case UP -> y1;
				case NORTH -> z0;
				case SOUTH -> z1;
				case WEST -> x0;
				case EAST -> x1;
			};
		}

		private Box part(double ax, double ay, double az, double bx, double by, double bz) {
			return new Box(ax, ay, az, bx, by, bz, open, radius, root, height, flare, cut, collides);
		}
	}

	// ------------------------------------------------------------------ the neighbors

	/**
	 * What the block {@code state} at {@code pos} and its neighbors in {@code level} make of it: its radius and parent, whether
	 * it lies on the ground, and what each side holds. Neighbors in chunks that are not loaded count as air.
	 */
	public static long key(BlockState state, BlockGetter level, BlockPos pos) {
		Direction parent = state.getValue(TrunkBlock.PARENT);
		int r = state.getValue(TrunkBlock.RADIUS);
		int kind = kind(state);
		boolean overGround = kind == TRUNK && TrunkShapes.overGround(level, pos, state);
		if (overGround && TrunkShapes.restingDrop(level, pos, state, pos) > 0) {
			kind = LYING;
		}
		long key = r - 1 | parent.get3DDataValue() << 3 | kind << 6;
		Level world = level instanceof Level l ? l : null;
		int cx = pos.getX() >> 4;
		int cz = pos.getZ() >> 4;
		BlockPos.MutableBlockPos n = SCRATCH.get();
		for (Direction d : DIRECTIONS) {
			n.setWithOffset(pos, d);
			BlockState s = world != null && (n.getX() >> 4 != cx || n.getZ() >> 4 != cz) && !world.hasChunkAt(n)
					? Blocks.AIR.defaultBlockState() : level.getBlockState(n);
			int side = kind >= FIN ? flareSide(parent, d, s) : trunkSide(level, pos, state, r, parent, kind == LYING, overGround, d, n, s);
			if (kind >= FIN && d == parent && s.getBlock() instanceof TrunkBlock) {
				key |= GROWN;
			}
			key |= (long) side << SIDES + 8 * d.get3DDataValue();
		}
		return key;
	}

	private static int kind(BlockState state) {
		return state.getBlock() instanceof RootFlareBlock f && state.getValue(TrunkBlock.PARENT).getAxis() != Direction.Axis.Y
				? f.flat() ? FLAT_FIN : FIN : TRUNK;
	}

	private static int side(int what, int value, boolean outward, boolean open) {
		return what | value - 1 << 3 | (outward ? OUTWARD : 0) | (open ? OPEN : 0);
	}

	/** What side d of a lying flare with the parent holds: the flares and the trunks growing from it. */
	private static int flareSide(Direction parent, Direction d, BlockState s) {
		if (!(s.getBlock() instanceof TrunkBlock) || s.getValue(TrunkBlock.PARENT) != d.getOpposite()) {
			return NONE;
		}
		int kind = kind(s);
		if (kind >= FIN) {
			return side(kind == FIN ? FLARE : FLAT_FLARE, s.getValue(TrunkBlock.RADIUS), false, true);
		}
		// A trunk under the flare ends at its foot, and towards the block it grows from the flare alone goes on.
		return d == Direction.DOWN || d == parent ? NONE : side(ARM, s.getValue(TrunkBlock.RADIUS), false, true);
	}

	/** What side d of the trunk {@code own} of radius r at {@code pos} holds; {@code s} is its neighbor there, at {@code n}. */
	private static int trunkSide(BlockGetter level, BlockPos pos, BlockState own, int r, Direction parent, boolean lying,
			boolean overGround, Direction d, BlockPos n, BlockState s) {
		boolean toParent = d == parent;
		if (!(s.getBlock() instanceof TrunkBlock)) {
			return toParent || d == parent.getOpposite() && r >= LINK_MIN && closes(level, n, s, d) ? side(END, r, toParent, false) : NONE;
		}
		boolean toChild = s.getValue(TrunkBlock.PARENT) == d.getOpposite();
		int q = s.getValue(TrunkBlock.RADIUS);
		int kind = kind(s);
		if (kind >= FIN) {
			if (toChild) {
				return side(kind == FIN ? FLARE : FLAT_FLARE, q, false, true);
			}
			// A trunk growing from a flare; under a flare it ends at the foot (flareSide).
			return !toParent ? NONE : d == Direction.UP ? side(END, r, true, false) : side(ARM, r, true, true);
		}
		int a = Math.min(r, q);
		if (!toParent && !toChild && a < LINK_MIN) {
			return NONE;
		}
		// The bark runs away from the root; between two trunks that are no parent and child both blocks take the same way.
		boolean outward = toParent == toChild ? d.getAxisDirection() == Direction.AxisDirection.NEGATIVE : toParent;
		if (d.getAxis() == Direction.Axis.Y) {
			return side(ARM, a, outward, true);
		}
		boolean neighborOverGround = TrunkShapes.overGround(level, n, s);
		boolean oneSection = sameSection(pos, n);
		if (!oneSection && overGround && neighborOverGround) {
			// Whether a trunk over ground lies is looked up in the section of the block that asks (restingDrop), so of two blocks
			// in different sections neither knows how the other answers: each goes on to the face at its own height, with an end.
			return side(lying ? LOW_ARM : ARM, a, outward, false);
		}
		// Across a border both go by what both see, the ground under them: the one over ground counts as lying.
		boolean low = oneSection ? lying : overGround;
		boolean neighborLow = oneSection ? neighborOverGround && TrunkShapes.restingDrop(level, n, s, pos) > 0 : neighborOverGround;
		if (low == neighborLow) {
			return side(low ? LOW_ARM : ARM, a, outward, true);
		}
		if (low ? stands(level, n, s) : stands(level, pos, own)) {
			return side(LOW_ARM, a, outward, true);
		}
		return toParent || toChild ? side(ARM, a, outward, true) : NONE;
	}

	/** Whether the trunk stands on the bottom of its block with its whole radius (a lying trunk beside it can join it there). */
	private static boolean stands(BlockGetter level, BlockPos pos, BlockState state) {
		return state.getValue(TrunkBlock.PARENT) == Direction.DOWN && !(level.getBlockState(pos.below()).getBlock() instanceof TrunkBlock);
	}

	/**
	 * Whether the block at the free end of a trunk closes it: a wall with a whole face there (as for a fence), and on top of
	 * a post anything that stands on it but plants (a torch, a lantern, a pressure plate).
	 */
	private static boolean closes(BlockGetter level, BlockPos n, BlockState s, Direction d) {
		if (s.isAir() || s.canBeReplaced() || s.getBlock() instanceof LeavesBlock) {
			return false;
		}
		return d == Direction.UP ? !(s.getBlock() instanceof VegetationBlock) : s.isFaceSturdy(level, n, d.getOpposite());
	}

	private static boolean sameSection(BlockPos a, BlockPos b) {
		return a.getX() >> 4 == b.getX() >> 4 && a.getY() >> 4 == b.getY() >> 4 && a.getZ() >> 4 == b.getZ() >> 4;
	}

	// ------------------------------------------------------------------ the boxes

	/** The boxes of a block with the {@link #key}; none overlaps another and all lie in the block. */
	public static List<Box> boxes(long key) {
		int r = (int) (key & 7) + 1;
		Direction parent = Direction.from3DDataValue((int) (key >> 3 & 7));
		int kind = (int) (key >> 6 & 3);
		List<Box> out = new ArrayList<>();
		int done = 0;
		if (kind >= FIN) {
			fin(out, parent, r, kind == FLAT_FIN, (key & GROWN) != 0);
		} else {
			done = stem(out, key, parent, r, kind == LYING);
		}
		for (Direction d : DIRECTIONS) {
			int side = side(key, d);
			if (what(side) != NONE && what(side) < FLARE && (done & bit(d)) == 0) {
				arm(out, d, side, parent, kind, r);
			}
		}
		for (Direction d : DIRECTIONS) {
			for (Box b : flareStart(key, d)) {
				add(out, b);
			}
		}
		return List.copyOf(out);
	}

	/** Radius (px) of the arm of a block with the key towards side d, 0 without one. */
	public static int armRadius(long key, Direction d) {
		int side = side(key, d);
		return what(side) != NONE && what(side) < FLARE ? value(side) : 0;
	}

	/**
	 * How high (px) the trunk collides. The end that goes on to a torch, a button or a plate on a post does not: these are put
	 * where someone stands on the post, and the wood would rise into their feet and let them fall through.
	 */
	static double collisionTop(long key) {
		int side = side(key, Direction.UP);
		return what(side) == END && (key >> 3 & 7) != Direction.UP.get3DDataValue() ? 8 + value(side) : 16;
	}

	/**
	 * The start of the flare that grows on side d of a block with the key: the section of its first px drawn on through the
	 * common face to the center of this block (the foot and the fin on it), not yet cut by the other parts; empty without one.
	 */
	static List<Box> flareStart(long key, Direction d) {
		int side = side(key, d);
		if (what(side) < FLARE) {
			return List.of();
		}
		boolean flat = what(side) == FLAT_FLARE;
		int stage = value(side);
		Direction root = d.getOpposite();
		double foot = FlareProfile.footWidth(flat, stage) / 2;
		double top = FlareProfile.footTop(flat, stage, 0);
		Box start = turned(root, 8 - foot, 0, 8, 8 + foot, top, 16, bit(d), stage, false);
		if (flat) {
			return List.of(start);
		}
		double fin = FlareProfile.finWidth(false, stage) / 2;
		return List.of(start, turned(root, 8 - fin, top, 8, 8 + fin, FlareProfile.finTop(stage, 0), 16, bit(d), stage, false));
	}

	/**
	 * The parts with whose section the neighbor on side d goes on from the common face (an arm or the start of a flare); empty
	 * where it does not. They cover there what else of this block ends at the face.
	 */
	static List<Box> across(long key, Direction d) {
		int side = side(key, d);
		if (what(side) >= FLARE) {
			return flareStart(key, d);
		}
		return (side & OPEN) == 0 ? List.of() : List.of(armBox(d, side, Direction.from3DDataValue((int) (key >> 3 & 7)), (int) (key >> 6 & 3),
				(int) (key & 7) + 1));
	}

	private static int side(long key, Direction d) {
		return (int) (key >>> SIDES + 8 * d.get3DDataValue()) & 0xFF;
	}

	private static int what(int side) {
		return side & 7;
	}

	private static int value(int side) {
		return (side >> 3 & 7) + 1;
	}

	private static int bit(Direction d) {
		return 1 << d.get3DDataValue();
	}

	/**
	 * The core of a trunk, one box with the arms as thick as it along its own axis: a straight trunk has four faces. Not when
	 * an arm as thick as it leaves sideways: its corners would lie inside the long edges of that box, and single pixels
	 * along such an edge stay uncovered (docs/04, T-junctions). For the same reason a standing trunk is cut at the top of a
	 * lying one as thick as it that joins its foot. Returns the sides (bits) that need no arm of their own.
	 */
	private static int stem(List<Box> out, long key, Direction parent, int r, boolean lying) {
		boolean straight = true;
		boolean foot = false;
		for (Direction d : DIRECTIONS) {
			if (d.getAxis() != parent.getAxis()) {
				straight &= !flush(side(key, d), d, r, lying);
				foot |= !lying && what(side(key, d)) == LOW_ARM && value(side(key, d)) == r;
			}
		}
		double height = lying ? r : 8;
		double[] lo = {8 - r, height - r, 8 - r};
		double[] hi = {8 + r, height + r, 8 + r};
		int done = 0;
		int open = 0;
		boolean cut = false;
		for (Direction d : new Direction[] {parent, parent.getOpposite()}) {
			int side = side(key, d);
			if (!straight || !flush(side, d, r, lying) || (side & OUTWARD) != 0 != (d == parent)) {
				continue;
			}
			if (d.getAxisDirection() == Direction.AxisDirection.POSITIVE) {
				hi[d.getAxis().ordinal()] = 16;
			} else {
				lo[d.getAxis().ordinal()] = 0;
			}
			done |= bit(d);
			open |= (side & OPEN) != 0 ? bit(d) : 0;
			cut |= what(side) == END && d == parent;
		}
		Box stem = new Box(lo[0], lo[1], lo[2], hi[0], hi[1], hi[2], open, r, parent, height, false, cut, collides(parent, r));
		if (foot && straight) {
			out.add(stem.part(lo[0], lo[1], lo[2], hi[0], 2 * r, hi[2]));
			out.add(stem.part(lo[0], 2 * r, lo[2], hi[0], hi[1], hi[2]));
		} else {
			out.add(stem);
		}
		return done;
	}

	/** Whether a side of a trunk of radius r holds an arm whose faces lie in the planes of the trunk's own. */
	private static boolean flush(int side, Direction d, int r, boolean lying) {
		return switch (what(side)) {
			case ARM -> value(side) == r && (!lying || d.getAxis() == Direction.Axis.Y);
			case LOW_ARM -> value(side) == r && lying;
			case END -> value(side) == r;
			default -> false;
		};
	}

	/** The arm on side d, from the middle of the block to the face; at a core or a flare of another height with a step under it. */
	private static void arm(List<Box> out, Direction d, int side, Direction parent, int kind, int r) {
		Box arm = armBox(d, side, parent, kind, r);
		add(out, arm);
		if (d.getAxis() != Direction.Axis.Y && what(side) == ARM && kind != TRUNK) {
			int a = value(side);
			add(out, new Box(8 - a, 0, 8 - a, 8 + a, 8 + a, 8 + a, 0, a, Direction.DOWN, 8, false, false, arm.collides));
		}
	}

	private static Box armBox(Direction d, int side, Direction parent, int kind, int r) {
		int a = value(side);
		boolean upright = d.getAxis() == Direction.Axis.Y;
		double height = !upright && (what(side) == LOW_ARM || what(side) == END && kind == LYING) ? a : 8;
		double from = !upright ? 8 : kind == LYING ? r : kind == TRUNK ? 8 : 0;
		double[] lo = {8 - a, height - a, 8 - a};
		double[] hi = {8 + a, height + a, 8 + a};
		boolean positive = d.getAxisDirection() == Direction.AxisDirection.POSITIVE;
		lo[d.getAxis().ordinal()] = positive ? from : 0;
		hi[d.getAxis().ordinal()] = positive ? 16 : from;
		return new Box(lo[0], lo[1], lo[2], hi[0], hi[1], hi[2], (side & OPEN) != 0 ? bit(d) : 0, a, (side & OUTWARD) != 0 ? d
				: d.getOpposite(), height, false, what(side) == END && d == parent, collides(d, a));
	}

	/** Whether a part of the radius along the axis of d collides: all but the twigs of 1 px that are not upright (P1-h). */
	private static boolean collides(Direction d, int radius) {
		return radius > TrunkBlock.MIN_RADIUS || d.getAxis() == Direction.Axis.Y;
	}

	/** A lying flare: the steps of its foot and of the fin on it, those of one height as one box ({@link FlareProfile}). */
	private static void fin(List<Box> out, Direction parent, int stage, boolean flat, boolean grown) {
		int open = grown ? bit(parent) : 0;
		double foot = FlareProfile.footWidth(flat, stage) / 2;
		int n = FlareProfile.FOOT_SEGMENTS;
		for (int j = 0, e; j < n; j = e) {
			double top = FlareProfile.footTop(flat, stage, j);
			e = j + 1;
			while (e < n && FlareProfile.footTop(flat, stage, e) == top) {
				e++;
			}
			out.add(turned(parent, 8 - foot, 0, 16.0 * j / n, 8 + foot, top, 16.0 * e / n, open, stage, !grown));
		}
		if (flat) {
			return;
		}
		double fin = FlareProfile.finWidth(false, stage) / 2;
		int m = FlareProfile.FIN_SEGMENTS;
		for (int k = 0, e; k < m; k = e) {
			double bottom = FlareProfile.footTop(false, stage, k * n / m);
			double top = FlareProfile.finTop(stage, k);
			e = k + 1;
			while (e < m && FlareProfile.finTop(stage, e) == top && FlareProfile.footTop(false, stage, e * n / m) == bottom) {
				e++;
			}
			out.add(turned(parent, 8 - fin, bottom, 16.0 * k / m, 8 + fin, top, 16.0 * e / m, open, stage, !grown));
		}
	}

	/** A box of a flare given with the root to the north (z 0), turned to the root. */
	private static Box turned(Direction root, double x0, double y0, double z0, double x1, double y1, double z1, int open, int stage,
			boolean cut) {
		return switch (root) {
			case EAST -> new Box(16 - z1, y0, x0, 16 - z0, y1, x1, open, stage, root, 8, true, cut, true);
			case SOUTH -> new Box(16 - x1, y0, 16 - z1, 16 - x0, y1, 16 - z0, open, stage, root, 8, true, cut, true);
			case WEST -> new Box(z0, y0, 16 - x1, z1, y1, 16 - x0, open, stage, root, 8, true, cut, true);
			default -> new Box(x0, y0, z0, x1, y1, z1, open, stage, root, 8, true, cut, true);
		};
	}

	/** Adds what of the box no earlier box fills. */
	private static void add(List<Box> out, Box box) {
		List<Box> rest = List.of(box);
		for (Box there : List.copyOf(out)) {
			List<Box> next = new ArrayList<>();
			for (Box b : rest) {
				cut(b, there, next);
			}
			rest = next;
		}
		out.addAll(rest);
	}

	/** The parts of b outside of {@code there}: below and above it, then beside it along x, then along z. */
	private static void cut(Box b, Box there, List<Box> out) {
		if (b.x0 >= there.x1 || b.x1 <= there.x0 || b.y0 >= there.y1 || b.y1 <= there.y0 || b.z0 >= there.z1 || b.z1 <= there.z0) {
			out.add(b);
			return;
		}
		double y0 = Math.max(b.y0, there.y0);
		double y1 = Math.min(b.y1, there.y1);
		double x0 = Math.max(b.x0, there.x0);
		double x1 = Math.min(b.x1, there.x1);
		addPart(out, b, b.x0, b.y0, b.z0, b.x1, y0, b.z1);
		addPart(out, b, b.x0, y1, b.z0, b.x1, b.y1, b.z1);
		addPart(out, b, b.x0, y0, b.z0, x0, y1, b.z1);
		addPart(out, b, x1, y0, b.z0, b.x1, y1, b.z1);
		addPart(out, b, x0, y0, b.z0, x1, y1, Math.max(b.z0, there.z0));
		addPart(out, b, x0, y0, Math.min(b.z1, there.z1), x1, y1, b.z1);
	}

	private static void addPart(List<Box> out, Box b, double x0, double y0, double z0, double x1, double y1, double z1) {
		if (x0 < x1 && y0 < y1 && z0 < z1) {
			out.add(b.part(x0, y0, z0, x1, y1, z1));
		}
	}
}
