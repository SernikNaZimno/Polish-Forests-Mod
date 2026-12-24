package pl.polishforests.gametest.mixin;

import net.minecraft.server.MinecraftServer;
import net.minecraft.util.Util;
import org.objectweb.asm.Opcodes;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Unique;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;
import pl.polishforests.PolishForests;

/**
 * DP-286 (batch RC2 of 1.1): a game test closes its world right after the last check, when a server that has just loaded
 * thousands of chunks still has as many tasks in its queues (one for each chunk whose entities were read). Vanilla first
 * marks the server as stopped, and from then on the server runs every new task at once instead of queuing it, so a
 * consecutive executor with many tasks left calls itself once per task and overflows the stack ("Exception stopping the
 * server"), which cuts the stop short. Here the server first runs what is in its queue, as it does after the ticks of a
 * running world.
 *
 * <p>Vanilla writes the field in three places; the first is the way out of the loop without a crash, the other two follow a
 * crash and stay as they are. The server gets there after its last tick, so neither the measurements of a world nor the
 * phases of the gametest API (DP-212) see it. A task that queues itself again without end would keep the server here, hence
 * the time limit.
 */
@Mixin(MinecraftServer.class)
abstract class ServerQueueDrainMixin {
	@Unique
	private static final long LIMIT_NANOS = 30_000_000_000L;

	@Inject(method = "runServer", at = @At(value = "FIELD", target = "Lnet/minecraft/server/MinecraftServer;stopped:Z",
			opcode = Opcodes.PUTFIELD, ordinal = 0))
	private void polishforestsGametest$drainQueue(CallbackInfo ci) {
		MinecraftServer server = (MinecraftServer) (Object) this;
		if (server.getPendingTasksCount() == 0) {
			return;
		}
		long start = Util.getNanos();
		int[] tasks = {0};
		server.managedBlock(() -> {
			if (server.getPendingTasksCount() == 0 || Util.getNanos() - start > LIMIT_NANOS) {
				return true;
			}
			tasks[0]++;
			return false;
		});
		PolishForests.LOG.info("[gametest] {} queued server tasks run before the world closed, in {} ms{}", tasks[0],
				(Util.getNanos() - start) / 1_000_000L, server.getPendingTasksCount() == 0 ? "" : ", time limit reached");
	}
}
