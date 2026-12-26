package pl.polishforests.block;

import java.util.ArrayList;
import java.util.List;
import net.minecraft.core.Direction;
import org.jspecify.annotations.Nullable;

/**
 * The faces a thin trunk, a root or a root flare draws (decision I.50 of docs/00): those of the boxes of {@link TrunkJoints}
 * that can be seen. A face is left out where the neighbor goes on with the same section and where other parts cover it
 * whole; one covered in part is drawn whole (its hidden part lies inside the wood, no other face lies on it).
 *
 * <p>The bark lies on a trunk as on a vanilla log: one tile over the 16 px of a block, its last row at the root's side, so
 * the bark runs on from block to block and the variants of a bark (the same first and last rows) join without a seam. Each
 * of the four sides shows another strip of the tile ({@link #OFFSETS}). The rings show where a trunk is cut off at a block
 * that is no trunk, bark on the tips (a living tip has no rings). A flare wears its bark as a block does, turned with it.
 */
public final class TrunkMesh {
	/**
	 * Left edge of the strip of bark (u, px) on each side, by radius 1-7, in the order around a standing trunk in which the
	 * bark goes on over the corner: north, west, south, east (the right edge of a face seen from outside meets the left edge
	 * of the next). Up to r = 2 the bark wraps around the trunk (r = 2: the whole 16 px tile). Wider trunks cannot show four
	 * different strips, so the offsets spread over 0…16 − 2r with the most different ones on neighboring sides and the bark
	 * going on over some corners (r = 3: north to west and east to north). The same strip on every side would repeat each
	 * motif four times around the trunk (V1 review, choice V1-j); tools/art measures rings at the block period on exactly
	 * these strips (texlib.TRUNK_OFFSETS, kept equal by checkArt).
	 */
	public static final int[][] OFFSETS = {
			{4, 6, 8, 10},   // r 1: 8 px of bark around the trunk, continuous over three corners
			{0, 4, 8, 12},   // r 2: the whole tile around the trunk
			{0, 6, 3, 10},   // r 3
			{0, 8, 2, 6},    // r 4
			{0, 6, 2, 4},    // r 5
			{0, 4, 1, 3},    // r 6
			{0, 2, 0, 1},    // r 7: only 0…2 px of freedom
	};

	private static final Direction[] DIRECTIONS = Direction.values();
	/** The sides around a trunk in the order of {@link #OFFSETS}, by the way to its root (3D data value). */
	private static final Direction[][] AROUND = {
			{Direction.NORTH, Direction.WEST, Direction.SOUTH, Direction.EAST},
			{Direction.SOUTH, Direction.WEST, Direction.NORTH, Direction.EAST},
			{Direction.UP, Direction.WEST, Direction.DOWN, Direction.EAST},
			{Direction.UP, Direction.EAST, Direction.DOWN, Direction.WEST},
			{Direction.UP, Direction.SOUTH, Direction.DOWN, Direction.NORTH},
			{Direction.UP, Direction.NORTH, Direction.DOWN, Direction.SOUTH},
	};
	/** The right and the upper edge of a face as vanilla lays a texture on it, seen from outside, by the face (3D data value). */
	private static final Direction[] RIGHT = {Direction.EAST, Direction.EAST, Direction.WEST, Direction.EAST, Direction.SOUTH, Direction.NORTH};
	private static final Direction[] UPPER = {Direction.SOUTH, Direction.NORTH, Direction.UP, Direction.UP, Direction.UP, Direction.UP};

	/**
	 * A face: its side, the side whose neighbor can hide it (a face on the edge of the block, else null), its bark (0 the
	 * rings, else the radius or the stage of its part), the corners in px (upper left, lower left, lower right, upper right
	 * seen from outside) and the texture there in px of the tile.
	 */
	public record Quad(Direction face, @Nullable Direction cull, int bark, float[] xyz, float[] uv) {
	}

	private TrunkMesh() {
	}

	/** The faces of a block with the {@link TrunkJoints#key}. */
	public static List<Quad> quads(long key) {
		List<TrunkJoints.Box> boxes = TrunkJoints.boxes(key);
		List<Quad> out = new ArrayList<>();
		for (TrunkJoints.Box b : boxes) {
			for (Direction f : DIRECTIONS) {
				boolean edge = b.at(f) == (f.getAxisDirection() == Direction.AxisDirection.POSITIVE ? 16 : 0);
				if (edge && (b.open() & 1 << f.get3DDataValue()) != 0) {
					continue;
				}
				if (!covered(b, f, edge ? TrunkJoints.across(key, f) : boxes, edge)) {
					out.add(quad(b, f, edge));
				}
			}
		}
		return List.copyOf(out);
	}

