package pl.polishforests.block;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.util.ArrayList;
import java.util.HashMap;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Random;
import java.util.TreeMap;
import java.util.TreeSet;
import java.util.function.Predicate;
import net.minecraft.core.BlockPos;
import net.minecraft.core.Direction;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.Blocks;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.phys.AABB;
import net.minecraft.world.phys.BlockHitResult;
import net.minecraft.world.phys.Vec3;
import net.minecraft.world.phys.shapes.VoxelShape;
import org.junit.jupiter.api.BeforeAll;
import org.junit.jupiter.api.Test;
import pl.polishforests.worldgen.habitat.Species;
import pl.polishforests.worldgen.tree.AgeClass;
import pl.polishforests.worldgen.tree.CrownLayer;
import pl.polishforests.worldgen.tree.StandMap;
import pl.polishforests.worldgen.tree.TreeRequest;
import pl.polishforests.worldgen.tree.TreeShapePlan;
import pl.polishforests.worldgen.tree.TreeVoxels;

/**
 * The joints of the thin trunks, the roots and the root flares (decision I.50 of docs/00: they join like fences). A block
 * draws and shapes only what lies in its own 16 px, and both halves of a joint meet at the common face:
 * <ul>
 * <li><b>the hitbox is the drawing</b>: a ray through a scene enters the outline of the blocks exactly where it meets the
 * first drawn face ({@link TrunkMesh}, without the faces the game hides because of the block behind them), in the usual
 * joints and in random heaps of trunks, roots, flares and soil, half of them around the corner of a section;</li>
 * <li><b>nothing clips</b>: two faces that look the same way never cover each other, neither in one plane nor a hair apart
 * (the models of 1.0 reached 8 px into the parent, 0.01 px inside its faces), and faces in one plane meet at corners;</li>
 * <li><b>the rule of the fence</b>: a trunk joins its parent and its children, and every other trunk next to it when both are
 * at least {@link TrunkJoints#LINK_MIN} px thick, with an arm of the thinner radius;</li>
 * <li>the bark runs on over a joint, and a tree of the planner needs less than half of the faces of the old models.</li>
 * </ul>
 */
class TrunkJointsTest {
	private static final BlockPos O = new BlockPos(5, 70, 5);
	/** The last block of a section on every axis: a heap from here lies in eight sections. */
	private static final BlockPos CORNER = new BlockPos(15, 79, 15);
	private static final double PX = 1 / 16.0;
	/** Faces per block of the static models of 1.0. */
	private static final int OLD_FACES = 27;

	@BeforeAll
	static void registries() {
		GameRegistries.bootstrap();
	}

	private static TrunkBlock oak() {
		return ModBlocks.trunk(TreeTrunk.OAK);
	}

	// ------------------------------------------------------------------ the rule of the fence

	@Test
	void twoPostsSideBySideJoinLikeFences() {
		for (int r = 1; r <= 7; r++) {
			for (int q = 1; q <= 7; q++) {
				Map<BlockPos, BlockState> world = new HashMap<>();
				post(world, O, r);
				post(world, O.east(), q);
				AABB left = outline(world, O).bounds();
				AABB right = outline(world, O.east()).bounds();
				boolean joined = Math.min(r, q) >= TrunkJoints.LINK_MIN;
				String what = "r" + r + " beside r" + q;
				assertEquals(joined ? 1.0 : 0.5 + r * PX, left.maxX, 1e-9, what);
				assertEquals(joined ? 0.0 : 0.5 - q * PX, right.minX, 1e-9, what);
				if (joined) {
					// The arm has the thinner radius on both sides of the common face.
					int a = Math.min(r, q);
					assertEquals(box(8 - a, 8 - a, 8 + a, 8 + a), atFace(world, O, Direction.EAST), what);
					assertEquals(box(8 - a, 8 - a, 8 + a, 8 + a), atFace(world, O.east(), Direction.WEST), what);
				}
			}
		}
		assertEquals(3, TrunkJoints.LINK_MIN);
	}

	@Test
	void aBeamRestsOnItsPostAndAWallClosesIt() {
		Map<BlockPos, BlockState> world = new HashMap<>();
		// A post, and on it a beam that was placed against the block beside it: they are no parent and child.
		post(world, O, 4);
		world.put(O.above(), oak().state(4, Direction.WEST));
		assertEquals(1.0, outline(world, O).bounds().maxY, 1e-9);
		assertEquals(0.0, outline(world, O.above()).bounds().minY, 1e-9);
		// The free end of a beam goes on to the wall it faces, as a fence does; to leaves or over air it ends past the center.
		BlockPos end = O.above();
		assertEquals(0.5 + 4 * PX, outline(world, end).bounds().maxX, 1e-9);
		world.put(end.east(), Blocks.STONE.defaultBlockState());
		assertEquals(1.0, outline(world, end).bounds().maxX, 1e-9);
		world.put(end.east(), Blocks.OAK_LEAVES.defaultBlockState());
		assertEquals(0.5 + 4 * PX, outline(world, end).bounds().maxX, 1e-9);
		// A torch stands on a post, not over it.
		world.put(O.above(), Blocks.TORCH.defaultBlockState());
		assertEquals(1.0, outline(world, O).bounds().maxY, 1e-9);
		// The sides of a trunk do not reach for the ground of a slope.
		world.clear();
		post(world, O, 4);
		for (Direction d : Direction.Plane.HORIZONTAL) {
			world.put(O.relative(d), Blocks.DIRT.defaultBlockState());
		}
		assertEquals(new AABB(0.25, 0, 0.25, 0.75, 0.75, 0.75), outline(world, O).bounds());
	}

