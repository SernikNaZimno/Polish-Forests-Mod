package pl.polishforests.climate;

import net.fabricmc.fabric.api.attachment.v1.AttachmentTarget;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.world.level.chunk.LevelChunk;
import org.jspecify.annotations.Nullable;

/**
 * Step F1 of the 1.0 plan (DP-220): the sync rule of the column climate attachment ({@link ColumnClimates#TYPE}), apart
 * from the attachment so the unit tests can check it without Fabric's mixins.
 */
final class ColumnClimateSync {
	private ColumnClimateSync() {
	}

	/**
	 * The sync predicate of the attachment (DP-220): true only when the player's client can hold the chunk, that is when
	 * the target is a level chunk of a server level that its chunk holder already sends to players ({@link #sendable}).
	 */
	static boolean clientHasChunk(AttachmentTarget target, ServerPlayer player) {
		if (!(target instanceof LevelChunk chunk) || !(chunk.getLevel() instanceof ServerLevel level)
				|| !level.getServer().isSameThread()) {
			return false;
		}
		return sendable(chunk, level.getChunkSource().chunkMap.getChunkToSend(chunk.getPos().pack()));
	}

	/**
	 * The rule of {@link #clientHasChunk}: a chunk's value goes to the client only when the chunk is the one its holder
	 * sends ({@code readyToSend}); null (not yet ready: the chunk is still being made full) or another chunk object (an
	 * older chunk at the same position) means the client does not have this chunk, and the value comes with the chunk
	 * packet instead.
	 */
	static boolean sendable(Object chunk, @Nullable Object readyToSend) {
		return readyToSend != null && readyToSend == chunk;
	}
}