	/** Whether the other parts (none overlaps another) cover the whole face f of b. */
	private static boolean covered(TrunkJoints.Box b, Direction f, List<TrunkJoints.Box> others, boolean edge) {
		double left = area(b, b, f);
		for (TrunkJoints.Box o : others) {
			if (edge || o.at(f.getOpposite()) == b.at(f)) {
				left -= area(b, o, f);
			}
		}
		return left <= 0;
	}

	/** The common area of two boxes seen along the axis of f, px². */
	private static double area(TrunkJoints.Box a, TrunkJoints.Box b, Direction f) {
		Direction r = RIGHT[f.get3DDataValue()];
		Direction u = UPPER[f.get3DDataValue()];
		return common(a, b, r) * common(a, b, u);
	}

	private static double common(TrunkJoints.Box a, TrunkJoints.Box b, Direction d) {
		Direction hi = d.getAxisDirection() == Direction.AxisDirection.POSITIVE ? d : d.getOpposite();
		Direction lo = hi.getOpposite();
		return Math.max(0, Math.min(a.at(hi), b.at(hi)) - Math.max(a.at(lo), b.at(lo)));
	}

	private static Quad quad(TrunkJoints.Box b, Direction f, boolean edge) {
		Direction r = RIGHT[f.get3DDataValue()];
		Direction u = UPPER[f.get3DDataValue()];
		float[] xyz = new float[12];
		float[] uv = new float[8];
		for (int i = 0; i < 4; i++) {
			double[] p = new double[3];
			p[f.getAxis().ordinal()] = b.at(f);
			p[r.getAxis().ordinal()] = b.at(i < 2 ? r.getOpposite() : r);
			p[u.getAxis().ordinal()] = b.at(i == 0 || i == 3 ? u : u.getOpposite());
			for (int k = 0; k < 3; k++) {
				xyz[3 * i + k] = (float) p[k];
			}
			texture(b, f, p, uv, 2 * i);
		}
		return new Quad(f, edge ? f : null, b.cut() && edge && f == b.root() ? 0 : b.radius(), xyz, uv);
	}

	/** The px of the tile at the point p of the face f of b. */
	private static void texture(TrunkJoints.Box b, Direction f, double[] p, float[] uv, int at) {
		Direction root = b.root();
		if (b.flare()) {
			// As on a block with the root to the north.
			double x = p[0];
			double z = p[2];
			double[] t = switch (root) {
				case EAST -> new double[] {z, p[1], 16 - x};
				case SOUTH -> new double[] {16 - x, p[1], 16 - z};
				case WEST -> new double[] {16 - z, p[1], x};
				default -> p;
			};
			Direction g = f.getAxis() == Direction.Axis.Y ? f : switch (root) {
				case EAST -> f.getCounterClockWise();
				case SOUTH -> f.getOpposite();
				case WEST -> f.getClockWise();
				default -> f;
			};
			uv[at] = (float) (8 + along(RIGHT[g.get3DDataValue()], t, 8));
			uv[at + 1] = (float) (8 - along(UPPER[g.get3DDataValue()], t, 8));
		} else if (f.getAxis() == root.getAxis()) {
			// The ends: the middle of the tile on the middle of the trunk.
			uv[at] = (float) (8 + along(RIGHT[f.get3DDataValue()], p, b.height()));
			uv[at + 1] = (float) (8 - along(UPPER[f.get3DDataValue()], p, b.height()));
		} else {
			Direction[] around = AROUND[root.get3DDataValue()];
			int side = 0;
			while (around[side] != f) {
				side++;
			}
			// The next side around the trunk lies to the right.
			uv[at] = (float) (OFFSETS[b.radius() - 1][side] + b.radius() + along(around[side + 1 & 3], p, b.height()));
			uv[at + 1] = (float) (8 + along(root, p, 8));
		}
	}

	/** How far (px) the point lies from the axis of a part towards d; {@code height} is the height of the axis. */
	private static double along(Direction d, double[] p, double height) {
		return d.getStepX() * (p[0] - 8) + d.getStepY() * (p[1] - height) + d.getStepZ() * (p[2] - 8);
	}
}