	/** Who stands on a post keeps standing there when a torch is put on it: the wood that goes on to the torch does not collide. */
	@Test
	void aTorchDoesNotRaiseThePostUnderWhoStandsOnIt() {
		for (int r = TrunkBlock.MIN_RADIUS; r <= TrunkBlock.MAX_RADIUS; r++) {
			Map<BlockPos, BlockState> world = new HashMap<>();
			post(world, O, r);
			AABB before = collision(world, O).bounds();
			assertEquals((8 + r) * PX, before.maxY, 1e-9, "r" + r);
			for (Block on : new Block[] {Blocks.TORCH, Blocks.STONE_BUTTON, Blocks.OAK_PRESSURE_PLATE, Blocks.RAIL}) {
				world.put(O.above(), on.defaultBlockState());
				assertEquals(before, collision(world, O).bounds(), on + " on r" + r);
				assertEquals(r < TrunkJoints.LINK_MIN ? before.maxY : 1, outline(world, O).bounds().maxY, 1e-9, on + " on r" + r);
			}
			// A trunk on the post is no such thing: the two are one.
			world.put(O.above(), oak().state(r, Direction.DOWN));
			assertEquals(1, collision(world, O).bounds().maxY, 1e-9, "r" + r);
		}
	}

	@Test
	void twigsJoinOnlyTheirOwnBranch() {
		Map<BlockPos, BlockState> world = new HashMap<>();
		// Two parallel twigs of one stem: a rung between them would turn a crown into a lattice.
		for (int dy = 0; dy <= 1; dy++) {
			world.put(O.offset(0, dy, 0), oak().state(5, Direction.DOWN));
			world.put(O.offset(1, dy, 0), oak().state(2, Direction.WEST));
		}
		AABB low = outline(world, O.east()).bounds();
		assertEquals(0.5 + 2 * PX, low.maxY, 1e-9);
		assertEquals(0.0, low.minX, 1e-9);
		// The stem holds both.
		assertEquals(1.0, outline(world, O).bounds().maxX, 1e-9);
	}

	@Test
	void brokenParentLeavesNoStubOutsideTheHitbox() {
		Map<BlockPos, BlockState> world = new HashMap<>();
		world.put(O.above(), oak().state(3, Direction.DOWN));
		// The parent is gone: the trunk still ends at the bottom of its own block, closed by its rings.
		List<TrunkMesh.Quad> quads = TrunkMesh.quads(key(world, O.above()));
		assertTrue(quads.stream().anyMatch(q -> q.face() == Direction.DOWN && q.bark() == 0 && q.cull() == Direction.DOWN), "no cut end");
		assertEquals(0.0, outline(world, O.above()).bounds().minY, 1e-9);
	}

	@Test
	void theTrunkCarriesItsRootFlareInItsOwnBlock() {
		for (RootFlare f : new RootFlare[] {RootFlare.OAK, RootFlare.SPRUCE}) {
			RootFlareBlock flare = ModBlocks.flare(f);
			for (int s = 1; s <= 7; s++) {
				for (Direction d : Direction.Plane.HORIZONTAL) {
					Map<BlockPos, BlockState> world = new HashMap<>();
					post(world, O, 5);
					world.put(O.above(), oak().state(5, Direction.DOWN));
					world.put(O.relative(d), flare.state(s, d.getOpposite()));
					String what = f + " stage " + s + " " + d;
					assertFalse(atFace(world, O, d).isEmpty(), what);
					assertEquals(atFace(world, O, d), atFace(world, O.relative(d), d.getOpposite()), what);
					sameSurface(world, what, new Random(s), 1500);
				}
			}
		}
	}

	/** A flare on the side of a trunk that goes on below it (a player's build): its start is closed from below too. */
	@Test
	void aFlareHighOnATrunkIsClosedFromBelow() {
		for (RootFlare f : new RootFlare[] {RootFlare.OAK, RootFlare.SPRUCE}) {
			for (int s = 1; s <= 7; s++) {
				for (int r = 1; r <= 7; r++) {
					Map<BlockPos, BlockState> world = new HashMap<>();
					post(world, O, r);
					world.put(O.above(), oak().state(r, Direction.DOWN));
					world.put(O.above().east(), ModBlocks.flare(f).state(s, Direction.WEST));
					sameSurface(world, f + " stage " + s + " on r" + r, new Random(s), 1500);
				}
			}
		}
	}

	/** Trunks along the ground over the border of two sections, from every end: closed on both sides, and one line. */
	@Test
	void aRailOnTheGroundRunsOnOverTheBorderOfASection() {
		for (int r = 1; r <= 7; r++) {
			for (Direction along : new Direction[] {Direction.EAST, Direction.SOUTH}) {
				for (int post = 1; post <= 3; post++) {
					for (boolean both : new boolean[] {false, true}) {
						// A post on the ground, a rail placed from it over the border, and (both) a second rail from a post at the other end.
						Map<BlockPos, BlockState> world = new HashMap<>();
						BlockPos first = CORNER.relative(along, -post);
						int length = 8;
						for (int k = -1; k <= length + 1; k++) {
							world.put(first.relative(along, k).below(), Blocks.DIRT.defaultBlockState());
						}
						post(world, first, 4);
						for (int k = 1; k <= length; k++) {
							world.put(first.relative(along, k), oak().state(r, both && k > post ? along : along.getOpposite()));
						}
						if (both) {
							post(world, first.relative(along, length + 1), 4);
						}
						String what = "r" + r + " " + along + " from a post " + post + " blocks before the border" + (both ? ", met by another" : "");
						AABB rail = outline(world, first.relative(along)).bounds();
						for (int k = 2; k <= length; k++) {
							AABB next = outline(world, first.relative(along, k)).bounds();
							assertEquals(rail.minY, next.minY, 1e-9, what + ": block " + k + " lies at another height");
							boolean meets = both && k == post + 1;
							if (!meets || r >= TrunkJoints.LINK_MIN) {
								assertEquals(0, next.min(along.getAxis()), 1e-9, what + ": a gap before block " + k);
								assertEquals(1, outline(world, first.relative(along, k - 1)).bounds().max(along.getAxis()), 1e-9, what + ": a gap after block "
										+ (k - 1));
							}
						}
						sameSurface(world, what, new Random(r), 1500);
					}
				}
			}
		}
	}

	// ------------------------------------------------------------------ the drawing and the hitbox

