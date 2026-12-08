package pl.polishforests.climate;

import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertTrue;

import net.fabricmc.fabric.api.attachment.v1.AttachmentTarget;
import org.junit.jupiter.api.Test;

/**
 * Step F1 of the 1.0 plan (DP-220): the column climate goes to a client only for a chunk the client can hold, the level
 * chunk its holder sends; never at the move from the proto-chunk to the level chunk (before the chunk is ready to send),
 * which made the client log "Received attachment change for unknown target!" thousands of times at a long view distance.
 */
class ColumnClimateSyncTest {
	@Test
	void onlyTheChunkTheHolderSendsIsSynced() {
		Object chunk = new Object();
		assertTrue(ColumnClimateSync.sendable(chunk, chunk));
		assertFalse(ColumnClimateSync.sendable(chunk, null), "not ready to send yet (the FULL stage)");
		assertFalse(ColumnClimateSync.sendable(chunk, new Object()), "another chunk object at the position");
	}

	@Test
	void aTargetThatIsNotALevelChunkIsNeverSynced() {
		AttachmentTarget notAChunk = new AttachmentTarget() {
		};
		assertFalse(ColumnClimateSync.clientHasChunk(notAChunk, null));
	}
}
