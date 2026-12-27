package pl.polishforests.worldgen.chunk;

import com.mojang.serialization.Codec;
import com.mojang.serialization.DataResult;
import com.mojang.serialization.codecs.RecordCodecBuilder;
import java.util.stream.IntStream;
import pl.polishforests.worldgen.habitat.Habitat;
import pl.polishforests.worldgen.habitat.HabitatBiome;

/**
 * Habitats of one chunk (docs/03-m2-biomy.md §8.3), computed in {@code fill()} and kept as a Fabric attachment of
 * the chunk until its last generation stage ({@code spawnOriginalMobs}). The vegetation dispatchers read it instead of
 * sampling the model again. The attachment is persistent ({@link #CODEC}), so a proto-chunk saved between TERRAIN and
 * FEATURES (the player moves away and comes back, the server stops) keeps it; full chunks no longer hold it. Columns are
 * indexed {@code x * 16 + z} (local coordinates).
 *
 * <p>The arrays are not copied and must not be modified after construction.
 *
 * @param codes        habitat code of each column ({@link Habitat})
 * @param top          Y of the top ground block of each column
 * @param water        Y of the top water block of each column, or {@link #NO_WATER}
 * @param oceanicity   oceanicity O at the chunk center (practically constant over a chunk, §9)
 * @param mountainInfluence mountain influence P at the chunk center
 * @param structures   vegetation mask of the structure pieces near each column ({@code StructureGround}: distance to
 *                     the nearest building piece in the high nibble, to any piece in the low nibble), or
 *                     {@link #NO_STRUCTURES}
 * @param caveOpened   the columns whose top ground block a cave entrance took away (step J1), one bit per column
 *                     (4 longs), or {@link #NO_CAVES}; the planners of wood on the ground treat their ground as unknown
 * @param blocked      the columns on which the mod places no vegetation (step W1, the world type "Default + Polish
 *                     Forests": a vanilla biome, a slope too steep or a top without soil), one bit per column (4 longs), or
 *                     {@link #NONE_BLOCKED}; their codes still tell the forest edges what lies beyond them
 * @param openTrees    the blocked columns on which the tree stand of the mod still plants (step DR4-lite: the vanilla plains,
 *                     sunflower plains, meadows and groves of the world type "Default + Polish Forests" on soil and not too
 *                     steep), one bit per column (4 longs), or {@link #NO_OPEN_TREES}; no other feature of the mod places
 *                     anything on them
 * @param version      the version of the rules they come from ({@link #VERSION}; 0 in a save of 1.0, which wrote none): the
 *                     world type "Default + Polish Forests" computes the {@link #outdated} ones of a saved chunk again before
 *                     its decoration (DP-225, {@code VanillaForestWorld.renew})
 */