	/** The usual joints of a tree, in every direction and radius, and of trunks on the ground. */
	private static Map<String, Map<BlockPos, BlockState>> joints() {
		Map<String, Map<BlockPos, BlockState>> scenes = new LinkedHashMap<>();
		for (Direction p : Direction.values()) {
			Direction away = p.getOpposite();
			Direction side = p.getAxis() == Direction.Axis.Y ? Direction.EAST : Direction.UP;
			for (int r = 1; r <= 7; r++) {
				int thin = Math.max(1, r - 2);
				String at = " r" + r + " parent " + p;
				for (String name : new String[] {"tip", "straight", "taper", "elbow", "fork", "equal fork", "cross", "on a thin parent"}) {
					Map<BlockPos, BlockState> w = new HashMap<>();
					w.put(O, oak().state(r, p));
					w.put(O.relative(p), oak().state(name.equals("on a thin parent") ? thin : r, p));
					switch (name) {
						case "straight" -> w.put(O.relative(away), oak().state(r, p));
						case "taper" -> w.put(O.relative(away), oak().state(thin, p));
						case "elbow" -> w.put(O.relative(side), oak().state(r, side.getOpposite()));
						case "fork" -> {
							w.put(O.relative(away), oak().state(r, p));
							w.put(O.relative(side), oak().state(thin, side.getOpposite()));
						}
						case "equal fork" -> {
							w.put(O.relative(away), oak().state(r, p));
							w.put(O.relative(side), oak().state(r, side.getOpposite()));
						}
						case "cross" -> {
							for (Direction d : Direction.values()) {
								if (d != p) {
									w.put(O.relative(d), oak().state(r, d.getOpposite()));
								}
							}
						}
						default -> {
						}
					}
					scenes.put(name + at, w);
				}
			}
		}
		for (int r = 1; r <= 7; r++) {
			for (int q : new int[] {r, Math.max(1, r - 2)}) {
				for (String name : new String[] {"rail from a post", "rails around a post", "post beside a log", "limb of a log", "stub on a log"}) {
					scenes.put(name + " on the ground r" + r + " with r" + q, onTheGround(name, r, q));
				}
			}
		}
		return scenes;
	}

	/** Trunks of radius r and q lying and standing on level ground. */
	private static Map<BlockPos, BlockState> onTheGround(String name, int r, int q) {
		Map<BlockPos, BlockState> w = new HashMap<>();
		for (BlockPos p : BlockPos.betweenClosed(O.offset(-3, -1, -3), O.offset(3, -1, 3))) {
			w.put(p.immutable(), Blocks.DIRT.defaultBlockState());
		}
		switch (name) {
			case "rail from a post", "rails around a post" -> {
				w.put(O, oak().state(r, Direction.DOWN));
				w.put(O.above(), oak().state(r, Direction.DOWN));
				for (Direction d : name.equals("rail from a post") ? List.of(Direction.EAST) : Direction.Plane.HORIZONTAL.stream().toList()) {
					w.put(O.relative(d), oak().state(q, d.getOpposite()));
					w.put(O.relative(d, 2), oak().state(q, d.getOpposite()));
				}
			}
			default -> {
				for (int x = -1; x <= 1; x++) {
					w.put(O.offset(x, 0, 0), oak().state(r, Direction.WEST));
				}
				switch (name) {
					case "post beside a log" -> w.put(O.north(), oak().state(q, Direction.DOWN));
					case "limb of a log" -> w.put(O.north(), oak().state(q, Direction.SOUTH));
					default -> w.put(O.above(), oak().state(q, Direction.DOWN));
				}
			}
		}
		return w;
	}

	@Test
	void theHitboxIsTheDrawingAtEveryJoint() {
		Random random = new Random(1);
		joints().forEach((name, world) -> sameSurface(world, name, random, 400));
	}

	@Test
	void theHitboxIsTheDrawingInHeapsOfTrunksRootsAndFlares() {
		long inside = 0;
		for (int k = 0; k < 600; k++) {
			Random random = new Random(20261225L + k);
			inside += sameSurface(heap(random), "heap " + k, random, 250);
		}
		assertTrue(inside > 50_000, "the rays missed the heaps: " + inside);
	}

	@Test
	void facesThatLookTheSameWayNeverCoverEachOther() {
		Map<String, Map<BlockPos, BlockState>> scenes = joints();
		for (int k = 0; k < 600; k++) {
			scenes.put("heap " + k, heap(new Random(77 + k)));
		}
		List<String> bad = new ArrayList<>();
		scenes.forEach((name, world) -> {
			List<Face> faces = faces(world);
			for (int i = 0; i < faces.size(); i++) {
				for (int j = i + 1; j < faces.size(); j++) {
					Face a = faces.get(i);
					Face b = faces.get(j);
					// Closer than 0.2 px they fight in the depth buffer from some 50 blocks on.
					if (a.dir == b.dir && Math.abs(a.plane - b.plane) < 0.2 && a.overlap(b) > 1e-6) {
						bad.add(name + ": " + a + " and " + b);
					}
				}
			}
		});
		assertTrue(bad.isEmpty(), bad.size() + " pairs of faces clip, e.g.\n" + String.join("\n", bad.subList(0, Math.min(8, bad.size()))));
	}

	@Test
	void facesInOnePlaneMeetAtCorners() {
		List<String> bad = new ArrayList<>();
		joints().forEach((name, world) -> {
			List<Face> faces = faces(world);
			// Nobody sees the bottom of a trunk on the ground.
			faces.removeIf(f -> f.quad.cull() != null && world.getOrDefault(f.at.relative(f.dir), Blocks.AIR.defaultBlockState()).isSolidRender());
			for (Face a : faces) {
				for (Face b : faces) {
					if (a != b && a.dir == b.dir && Math.abs(a.plane - b.plane) < 1e-6 && a.cornerInsideEdgeOf(b)) {
						bad.add(name + ": a corner of " + a + " lies inside an edge of " + b);
					}
				}
			}
		});
		assertTrue(bad.isEmpty(), bad.size() + " T-junctions, e.g.\n" + String.join("\n", bad.subList(0, Math.min(8, bad.size()))));
	}

