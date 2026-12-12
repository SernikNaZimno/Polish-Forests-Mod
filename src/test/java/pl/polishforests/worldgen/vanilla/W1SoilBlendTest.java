package pl.polishforests.worldgen.vanilla;

import static org.junit.jupiter.api.Assertions.assertArrayEquals;
import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNotEquals;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.util.ArrayList;
import java.util.Collections;
import java.util.HashSet;
import java.util.List;
import java.util.Random;
import java.util.Set;
import org.junit.jupiter.api.Test;
import pl.polishforests.worldgen.chunk.LooseCover;
import pl.polishforests.worldgen.chunk.PolandScale;
import pl.polishforests.worldgen.feature.plan.Ecotone;
import pl.polishforests.worldgen.feature.plan.ForestBlend;
import pl.polishforests.worldgen.habitat.HabitatBiome;
import pl.polishforests.worldgen.landscape.LandscapeScale;
import pl.polishforests.worldgen.landscape.Noise;
import pl.polishforests.worldgen.surface.Material;
import pl.polishforests.worldgen.surface.SoilBlend;
import pl.polishforests.worldgen.surface.SurfaceBuilder;

/**
 * Step W1S2 (docs/00 I.33 Q3-g, docs/04 DP-270): the soil of the world type "Default + Polish Forests" with the mod soils is
 * the same in every order of the chunks. A small world of {@value #SIDE} × {@value #SIDE} chunks with three forests of
 * different soils (a fresh pine forest on podzol, an oak-hornbeam forest on brown soil, an alder carr on muck) whose borders
 * wind across the chunks is given its soil chunk by chunk as the world does it at the end of TERRAIN
 * ({@link W1Soils#column}, {@link W1Soils#blend}, {@link W1Soils#blendTop}), in the raster order, the reversed order and
 * shuffled orders; the tops must be the same block for block. A reading of the neighbors' codes as the world held them
 * (unknown until the neighbor is generated) is order dependent, and the test sees it, so the test would catch a soil that
 * reads the state of other chunks again.
 */
class W1SoilBlendTest {
	private static final long SEED = 20261104L;
	private static final int SIDE = 6;
	private static final int RUN = 4;
	private static final double K = LandscapeScale.GAMEPLAY.local();
	private static final int PINE = VanillaForests.code(HabitatBiome.FRESH_PINE_FOREST);
	private static final int OAK = VanillaForests.code(HabitatBiome.OAK_HORNBEAM_FOREST);
	private static final int ALDER = VanillaForests.code(HabitatBiome.ALDER_CARR);
	private static final SurfaceBuilder SOIL = new SurfaceBuilder(new Noise(SEED).derive(VanillaForestWorld.SOIL_SALT).seed(),
			PolandScale.GAMEPLAY.vertical(), true, LooseCover.THIN, false);
	private static final ForestBlend FOREST_BLEND = new ForestBlend(SEED, K, W1SoilBlendTest::code);

	/** The habitat code of world column (x, z): bands of the three forests with winding borders, about 40 blocks wide. */
	static int code(int x, int z) {
		double v = x * 0.8 + z * 0.45 + 9 * Math.sin(z / 13.0) + 6 * Math.sin(x / 17.0);
		return switch (Math.floorMod((int) Math.floor(v / 40), 3)) {
			case 0 -> PINE;
			case 1 -> OAK;
			default -> ALDER;
		};
	}

	/** The top of every column of the world, the chunks given their soil in {@code order}, the codes seen by {@code codes}. */
	private static Material[] soil(List<int[]> order, CodesOf codes) {
		Material[] tops = new Material[SIDE * 16 * SIDE * 16];
		Set<Long> generated = new HashSet<>();
		for (int[] c : order) {
			generated.add(key(c[0], c[1]));
			int[] blend = W1Soils.blend(c[0], c[1], codes.of(generated), new boolean[256], K, FOREST_BLEND, SEED, SOIL);
			for (int i = 0; i < 256; i++) {
				int x = (c[0] << 4) + (i >> 4);
				int z = (c[1] << 4) + (i & 15);
				int code = code(x, z);
				Material[] column = W1Soils.column(code, SOIL.soilProfile(code, x, z), RUN, true);
				W1Soils.blendTop(column, blend[i], RUN, true);
				tops[x * SIDE * 16 + z] = column[0];
			}
		}
		return tops;
	}

	/** The codes the soil of a chunk sees, given the chunks generated before it and the chunk itself. */
	@FunctionalInterface
	private interface CodesOf {
		W1Soils.ColumnCodes of(Set<Long> generated);
	}

