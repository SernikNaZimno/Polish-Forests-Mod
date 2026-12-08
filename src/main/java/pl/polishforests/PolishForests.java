package pl.polishforests;

import net.fabricmc.api.ModInitializer;
import net.minecraft.resources.Identifier;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import pl.polishforests.block.ModBlocks;
import pl.polishforests.climate.ClimateBinding;
import pl.polishforests.command.PolishForestsCommands;
import pl.polishforests.entity.ModEntities;
import pl.polishforests.season.Seasons;
import pl.polishforests.worldgen.PolishForestsWorldgen;

/**
 * Entry point of the Polish Forests mod.
 */
public final class PolishForests implements ModInitializer {
	public static final String MOD_ID = "polishforests";
	public static final Logger LOG = LoggerFactory.getLogger(MOD_ID);

	public static Identifier id(String path) {
		return Identifier.fromNamespaceAndPath(MOD_ID, path);
	}

	@Override
	public void onInitialize() {
		ModBlocks.register();
		pl.polishforests.block.TrunkBaseCondition.register();
		// Step FA4: the sound events of tools/sound (before the animals that use them) and the forest ambience.
		pl.polishforests.sound.ModSounds.register();
		ModEntities.register();
		// Step F1 of the 1.0 plan (CP1-c): the creative tab with the mod's items alone, after every item is registered.
		pl.polishforests.item.ModCreativeTab.register();
		pl.polishforests.sound.ForestAmbience.register();
		PolishForestsWorldgen.register();
		PolishForestsCommands.register();
		Seasons.init();
		// Step V13: the fruit of the bilberry through the year (random tick and the catch-up of loaded chunks).
		pl.polishforests.season.BerrySeason.register();
		ClimateBinding.register();
		// Step G1: the tree-felling mods (FallingTree, Tree Harvester) fell the trees of the planner by their parent graph.
		pl.polishforests.compat.FellingCompat.announce();
		// Step J1: the caves read the vanilla density functions, noises and carvers from the registries of the server, also
		// for the base heights that the structures ask before any chunk has terrain.
		net.fabricmc.fabric.api.event.lifecycle.v1.ServerLifecycleEvents.SERVER_STARTING.register(
				server -> pl.polishforests.worldgen.cave.PolandCaves.bindServer(server.registryAccess()));
		net.fabricmc.fabric.api.event.lifecycle.v1.ServerLifecycleEvents.SERVER_STOPPED.register(
				server -> pl.polishforests.worldgen.cave.PolandCaves.bindServer(null));
		LOG.info("Polish Forests: initialization complete (calendar: {})", Seasons.provider().name());
	}
}