	@Test
	void nothingIsDrawnOutsideTheBlock() {
		for (int k = 0; k < 300; k++) {
			Map<BlockPos, BlockState> world = heap(new Random(5000 + k));
			world.forEach((p, s) -> {
				if (s.getBlock() instanceof TrunkBlock) {
					for (TrunkMesh.Quad q : TrunkMesh.quads(key(world, p))) {
						for (float c : q.xyz()) {
							assertTrue(c >= 0 && c <= 16, p + " " + s + ": a corner at " + c + " px");
						}
						for (float c : q.uv()) {
							assertTrue(c >= 0 && c <= 16, p + " " + s + ": texture at " + c + " px");
						}
						boolean edge = q.xyz()[q.face().getAxis().ordinal()] == (q.face().getAxisDirection() == Direction.AxisDirection.POSITIVE ? 16 : 0);
						assertEquals(edge ? q.face() : null, q.cull(), p + " " + s + ": only faces on the block's face are culled by the neighbor");
					}
				}
			});
		}
	}

	@Test
	void bothHalvesOfAJointAreEqual() {
		int joined = 0;
		for (int k = 0; k < 1500; k++) {
			Map<BlockPos, BlockState> world = heap(new Random(9000 + k));
			for (Map.Entry<BlockPos, BlockState> e : world.entrySet()) {
				for (Direction d : new Direction[] {Direction.UP, Direction.SOUTH, Direction.EAST}) {
					BlockPos n = e.getKey().relative(d);
					if (e.getValue().getBlock() instanceof TrunkBlock && world.getOrDefault(n, Blocks.AIR.defaultBlockState())
							.getBlock() instanceof TrunkBlock) {
						// What is open towards the neighbor is open there too, with the same section.
						String here = open(world, e.getKey(), d);
						String there = open(world, n, d.getOpposite());
						if (here.isEmpty() && there.isEmpty()) {
							continue;
						}
						joined++;
						if (fin(e.getValue()) || fin(world.get(n))) {
							continue; // a flare of a lower stage starts inside the end of the higher one
						}
						assertEquals(here, there, "heap " + k + " " + e.getKey() + " " + d + ": " + e.getValue() + " / " + world.get(n));
					}
				}
			}
		}
		assertTrue(joined > 2000, "too few joints: " + joined);
	}

	/**
	 * Two trunks in different sections cannot tell each other which of them lies ({@link TrunkShapes#restingDrop} looks no further
	 * than its own section): they go by what both see, so both reach the border or neither does, with the same section unless
	 * both are over ground.
	 */
	@Test
	void trunksOnBothSidesOfASectionBorderAgree() {
		// A branch over ground whose stem goes on below, seen from the other section as a log, and in line with it a trunk over a
		// hole: as a log and a trunk that hangs beside it they do not join, on neither side.
		Map<BlockPos, BlockState> scene = new HashMap<>();
		BlockPos b = new BlockPos(16, 70, 5);
		scene.put(b.below(), Blocks.DIRT.defaultBlockState());
		scene.put(b.offset(1, -1, 0), Blocks.DIRT.defaultBlockState());
		scene.put(b.offset(2, -2, 0), Blocks.DIRT.defaultBlockState());
		scene.put(b.offset(2, -1, 0), oak().state(4, Direction.DOWN));
		scene.put(b.offset(2, 0, 0), oak().state(4, Direction.DOWN));
		scene.put(b.east(), oak().state(4, Direction.EAST));
		scene.put(b, oak().state(4, Direction.EAST));
		scene.put(b.west(), oak().state(4, Direction.WEST));
		assertEquals("", atFace(scene, b, Direction.WEST));
		assertEquals("", atFace(scene, b.west(), Direction.EAST));
		// A post on the ground and a rail over a ditch from the post at its other end: the arm of the first post finds the rail.
		scene.clear();
		for (int x : new int[] {-1, 0, 1, 3, 4}) {
			scene.put(b.offset(x, -1, 0), Blocks.DIRT.defaultBlockState());
		}
		scene.put(b.west(), oak().state(4, Direction.DOWN));
		scene.put(b.east(4), oak().state(4, Direction.DOWN));
		for (int x = 0; x <= 3; x++) {
			scene.put(b.offset(x, 0, 0), oak().state(4, Direction.EAST));
		}
		assertEquals(box(4, 0, 12, 8), atFace(scene, b.west(), Direction.EAST));
		assertEquals(box(4, 0, 12, 8), atFace(scene, b, Direction.WEST));
		int pairs = 0;
		int equal = 0;
		for (int k = 0; k < 2500; k++) {
			Map<BlockPos, BlockState> world = heap(new Random(12000 + k));
			for (Map.Entry<BlockPos, BlockState> e : world.entrySet()) {
				for (Direction d : new Direction[] {Direction.UP, Direction.SOUTH, Direction.EAST}) {
					BlockPos p = e.getKey();
					BlockPos n = p.relative(d);
					BlockState s = world.getOrDefault(n, Blocks.AIR.defaultBlockState());
					if (!(e.getValue().getBlock() instanceof TrunkBlock) || !(s.getBlock() instanceof TrunkBlock) || fin(e.getValue()) || fin(s)
							|| oneSection(p, n)) {
						continue;
					}
					String what = "heap " + k + " " + p.toShortString() + " " + d + ": " + e.getValue() + " / " + s;
					pairs++;
					assertEquals(key(world, p), TrunkJoints.key(e.getValue(), TrunkWorlds.window(world, p), p), what);
					assertEquals(TrunkJoints.armRadius(key(world, p), d), TrunkJoints.armRadius(key(world, n), d.getOpposite()), what);
					if (!mayDiffer(world, p, n)) {
						equal++;
						assertEquals(open(world, p, d), open(world, n, d.getOpposite()), what);
						assertEquals(atArm(world, p, d), atArm(world, n, d.getOpposite()), what);
					}
				}
			}
		}
		assertTrue(pairs > 2000 && equal > 1500, "too few pairs: " + pairs + ", " + equal);
	}

	// ------------------------------------------------------------------ the bark

