package pl.polishforests.worldgen.chunk;

import static org.junit.jupiter.api.Assertions.assertArrayEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertTrue;

import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.mojang.serialization.JsonOps;
import org.junit.jupiter.api.Test;

/** The persistent chunk habitats attachment with the cave mask of step J1, and attachments saved before it. */
class ChunkHabitatsTest {
	private static ChunkHabitats habitats(long[] caveOpened) {
		int[] codes = new int[256];
		short[] top = new short[256];
		short[] water = new short[256];
		for (int i = 0; i < 256; i++) {
			codes[i] = i * 7;
			top[i] = (short) (100 + i % 13);
			water[i] = i % 5 == 0 ? (short) (top[i] + 2) : ChunkHabitats.NO_WATER;
		}
		return new ChunkHabitats(codes, top, water, 0.25F, 0.5F, ChunkHabitats.NO_STRUCTURES, caveOpened);
	}

	@Test
	void caveMaskRoundTrips() {
		long[] opened = new long[4];
		opened[0] = 1L << 3;
		opened[3] = 1L << 63;
		ChunkHabitats h = habitats(opened);
		JsonElement json = ChunkHabitats.CODEC.encodeStart(JsonOps.INSTANCE, h).getOrThrow();
		ChunkHabitats back = ChunkHabitats.CODEC.parse(JsonOps.INSTANCE, json).getOrThrow();
		assertArrayEquals(opened, back.caveOpened());
		assertArrayEquals(h.top(), back.top());
		assertTrue(back.caveOpened(3));
		assertTrue(back.caveOpened(255));
		assertFalse(back.caveOpened(4));
	}

	@Test
	void blockedMaskRoundTripsAndIsAbsentBeforeStepW1() {
		long[] blocked = new long[4];
		blocked[1] = 1L << 5;
		ChunkHabitats h = habitats(ChunkHabitats.NO_CAVES);
		ChunkHabitats withBlocked = new ChunkHabitats(h.codes(), h.top(), h.water(), h.oceanicity(), h.mountainInfluence(),
				h.structures(), h.caveOpened(), blocked);
		JsonObject json = ChunkHabitats.CODEC.encodeStart(JsonOps.INSTANCE, withBlocked).getOrThrow().getAsJsonObject();
		ChunkHabitats back = ChunkHabitats.CODEC.parse(JsonOps.INSTANCE, json).getOrThrow();
		assertArrayEquals(blocked, back.blocked());
		assertTrue(back.blocked(64 + 5));
		assertFalse(back.blocked(5));
		json.remove("blocked");
		ChunkHabitats old = ChunkHabitats.CODEC.parse(JsonOps.INSTANCE, json).getOrThrow();
		assertArrayEquals(ChunkHabitats.NONE_BLOCKED, old.blocked());
		assertArrayEquals(ChunkHabitats.NONE_BLOCKED, h.blocked());
		for (int i = 0; i < 256; i++) {
			assertFalse(old.blocked(i));
		}
	}

	@Test
	void openTreesMaskRoundTripsAndIsAbsentBeforeStepDr4Lite() {
		long[] blocked = {-1L, -1L, -1L, -1L};
		long[] open = new long[4];
		open[2] = 1L << 9 | 1L;
		ChunkHabitats h = habitats(ChunkHabitats.NO_CAVES);
		ChunkHabitats withOpen = new ChunkHabitats(h.codes(), h.top(), h.water(), h.oceanicity(), h.mountainInfluence(),
				h.structures(), h.caveOpened(), blocked, open);
		assertTrue(withOpen.anyOpenTrees());
		JsonObject json = ChunkHabitats.CODEC.encodeStart(JsonOps.INSTANCE, withOpen).getOrThrow().getAsJsonObject();
		ChunkHabitats back = ChunkHabitats.CODEC.parse(JsonOps.INSTANCE, json).getOrThrow();
		assertArrayEquals(open, back.openTrees());
		assertTrue(back.openTrees(128));
		assertTrue(back.openTrees(128 + 9));
		assertFalse(back.openTrees(129));
		assertTrue(back.blocked(128), "an open-trees column stays blocked for every other feature");
		json.remove("open_trees");
		ChunkHabitats old = ChunkHabitats.CODEC.parse(JsonOps.INSTANCE, json).getOrThrow();
		assertArrayEquals(ChunkHabitats.NO_OPEN_TREES, old.openTrees());
		assertFalse(old.anyOpenTrees());
		assertArrayEquals(ChunkHabitats.NO_OPEN_TREES, h.openTrees(), "the constructor of before DR4-lite: no open land");
	}

	/**
	 * DP-225: what an older version computed can miss what this one knows, so the world type "Default + Polish Forests"
	 * computes it again before the decoration; what this version saved stays as it is.
	 */
	@Test
	void habitatsSavedByAnOlderVersionAreOutdated() {
		ChunkHabitats h = habitats(ChunkHabitats.NO_CAVES);
		assertFalse(h.outdated(), "computed now");
		JsonObject json = ChunkHabitats.CODEC.encodeStart(JsonOps.INSTANCE, h).getOrThrow().getAsJsonObject();
		assertFalse(ChunkHabitats.CODEC.parse(JsonOps.INSTANCE, json).getOrThrow().outdated(), "saved by this version");
		json.remove("version");
		ChunkHabitats old = ChunkHabitats.CODEC.parse(JsonOps.INSTANCE, json).getOrThrow();
		assertTrue(old.outdated(), "saved by 1.0, which wrote no version");
		JsonElement again = ChunkHabitats.CODEC.encodeStart(JsonOps.INSTANCE, old).getOrThrow();
		assertTrue(ChunkHabitats.CODEC.parse(JsonOps.INSTANCE, again).getOrThrow().outdated(), "saved once more before its decoration");
	}

	@Test
	void attachmentsSavedBeforeTheCavesHaveNoOpenedTops() {
		JsonObject json = ChunkHabitats.CODEC.encodeStart(JsonOps.INSTANCE, habitats(new long[] {1, 2, 3, 4})).getOrThrow()
				.getAsJsonObject();
		json.remove("cave_opened");
		ChunkHabitats old = ChunkHabitats.CODEC.parse(JsonOps.INSTANCE, json).getOrThrow();
		assertArrayEquals(ChunkHabitats.NO_CAVES, old.caveOpened());
		for (int i = 0; i < 256; i++) {
			assertFalse(old.caveOpened(i));
		}
	}
}
