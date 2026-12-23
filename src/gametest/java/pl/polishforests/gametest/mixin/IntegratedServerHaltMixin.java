package pl.polishforests.gametest.mixin;

import com.llamalad7.mixinextras.injector.wrapoperation.Operation;
import com.llamalad7.mixinextras.injector.wrapoperation.WrapOperation;
import net.minecraft.client.server.IntegratedServer;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;

/**
 * DP-212 (batch RC1 of 1.1): closing a world in a game test must not wait for the server thread. The client gametest API of
 * Fabric runs the client, the server and the test in phases, and vanilla's {@code halt} waits on the client thread until
 * the server thread has run a task (it removes the other players; a test has none). When the server ends its tick before
 * the client gets there, it already waits for the client in the next phase and both wait forever: three of four
 * {@code determinism} runs of batch RC1 hung like that at the first large world. Here the client only queues the task and
 * goes on to the wait for the shutdown, which keeps the phases going. The game itself has no phases and no such wait.
 */
@Mixin(IntegratedServer.class)
abstract class IntegratedServerHaltMixin {
	@WrapOperation(method = "halt", at = @At(value = "INVOKE",
			target = "Lnet/minecraft/client/server/IntegratedServer;executeBlocking(Ljava/lang/Runnable;)V"))
	private void polishforestsGametest$haltWithoutWaiting(IntegratedServer server, Runnable task, Operation<Void> original) {
		if (server.isSameThread()) {
			original.call(server, task);
		} else {
			server.execute(task);
		}
	}
}