	@Test
	void theBarkRunsOnOverAJoint() {
		int edges = 0;
		for (Map.Entry<String, Map<BlockPos, BlockState>> scene : joints().entrySet()) {
			edges += barkRunsOn(scene.getValue(), scene.getKey());
		}
		assertTrue(edges > 1000, "no joints compared: " + edges);
		edges = 0;
		for (int k = 0; k < 600; k++) {
			edges += barkRunsOn(heap(new Random(300 + k)), "heap " + k);
		}
		assertTrue(edges > 1000, "no joints compared in the heaps: " + edges);
	}

	/**
	 * Compares the texture at the corners which the two halves of a joint share at the common face of their blocks: the tile
	 * ends there in one block and begins in the other, on the same px of the other axis. Returns the corners compared.
	 */
	private static int barkRunsOn(Map<BlockPos, BlockState> world, String what) {
		int corners = 0;
		List<Face> faces = faces(world);
		for (Face a : faces) {
			for (Face b : faces) {
				if (a.at.equals(b.at) || a.dir != b.dir || a.quad.bark() == 0 || Math.abs(a.plane - b.plane) > 1e-6
						|| a.at.distManhattan(b.at) != 1 || noChain(world, a.at, b.at) || underAFlare(world, a.at, b.at)) {
					continue;
				}
				List<int[]> shared = new ArrayList<>();
				for (int i = 0; i < 4; i++) {
					for (int j = 0; j < 4; j++) {
						if (a.corner(i).distanceTo(b.corner(j)) < 1e-6) {
							shared.add(new int[] {i, j});
						}
					}
				}
				if (shared.size() < 2 || a.quad.bark() != b.quad.bark()) {
					continue; // two parts that only touch, not the halves of a joint
				}
				for (int[] c : shared) {
					double du = Math.abs(a.quad.uv()[2 * c[0]] - b.quad.uv()[2 * c[1]]);
					double dv = Math.abs(a.quad.uv()[2 * c[0] + 1] - b.quad.uv()[2 * c[1] + 1]);
					assertTrue(Math.abs(du + dv - 16) < 1e-3 && Math.min(du, dv) < 1e-3, what + ": the bark of " + a + " and " + b + " is "
							+ du + ", " + dv + " px apart");
					corners++;
				}
			}
		}
		return corners;
	}

	/** No face lies inside the wood, where nobody sees it: neither the ends of a joint nor what other parts of a block cover. */
	@Test
	void nothingIsDrawnInsideTheWood() {
		Map<String, Map<BlockPos, BlockState>> scenes = joints();
		for (int k = 0; k < 600; k++) {
			scenes.put("heap " + k, heap(new Random(1200 + k)));
		}
		List<String> bad = new ArrayList<>();
		scenes.forEach((name, world) -> {
			for (Face f : faces(world)) {
				BlockPos behind = f.quad.cull() == null ? f.at : f.at.relative(f.dir);
				BlockState other = world.getOrDefault(behind, Blocks.AIR.defaultBlockState());
				if (!(other.getBlock() instanceof TrunkBlock) || underAFlare(world, f.at, behind)) {
					continue;
				}
				if (f.quad.cull() != null && (noChain(world, f.at, behind) || mayDiffer(world, f.at, behind))) {
					continue;
				}
				double covered = 0;
				for (TrunkJoints.Box b : TrunkJoints.boxes(key(world, behind))) {
					covered += f.coveredBy(behind, b);
				}
				if (covered > f.overlap(f) - 1e-6) {
					bad.add(name + ": " + f + " of " + world.get(f.at) + " towards " + other);
				}
			}
		});
		assertTrue(bad.isEmpty(), bad.size() + " faces inside the wood, e.g.\n" + String.join("\n", bad.subList(0, Math.min(12, bad.size()))));
	}

	// ------------------------------------------------------------------ whole trees

	@Test
	void treesOfThePlannerNeedFewFacesAndNoneClips() {
		TreeMap<String, String> report = new TreeMap<>();
		long wood = 0;
		long drawn = 0;
		for (Species s : new Species[] {Species.OAK, Species.BEECH, Species.SCOTS_PINE, Species.SPRUCE, Species.FIR, Species.BIRCH,
				Species.WHITE_WILLOW}) {
			for (AgeClass age : new AgeClass[] {AgeClass.POLE_STAGE, AgeClass.MATURE, AgeClass.OLD_GROWTH}) {
				TreeVoxels v = TreeShapePlan.plan(new TreeRequest(s, CrownLayer.CANOPY, age, 99, 40, 0, -80, null, null,
						StandMap.uniform(age, true)));
				Map<BlockPos, BlockState> world = new HashMap<>();
				for (int i = 0; i < v.woodCount(); i++) {
					world.put(O.offset(v.woodX(i), v.woodY(i), v.woodZ(i)), v.radius(i) < TreeVoxels.FULL
							? oak().state(v.radius(i), Direction.from3DDataValue(v.parent(i))) : Blocks.OAK_LOG.defaultBlockState());
				}
				List<Face> faces = faces(world);
				long thin = world.values().stream().filter(b -> b.getBlock() instanceof TrunkBlock).count();
				wood += thin;
				drawn += faces.size();
				report.put(s.id() + " " + age, String.format(Locale.ROOT, "%d blocks, %.1f faces each", thin, faces.size() / (double) thin));
				Map<String, List<Face>> planes = new HashMap<>();
				for (Face f : faces) {
					planes.computeIfAbsent(f.dir + " " + Math.round(f.plane * 1024), x -> new ArrayList<>()).add(f);
				}
				planes.values().forEach(list -> {
					for (int i = 0; i < list.size(); i++) {
						for (int j = i + 1; j < list.size(); j++) {
							assertTrue(list.get(i).overlap(list.get(j)) < 1e-6, s.id() + " " + age + ": " + list.get(i) + " and " + list.get(j));
							assertFalse(Math.abs(list.get(i).plane - list.get(j).plane) < 1e-6 && (list.get(i).cornerInsideEdgeOf(list.get(j))
									|| list.get(j).cornerInsideEdgeOf(list.get(i))), s.id() + " " + age + ": a corner of one of " + list.get(i) + " and "
									+ list.get(j) + " lies inside an edge of the other");
						}
					}
				});
				sameSurface(world, s.id() + " " + age, new Random(3), 3000);
			}
		}
		report.forEach((k, line) -> System.out.println("[joints] " + k + ": " + line));
		System.out.printf(Locale.ROOT, "[joints] %d blocks, %.1f faces per block (the models of 1.0: %d)%n", wood, drawn / (double) wood, OLD_FACES);
		assertTrue(drawn * 2 < wood * OLD_FACES, "faces per block: " + drawn / (double) wood);
	}

