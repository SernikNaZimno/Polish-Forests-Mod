package pl.polishforests.client.screen;

import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.gui.screens.worldselection.CreateWorldScreen;
import net.minecraft.client.gui.screens.worldselection.PresetEditor;
import net.minecraft.client.gui.screens.worldselection.WorldCreationContext;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.ResourceKey;
import net.minecraft.world.level.chunk.ChunkGenerator;
import net.minecraft.world.level.levelgen.NoiseBasedChunkGenerator;
import net.minecraft.world.level.levelgen.presets.WorldPreset;
import pl.polishforests.PolishForests;
import pl.polishforests.worldgen.vanilla.VanillaForestsBiomeSource;
import pl.polishforests.worldgen.vanilla.W1Options;

/**
 * Preset editor of the world type "Default + Polish Forests" (step W1S of docs/07-wersja-1-1.md §2.5): the "Customize"
 * button in the world creation menu opens {@link W1WorldOptionsScreen}.
 */
public final class W1PresetEditor implements PresetEditor {
	public static final ResourceKey<WorldPreset> PRESET = ResourceKey.create(Registries.WORLD_PRESET,
			PolishForests.id("default_polish_forests"));
	public static final W1PresetEditor INSTANCE = new W1PresetEditor();

	private W1PresetEditor() {
	}

	@Override
	public Screen createEditScreen(CreateWorldScreen parent, WorldCreationContext context) {
		return new W1WorldOptionsScreen(parent, options(context.selectedDimensions().overworld()),
				options -> parent.getUiState().updateDimensions(apply(options)));
	}

	/** The options of the world type's overworld generator ({@link W1Options#NEW_WORLD} when it has none). */
	public static W1Options options(ChunkGenerator overworld) {
		return overworld.getBiomeSource() instanceof VanillaForestsBiomeSource source ? source.options() : W1Options.NEW_WORLD;
	}

	/**
	 * Dimensions update that gives the overworld of the world type the given options: the same noise settings and wrapped
	 * vanilla source, a new {@code polishforests:vanilla_forests} source with the options (the "Done" button of the options
	 * screen; the game tests use it to create a world with the mod soils off). Without that source nothing changes.
	 */
	public static WorldCreationContext.DimensionsUpdater apply(W1Options options) {
		return (registries, dimensions) -> {
			if (!(dimensions.overworld() instanceof NoiseBasedChunkGenerator generator)
					|| !(generator.getBiomeSource() instanceof VanillaForestsBiomeSource source)) {
				return dimensions;
			}
			return dimensions.replaceOverworldGenerator(registries,
					new NoiseBasedChunkGenerator(source.withOptions(options), generator.generatorSettings()));
		};
	}
}
