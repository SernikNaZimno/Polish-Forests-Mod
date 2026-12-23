package pl.polishforests.gametest.mixin;

import com.mojang.blaze3d.platform.Window;
import org.lwjgl.sdl.SDLVideo;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.ModifyArg;

/**
 * Batch RC1 of 1.1: the game tests run for hours on the computer the user works and plays on, and every run opened a game
 * window on top and took the focus. With {@code -Dpolishforests.gametest.window=hidden} (the default of
 * {@code runClientGameTest} except for the measuring runs, see build.gradle) SDL creates the window hidden. The game never
 * shows its window itself and draws into its own render target, so the tests and their screenshots stay the same.
 */
@Mixin(Window.class)
abstract class HiddenWindowMixin {
	@ModifyArg(method = "createWindow", at = @At(value = "INVOKE",
			target = "Lcom/mojang/renderpearl/api/device/GpuBackend;createWindow(Ljava/lang/String;IIJ)J"), index = 3)
	private long polishforestsGametest$hideWindow(long flags) {
		return "hidden".equals(System.getProperty("polishforests.gametest.window")) ? flags | SDLVideo.SDL_WINDOW_HIDDEN : flags;
	}
}