	// ------------------------------------------------------------------ helpers

	/** A post on the ground: a trunk with its parent below, dirt under it. */
	private static void post(Map<BlockPos, BlockState> world, BlockPos p, int r) {
		world.put(p, oak().state(r, Direction.DOWN));
		world.put(p.below(), Blocks.DIRT.defaultBlockState());
	}

	/**
	 * A heap of 3 × 3 × 3 blocks, half of them around the corner of a section: trunks of any radius and parent, roots, flares,
	 * soil, leaves and air.
	 */
	private static Map<BlockPos, BlockState> heap(Random random) {
		Map<BlockPos, BlockState> w = new LinkedHashMap<>();
		BlockPos from = random.nextBoolean() ? O : CORNER;
		for (BlockPos q : BlockPos.betweenClosed(from, from.offset(2, 2, 2))) {
			BlockPos p = q.immutable();
			double x = random.nextDouble();
			Direction any = Direction.values()[random.nextInt(6)];
			Direction level = Direction.from2DDataValue(random.nextInt(4));
			int r = 1 + random.nextInt(7);
			if (x < 0.42) {
				w.put(p, oak().state(r, any));
			} else if (x < 0.47) {
				w.put(p, ModBlocks.stripped(StrippedTrunk.BEECH).state(r, any));
			} else if (x < 0.52) {
				w.put(p, ModBlocks.treeRoot().state(r, any));
			} else if (x < 0.60) {
				w.put(p, ModBlocks.flare(random.nextBoolean() ? RootFlare.OAK : RootFlare.SPRUCE).state(r, random.nextInt(6) == 0 ? any : level));
			} else if (x < 0.72) {
				w.put(p, Blocks.DIRT.defaultBlockState());
			} else if (x < 0.75) {
				w.put(p, Blocks.OAK_LEAVES.defaultBlockState());
			}
		}
		return w;
	}

	private static boolean fin(BlockState s) {
		return s.getBlock() instanceof RootFlareBlock && s.getValue(TrunkBlock.PARENT).getAxis() != Direction.Axis.Y;
	}

	/**
	 * Whether the two are root flares of which not exactly one grows from the other: two that touch with their tips, which no
	 * joint holds, or two that name each other as the parent, which no tree and no player makes.
	 */
	private static boolean noChain(Map<BlockPos, BlockState> world, BlockPos p, BlockPos q) {
		return fin(world.get(p)) && fin(world.get(q)) && p.relative(world.get(p).getValue(TrunkBlock.PARENT)).equals(q)
				== q.relative(world.get(q).getValue(TrunkBlock.PARENT)).equals(p);
	}

	/** Whether one of the two lies on the other and one is a root flare: a trunk under the foot of a flare is no joint. */
	private static boolean underAFlare(Map<BlockPos, BlockState> world, BlockPos p, BlockPos q) {
		return p.getY() != q.getY() && (fin(world.get(p)) || fin(world.get(q)));
	}

	private static long key(Map<BlockPos, BlockState> world, BlockPos p) {
		return TrunkJoints.key(world.get(p), TrunkWorlds.getter(world), p);
	}

	private static VoxelShape outline(Map<BlockPos, BlockState> world, BlockPos p) {
		return TrunkShapes.outline(world.get(p), TrunkWorlds.getter(world), p);
	}

	private static VoxelShape collision(Map<BlockPos, BlockState> world, BlockPos p) {
		return TrunkShapes.collision(world.get(p), TrunkWorlds.getter(world), p);
	}

	private static String box(double a0, double b0, double a1, double b1) {
		return section(List.of(new double[] {a0, b0, a1, b1}));
	}

	/** The section of the outline of p at its face on side d, px ({@link #section}). */
	private static String atFace(Map<BlockPos, BlockState> world, BlockPos p, Direction d) {
		List<double[]> rects = new ArrayList<>();
		for (AABB a : outline(world, p).toAabbs()) {
			boolean touches = d.getAxisDirection() == Direction.AxisDirection.POSITIVE ? a.max(d.getAxis()) > 1 - 1e-9 : a.min(d.getAxis()) < 1e-9;
			if (touches) {
				Direction.Axis u = d.getAxis() == Direction.Axis.X ? Direction.Axis.Z : Direction.Axis.X;
				Direction.Axis v = d.getAxis() == Direction.Axis.Y ? Direction.Axis.Z : Direction.Axis.Y;
				rects.add(new double[] {16 * a.min(u), 16 * a.min(v), 16 * a.max(u), 16 * a.max(v)});
			}
		}
		return section(rects);
	}

	/** A union of rectangles (u0, v0, u1, v1) in one form, however it is cut: the largest strips of u with the same runs of v. */
	private static String section(List<double[]> rects) {
		TreeSet<Double> cuts = new TreeSet<>();
		rects.forEach(r -> {
			cuts.add(r[0]);
			cuts.add(r[2]);
		});
		StringBuilder out = new StringBuilder();
		String last = "";
		double from = 0;
		double at = 0;
		for (double u : cuts) {
			Double next = cuts.higher(u);
			double mid = next == null ? u : (u + next) / 2;
			List<double[]> runs = new ArrayList<>();
			rects.stream().filter(r -> next != null && r[0] < mid && r[2] > mid).sorted((a, b) -> Double.compare(a[1], b[1])).forEach(r -> {
				if (!runs.isEmpty() && r[1] <= runs.getLast()[1] + 1e-9) {
					runs.getLast()[1] = Math.max(runs.getLast()[1], r[3]);
				} else {
					runs.add(new double[] {r[1], r[3]});
				}
			});
			StringBuilder line = new StringBuilder();
			runs.forEach(v -> line.append(String.format(Locale.ROOT, " %.2f-%.2f", v[0], v[1])));
			if (!line.toString().equals(last)) {
				if (!last.isEmpty()) {
					out.append(String.format(Locale.ROOT, "[%.2f-%.2f:%s]", from, u, last));
				}
				last = line.toString();
				from = u;
			}
			at = u;
		}
		return last.isEmpty() ? out.toString() : out.append(String.format(Locale.ROOT, "[%.2f-%.2f:%s]", from, at, last)).toString();
	}

