package pl.polishforests.client;

import net.fabricmc.api.ClientModInitializer;
import pl.polishforests.client.entity.EurasianJayRenderer;
import pl.polishforests.client.entity.RedSquirrelRenderer;
import pl.polishforests.client.entity.RoeDeerRenderer;
import pl.polishforests.client.entity.WildBoarRenderer;

public final class PolishForestsClient implements ClientModInitializer {
	@Override
	public void onInitializeClient() {
		ClientClimate.register();
		// Step V7: the phase of the year, the species foliage colors and the wave rebuild of the meshes.
		ClientSeasonPhase.register();
		// Step V12: the tints of the herb layer.
		ClientGroundPlants.register();
		// Step V13: the seasonal models (bare twigs, the phases of the herb layer).
		ClientSeasonModels.register();
		// Step O2: buried roots draw nothing.
		BuriedRootModel.register();
		// Step H1 of 1.1: thin trunks lying on the ground are drawn on the bottom of their blocks.
		LyingTrunkModel.register();
		// Step S9: the habitat in the F3 overlay.
		HabitatDebugEntry.register();
		// Step V8: the roe deer model (GeckoLib).
		RoeDeerRenderer.register();
		// Step FA3: the wild boar.
		WildBoarRenderer.register();
		// Step FA5: the red squirrel.
		RedSquirrelRenderer.register();
		// Step FA6: the Eurasian jay.
		EurasianJayRenderer.register();
		// Step FA7: the backgrounds of the sign edit screens of the wood sets (the atlas textures come from DerivedWoodSource);
		// step FA8: also the entity textures of the boats.
		DerivedSignScreens.register();
		// Step FA8: the boats of the wood sets (vanilla model layers by id, derived textures) and the ants of the anthills.
		pl.polishforests.client.entity.WoodBoatRenderer.register();
		AntParticle.register();

	}
}