public record ChunkHabitats(int[] codes, short[] top, short[] water, float oceanicity, float mountainInfluence,
		byte[] structures, long[] caveOpened, long[] blocked, long[] openTrees, int version) {
	/**
	 * The {@link #version} of the habitats computed now. It goes up when the world type "Default + Polish Forests" gives
	 * another code or mask to the same terrain (trees for one more biome, another forest of a biome; {@code VanillaForests}),
	 * so that the chunks saved with their terrain only do not keep the old one. 1: the trees of the mod in every wooded
	 * biome and the site forests (1.1).
	 */
	public static final int VERSION = 1;
	/** {@link #water} of a column without water. */
	public static final short NO_WATER = Short.MIN_VALUE;
	/** {@link #structures} of a chunk without structure pieces nearby: every distance is the cap 15. */
	public static final byte[] NO_STRUCTURES = noStructures();
	/** {@link #caveOpened} of a chunk without opened tops (no caves, or none reaching the surface). */
	public static final long[] NO_CAVES = new long[4];
	/** {@link #blocked} of a chunk without blocked columns (every chunk of a "Poland" world). */
	public static final long[] NONE_BLOCKED = new long[4];
	/** {@link #openTrees} of a chunk without open land with trees (every chunk of a "Poland" world). */
	public static final long[] NO_OPEN_TREES = new long[4];

	private static byte[] noStructures() {
		byte[] b = new byte[256];
		java.util.Arrays.fill(b, (byte) 0xFF);
		return b;
	}

	/** Codec of the persistent attachment: codes, then top and water packed into one int per column. */
	public static final Codec<ChunkHabitats> CODEC = RecordCodecBuilder.create(i -> i.group(
			Codec.INT_STREAM.comapFlatMap(s -> columns(s.toArray()), IntStream::of).fieldOf("codes")
					.forGetter(ChunkHabitats::codes),
			Codec.INT_STREAM.comapFlatMap(s -> columns(s.toArray()), IntStream::of).fieldOf("levels")
					.forGetter(ChunkHabitats::packedLevels),
			Codec.FLOAT.fieldOf("oceanicity").forGetter(ChunkHabitats::oceanicity),
			Codec.FLOAT.fieldOf("mountain_influence").forGetter(ChunkHabitats::mountainInfluence),
			// Since round 1 of the S8 review; missing in attachments saved before it (no structures nearby).
			Codec.BYTE_BUFFER.xmap(ChunkHabitats::bytes, java.nio.ByteBuffer::wrap)
					.optionalFieldOf("structures", NO_STRUCTURES).forGetter(ChunkHabitats::structures),
			// Since step J1; missing in attachments saved before it (no caves).
			Codec.LONG_STREAM.xmap(st -> opened(st.toArray()), java.util.Arrays::stream)
					.optionalFieldOf("cave_opened", NO_CAVES).forGetter(ChunkHabitats::caveOpened),
			// Since step W1; missing in attachments saved before it (nothing blocked).
			Codec.LONG_STREAM.xmap(st -> blockedBits(st.toArray()), java.util.Arrays::stream)
					.optionalFieldOf("blocked", NONE_BLOCKED).forGetter(ChunkHabitats::blocked),
			// Since step DR4-lite; missing in attachments saved before it (no open land with trees).
			Codec.LONG_STREAM.xmap(st -> openTreesBits(st.toArray()), java.util.Arrays::stream)
					.optionalFieldOf("open_trees", NO_OPEN_TREES).forGetter(ChunkHabitats::openTrees),
			// Since 1.1 (DP-225); missing in attachments saved before it.
			Codec.INT.optionalFieldOf("version", 0).forGetter(ChunkHabitats::version)
	).apply(i, ChunkHabitats::unpack));

	private static long[] opened(long[] values) {
		return values.length == 4 ? values : NO_CAVES;
	}

	private static long[] blockedBits(long[] values) {
		return values.length == 4 ? values : NONE_BLOCKED;
	}

	private static long[] openTreesBits(long[] values) {
		return values.length == 4 ? values : NO_OPEN_TREES;
	}

	private static byte[] bytes(java.nio.ByteBuffer buffer) {
		byte[] b = new byte[buffer.remaining()];
		buffer.duplicate().get(b);
		return b.length == 256 ? b : NO_STRUCTURES;
	}

	private static DataResult<int[]> columns(int[] values) {
		return values.length == 256 ? DataResult.success(values)
				: DataResult.error(() -> "ChunkHabitats needs 256 columns, got " + values.length);
	}

	private int[] packedLevels() {
		int[] out = new int[256];
		for (int k = 0; k < 256; k++) {
			out[k] = top[k] << 16 | (water[k] & 0xFFFF);
		}
		return out;
	}

	/** Number of attachments read from saved proto-chunks (diagnostics of the game test "habitats"). */
	public static final java.util.concurrent.atomic.LongAdder LOADED = new java.util.concurrent.atomic.LongAdder();

	private static ChunkHabitats unpack(int[] codes, int[] levels, float oceanicity, float mountainInfluence, byte[] structures,
			long[] caveOpened, long[] blocked, long[] openTrees, int version) {
		LOADED.increment();
		short[] top = new short[256];
		short[] water = new short[256];
		for (int k = 0; k < 256; k++) {
			top[k] = (short) (levels[k] >> 16);
			water[k] = (short) levels[k];
		}
		return new ChunkHabitats(codes, top, water, oceanicity, mountainInfluence, structures, caveOpened, blocked, openTrees, version);
	}

	public ChunkHabitats {
		if (codes.length != 256 || top.length != 256 || water.length != 256 || structures.length != 256
				|| caveOpened.length != 4 || blocked.length != 4 || openTrees.length != 4) {
			throw new IllegalArgumentException("ChunkHabitats needs 256 columns");
		}
	}

	/** Habitats computed now, by the rules of this version. */
	public ChunkHabitats(int[] codes, short[] top, short[] water, float oceanicity, float mountainInfluence, byte[] structures,
			long[] caveOpened, long[] blocked, long[] openTrees) {
		this(codes, top, water, oceanicity, mountainInfluence, structures, caveOpened, blocked, openTrees, VERSION);
	}

	/** Habitats without open land with trees (before step DR4-lite, and every chunk of a "Poland" world). */
	public ChunkHabitats(int[] codes, short[] top, short[] water, float oceanicity, float mountainInfluence, byte[] structures,
			long[] caveOpened, long[] blocked) {
		this(codes, top, water, oceanicity, mountainInfluence, structures, caveOpened, blocked, NO_OPEN_TREES);
	}

	/** Habitats without blocked columns (a "Poland" world). */
	public ChunkHabitats(int[] codes, short[] top, short[] water, float oceanicity, float mountainInfluence, byte[] structures,
			long[] caveOpened) {
		this(codes, top, water, oceanicity, mountainInfluence, structures, caveOpened, NONE_BLOCKED);
	}

	/** Index of the column with local coordinates (x, z). */
	public static int index(int x, int z) {
		return x << 4 | z;
	}

	public int code(int x, int z) {
		return codes[index(x, z)];
	}

	public HabitatBiome biome(int x, int z) {
		return Habitat.biome(code(x, z));
	}

	/** Distance of the column to the nearest building piece of a structure (blocks, 15 = none nearby). */
	public int buildingDistance(int index) {
		return (structures[index] >> 4) & 15;
	}

	/** Distance of the column to the nearest structure piece of any kind, also a street (blocks, 15 = none nearby). */
	public int pieceDistance(int index) {
		return structures[index] & 15;
	}

	/** Whether a cave entrance took away the top ground block of the column (step J1): no ground at {@link #top}. */
	public boolean caveOpened(int index) {
		return (caveOpened[index >> 6] >>> (index & 63) & 1L) != 0;
	}

	/** Whether a cave entrance took away the top of any column of the chunk (step J1). */
	public boolean anyCaveOpened() {
		for (long bits : caveOpened) {
			if (bits != 0) {
				return true;
			}
		}
		return false;
	}

	/** Whether the mod places no vegetation on the column (step W1, {@link #blocked}). */
	public boolean blocked(int index) {
		return (blocked[index >> 6] >>> (index & 63) & 1L) != 0;
	}

	/**
	 * Whether the tree stand of the mod plants on the column although it is blocked (step DR4-lite, {@link #openTrees}):
	 * the open land of a vanilla biome whose trees are the planner's.
	 */
	public boolean openTrees(int index) {
		return (openTrees[index >> 6] >>> (index & 63) & 1L) != 0;
	}

	/** Whether any column of the chunk is open land with trees (step DR4-lite). */
	public boolean anyOpenTrees() {
		for (long bits : openTrees) {
			if (bits != 0) {
				return true;
			}
		}
		return false;
	}

	/** Whether an older version of the mod computed them (DP-225, {@link #version}). */
	public boolean outdated() {
		return version < VERSION;
	}

	/** Whether the column is covered by water (the water surface is above the top ground block). */
	public boolean hasWater(int index) {
		return water[index] > top[index];
	}
}