	/** The section of the parts of p that are open towards side d (joined with the neighbor there), px. */
	private static String open(Map<BlockPos, BlockState> world, BlockPos p, Direction d) {
		return parts(world, p, d, b -> (b.open() & 1 << d.get3DDataValue()) != 0);
	}

	/** The section of the arm of p on side d at the common face, px, without the flares that reach the face from other sides. */
	private static String atArm(Map<BlockPos, BlockState> world, BlockPos p, Direction d) {
		return parts(world, p, d, b -> !b.flare());
	}

	/** The section of those parts of p that reach its face on side d, px. */
	private static String parts(Map<BlockPos, BlockState> world, BlockPos p, Direction d, Predicate<TrunkJoints.Box> which) {
		List<double[]> rects = new ArrayList<>();
		for (TrunkJoints.Box b : TrunkJoints.boxes(key(world, p))) {
			if (b.at(d) == (d.getAxisDirection() == Direction.AxisDirection.POSITIVE ? 16 : 0) && which.test(b)) {
				rects.add(switch (d.getAxis()) {
					case X -> new double[] {b.z0(), b.y0(), b.z1(), b.y1()};
					case Y -> new double[] {b.x0(), b.z0(), b.x1(), b.z1()};
					case Z -> new double[] {b.x0(), b.y0(), b.x1(), b.y1()};
				});
			}
		}
		return section(rects);
	}

	/** A drawn face of a scene, in blocks. */
	private static final class Face {
		final BlockPos at;
		final TrunkMesh.Quad quad;
		final Direction dir;
		final double plane;
		final double[] min = {Double.MAX_VALUE, Double.MAX_VALUE, Double.MAX_VALUE};
		final double[] max = {-Double.MAX_VALUE, -Double.MAX_VALUE, -Double.MAX_VALUE};

		Face(BlockPos at, TrunkMesh.Quad q) {
			this.at = at;
			this.quad = q;
			this.dir = q.face();
			for (int i = 0; i < 4; i++) {
				Vec3 c = corner(i);
				double[] v = {16 * c.x, 16 * c.y, 16 * c.z};
				for (int k = 0; k < 3; k++) {
					min[k] = Math.min(min[k], v[k]);
					max[k] = Math.max(max[k], v[k]);
				}
			}
			int a = dir.getAxis().ordinal();
			assertEquals(min[a], max[a], 1e-6, "a face that is not flat: " + this);
			this.plane = min[a];
		}

		Vec3 corner(int i) {
			return new Vec3(at.getX() + quad.xyz()[3 * i] * PX, at.getY() + quad.xyz()[3 * i + 1] * PX, at.getZ() + quad.xyz()[3 * i + 2] * PX);
		}

		/** The common area of two faces of one direction, px². */
		double overlap(Face o) {
			double area = 1;
			for (int k = 0; k < 3; k++) {
				if (k != dir.getAxis().ordinal()) {
					area *= Math.max(0, Math.min(max[k], o.max[k]) - Math.max(min[k], o.min[k]));
				}
			}
			return area;
		}

		/** How much of the face the box of the block at p covers from in front, px². */
		double coveredBy(BlockPos p, TrunkJoints.Box b) {
			double[] lo = {16 * p.getX() + b.x0(), 16 * p.getY() + b.y0(), 16 * p.getZ() + b.z0()};
			double[] hi = {16 * p.getX() + b.x1(), 16 * p.getY() + b.y1(), 16 * p.getZ() + b.z1()};
			int a = dir.getAxis().ordinal();
			if (Math.abs((dir.getAxisDirection() == Direction.AxisDirection.POSITIVE ? lo[a] : hi[a]) - plane) > 1e-6) {
				return 0;
			}
			double area = 1;
			for (int k = 0; k < 3; k++) {
				if (k != a) {
					area *= Math.max(0, Math.min(max[k], hi[k]) - Math.max(min[k], lo[k]));
				}
			}
			return area;
		}

		boolean cornerInsideEdgeOf(Face o) {
			int t1 = (dir.getAxis().ordinal() + 1) % 3;
			int t2 = (dir.getAxis().ordinal() + 2) % 3;
			for (double u : new double[] {min[t1], max[t1]}) {
				for (double v : new double[] {min[t2], max[t2]}) {
					boolean onU = Math.abs(u - o.min[t1]) < 1e-6 || Math.abs(u - o.max[t1]) < 1e-6;
					boolean onV = Math.abs(v - o.min[t2]) < 1e-6 || Math.abs(v - o.max[t2]) < 1e-6;
					boolean inU = u > o.min[t1] + 1e-6 && u < o.max[t1] - 1e-6;
					boolean inV = v > o.min[t2] + 1e-6 && v < o.max[t2] - 1e-6;
					if (onU && inV || onV && inU) {
						return true;
					}
				}
			}
			return false;
		}

		/** The distance along the ray to the front of the face, or infinity. */
		double hit(Vec3 from, Vec3 dirn) {
			int a = dir.getAxis().ordinal();
			double[] o = {16 * from.x, 16 * from.y, 16 * from.z};
			double[] d = {16 * dirn.x, 16 * dirn.y, 16 * dirn.z};
			if (d[a] * (dir.getAxisDirection() == Direction.AxisDirection.POSITIVE ? 1 : -1) >= 0) {
				return Double.POSITIVE_INFINITY;
			}
			double t = (plane - o[a]) / d[a];
			if (t <= 0) {
				return Double.POSITIVE_INFINITY;
			}
			for (int k = 0; k < 3; k++) {
				if (k != a) {
					double c = o[k] + t * d[k];
					if (c < min[k] || c > max[k]) {
						return Double.POSITIVE_INFINITY;
					}
				}
			}
			return t;
		}