	/** The codes computed for every column, as {@code VanillaForestWorld.blendCodes} does (the world of W1S2). */
	private static final CodesOf COMPUTED = generated -> W1SoilBlendTest::code;

	/**
	 * The codes read from the chunks as they stand: a chunk not generated yet holds none (unknown), as a neighbor without its
	 * habitats would (the kind of reading W1S2 removes from the soil).
	 */
	private static final CodesOf READ = generated -> (x, z) -> generated.contains(key(x >> 4, z >> 4)) ? code(x, z) : Ecotone.UNKNOWN;

	private static long key(int cx, int cz) {
		return (long) cx << 32 | cz & 0xFFFF_FFFFL;
	}

	private static List<int[]> raster() {
		List<int[]> order = new ArrayList<>();
		for (int cx = 0; cx < SIDE; cx++) {
			for (int cz = 0; cz < SIDE; cz++) {
				order.add(new int[] {cx, cz});
			}
		}
		return order;
	}

	@Test
	void theSoilIsTheSameInEveryChunkOrder() {
		List<int[]> raster = raster();
		Material[] first = soil(raster, COMPUTED);
		List<int[]> reversed = new ArrayList<>(raster);
		Collections.reverse(reversed);
		assertArrayEquals(first, soil(reversed, COMPUTED), "reversed order");
		for (long shuffle = 1; shuffle <= 3; shuffle++) {
			List<int[]> order = new ArrayList<>(raster);
			Collections.shuffle(order, new Random(shuffle));
			assertArrayEquals(first, soil(order, COMPUTED), "shuffled order " + shuffle);
		}
	}

	@Test
	void aChunkAloneGetsTheSoilItGetsAmongItsNeighbors() {
		Material[] all = soil(raster(), COMPUTED);
		// Chunk (2, 3) first, before any neighbor: the same soil as after all of them in the raster order.
		Material[] alone = soil(List.of(new int[] {2, 3}), COMPUTED);
		for (int x = 32; x < 48; x++) {
			for (int z = 48; z < 64; z++) {
				assertEquals(all[x * SIDE * 16 + z], alone[x * SIDE * 16 + z], "column " + x + ", " + z);
			}
		}
	}

	@Test
	void theTestSeesASoilThatReadsTheNeighborsAsTheyStand() {
		List<int[]> raster = raster();
		List<int[]> reversed = new ArrayList<>(raster);
		Collections.reverse(reversed);
		// The harness detects an order dependence: the soil that reads its neighbors differs between the orders.
		assertFalse(java.util.Arrays.equals(soil(raster, READ), soil(reversed, READ)));
	}

	@Test
	void theTopsBlendAcrossTheBordersOfTheSoilsAndOfTheChunks() {
		Material[] tops = soil(raster(), COMPUTED);
		int blended = 0;
		int atChunkBorder = 0;
		for (int x = 16; x < (SIDE - 1) * 16; x++) {
			for (int z = 16; z < (SIDE - 1) * 16; z++) {
				int code = code(x, z);
				Material own = W1Soils.column(code, SOIL.soilProfile(code, x, z), RUN, true)[0];
				Material top = tops[x * SIDE * 16 + z];
				if (top != own) {
					blended++;
					if ((x & 15) == 0 || (x & 15) == 15 || (z & 15) == 0 || (z & 15) == 15) {
						atChunkBorder++;
					}
				}
			}
		}
		assertTrue(blended > 100, "columns with the top of the other soil: " + blended);
		assertTrue(atChunkBorder > 10, "blended columns at a chunk border (no seam stops the belt): " + atChunkBorder);
	}

	@Test
	void theBlendTakesTheOtherTopOnlyOverTheOwnTopAndNeverDropsSandIntoACave() {
		int packed = Material.PODZOL.ordinal() << 8 | Material.SAND.ordinal();
		Material[] column = {Material.PODZOL, Material.SAND};
		assertTrue(W1Soils.blendTop(column, packed, 2, false));
		assertEquals(Material.SAND, column[0]);
		Material[] lone = {Material.PODZOL};
		assertFalse(W1Soils.blendTop(lone, packed, 1, false), "a falling top on one block over a cave");
		assertEquals(Material.PODZOL, lone[0]);
		Material[] other = {Material.GRASS_BLOCK, Material.DIRT};
		assertFalse(W1Soils.blendTop(other, packed, 2, true), "the column does not hold the own top of the blend");
		assertFalse(W1Soils.blendTop(other, SoilBlend.KEEP, 2, true));
		assertNotEquals(Material.SAND, other[0]);
	}
}