		@Override
		public String toString() {
			return String.format(Locale.ROOT, "%s %s at %.2f (%.2f %.2f %.2f)-(%.2f %.2f %.2f) bark %d", at.toShortString(), dir, plane, min[0],
					min[1], min[2], max[0], max[1], max[2], quad.bark());
		}
	}

	/** The faces the game draws: those of the mesh without the ones it takes for hidden by the trunk behind them. */
	private static List<Face> faces(Map<BlockPos, BlockState> world) {
		List<Face> out = new ArrayList<>();
		world.forEach((p, s) -> {
			if (s.getBlock() instanceof TrunkBlock) {
				for (TrunkMesh.Quad q : TrunkMesh.quads(key(world, p))) {
					BlockState behind = q.cull() == null ? null : world.get(p.relative(q.cull()));
					if (behind == null || !(behind.getBlock() instanceof TrunkBlock) || Block.shouldRenderFace(s, behind, q.cull())) {
						out.add(new Face(p, q));
					}
				}
			}
		});
		return out;
	}

	/**
	 * Whether the two lie in different sections and both over ground: each decides for itself then whether it lies, so their
	 * ends may differ and both are drawn ({@link TrunkShapes#restingDrop}).
	 */
	private static boolean mayDiffer(Map<BlockPos, BlockState> world, BlockPos p, BlockPos q) {
		return !oneSection(p, q) && TrunkShapes.overGround(TrunkWorlds.getter(world), p, world.get(p))
				&& TrunkShapes.overGround(TrunkWorlds.getter(world), q, world.get(q));
	}

	private static boolean oneSection(BlockPos p, BlockPos q) {
		return p.getX() >> 4 == q.getX() >> 4 && p.getY() >> 4 == q.getY() >> 4 && p.getZ() >> 4 == q.getZ() >> 4;
	}

	/**
	 * Shoots rays through the scene: each enters the outline of its trunks exactly at the first face drawn there, and a ray
	 * that misses the outline meets no face. Returns the rays that hit.
	 */
	private static long sameSurface(Map<BlockPos, BlockState> world, String what, Random random, int rays) {
		List<Face> faces = faces(world);
		Map<BlockPos, VoxelShape> shapes = new HashMap<>();
		world.forEach((p, s) -> {
			if (s.getBlock() instanceof TrunkBlock) {
				shapes.put(p, outline(world, p));
			}
		});
		Map<BlockPos, List<Face>> byBlock = new HashMap<>();
		faces.forEach(f -> byBlock.computeIfAbsent(f.at, x -> new ArrayList<>()).add(f));
		List<BlockPos> blocks = new ArrayList<>(shapes.keySet());
		blocks.sort(null);
		if (blocks.isEmpty()) {
			return 0;
		}
		long hits = 0;
		for (int k = 0; k < rays; k++) {
			// Aim at a point of a drawn part, from a point outside the scene.
			BlockPos b = blocks.get(random.nextInt(blocks.size()));
			List<TrunkJoints.Box> boxes = TrunkJoints.boxes(key(world, b));
			TrunkJoints.Box part = boxes.get(random.nextInt(boxes.size()));
			Vec3 aim = new Vec3(b.getX() + PX * lerp(random, part.x0(), part.x1()), b.getY() + PX * lerp(random, part.y0(), part.y1()),
					b.getZ() + PX * lerp(random, part.z0(), part.z1()));
			Vec3 dir = new Vec3(random.nextGaussian(), random.nextGaussian(), random.nextGaussian()).normalize();
			Vec3 from = aim.subtract(dir.scale(80));
			Vec3 to = aim.add(dir.scale(80));
			double shape = Double.POSITIVE_INFINITY;
			double drawn = Double.POSITIVE_INFINITY;
			Face first = null;
			List<Face> near = new ArrayList<>();
			for (BlockPos p : blocks) {
				double rx = p.getX() + 0.5 - from.x;
				double ry = p.getY() + 0.5 - from.y;
				double rz = p.getZ() + 0.5 - from.z;
				double along = rx * dir.x + ry * dir.y + rz * dir.z;
				if (rx * rx + ry * ry + rz * rz - along * along > 0.76) {
					continue; // farther from the ray than half the diagonal of a block
				}
				BlockHitResult hit = shapes.get(p).clip(from, to, p);
				if (hit != null) {
					shape = Math.min(shape, hit.getLocation().distanceTo(from));
				}
				for (Face f : byBlock.getOrDefault(p, List.of())) {
					near.add(f);
					double t = f.hit(from, dir);
					if (t < drawn) {
						drawn = t;
						first = f;
					}
				}
			}
			if (Double.isInfinite(shape) && Double.isInfinite(drawn)) {
				continue;
			}
			hits++;
			double off = Math.abs(shape - drawn) * 16;
			if (!(off < 0.02) && !grazes(from, dir, Math.min(shape, drawn), near)) {
				throw new AssertionError(String.format(Locale.ROOT, "%s: the hitbox and the drawing are %.2f px apart; outline at %.4f, drawing at"
						+ " %.4f (%s), ray from %s to %s%n%s", what, off, shape, drawn, first, from, dir, world));
			}
		}
		return hits;
	}

	/** Whether the ray passes within a hair of an edge of a face where it meets the scene (rounding decides there). */
	private static boolean grazes(Vec3 from, Vec3 dir, double t, List<Face> faces) {
		Vec3 p = from.add(dir.scale(t));
		double[] c = {16 * p.x, 16 * p.y, 16 * p.z};
		for (Face f : faces) {
			int near = 0;
			boolean on = true;
			for (int k = 0; k < 3; k++) {
				boolean edge = Math.abs(c[k] - f.min[k]) < 0.005 || Math.abs(c[k] - f.max[k]) < 0.005;
				near += edge ? 1 : 0;
				on &= c[k] > f.min[k] - 0.005 && c[k] < f.max[k] + 0.005;
			}
			if (on && near >= 2) {
				return true;
			}
		}
		return false;
	}

	private static double lerp(Random random, double a, double b) {
		return a + (b - a) * random.nextDouble();
	}
}
