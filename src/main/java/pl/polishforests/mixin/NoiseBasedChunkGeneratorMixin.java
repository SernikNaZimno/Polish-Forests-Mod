package pl.polishforests.mixin;

import com.llamalad7.mixinextras.injector.wrapoperation.Operation;
import com.llamalad7.mixinextras.injector.wrapoperation.WrapOperation;
import java.util.Set;
import java.util.concurrent.CompletableFuture;
import net.minecraft.core.Holder;
import net.minecraft.server.level.WorldGenRegion;
import net.minecraft.world.level.StructureManager;
import net.minecraft.world.level.biome.Biome;
import net.minecraft.world.level.biome.BiomeManager;
import net.minecraft.world.level.biome.BiomeResolver;
import net.minecraft.world.level.chunk.ChunkAccess;
import net.minecraft.world.level.chunk.ChunkGenerator;
import net.minecraft.world.level.levelgen.NoiseBasedChunkGenerator;
import net.minecraft.world.level.levelgen.RandomState;
import net.minecraft.world.level.levelgen.blending.Blender;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;
import pl.polishforests.entity.spawn.FaunaSpawner;
import pl.polishforests.worldgen.chunk.ChunkHabitats;
import pl.polishforests.worldgen.feature.ModFeatures;
import pl.polishforests.worldgen.vanilla.VanillaForestsBiomeSource;

/**
 * The world type "Default + Polish Forests" (step W1 of docs/04-pionowy-wycinek.md): a vanilla noise generator with the
 * biome source {@link VanillaForestsBiomeSource}. When the TERRAIN stage of a chunk is done (terrain, surface and carvers,
 * before any feature writes into it), the chunk habitats of the forests of the mod are attached
 * ({@code VanillaForestWorld.attach}); the last generation stage removes them, as the "Poland" generator does. The carvers
 * of a source chunk are those of the vanilla biome before the swap ({@link VanillaForestsBiomeSource#carverBiome}; the
 * habitat biomes carry none). Without that biome source nothing changes.
 */
@Mixin(NoiseBasedChunkGenerator.class)
abstract class NoiseBasedChunkGeneratorMixin {
	@Inject(method = "buildTerrain", at = @At("RETURN"), cancellable = true)
	private void polishforests$attachHabitats(ChunkAccess chunk, Blender blender, RandomState randomState,
			StructureManager structureManager, BiomeManager biomeManager, WorldGenRegion region, Set<Holder<Biome>> biomes,
			CallbackInfoReturnable<CompletableFuture<ChunkAccess>> cir) {
		if (((ChunkGenerator) (Object) this).getBiomeSource() instanceof VanillaForestsBiomeSource source) {
			cir.setReturnValue(cir.getReturnValue().thenApply(c -> {
				source.world().attach(c, randomState, structureManager);
				return c;
			}));
		}
	}

	/**
	 * Step FA1: the habitats of the chunk are kept for the fauna spawn after vanilla's (below), which sees the chunk as
	 * before. Step HG2 (S-3, DP-175): the thread-local value is set for every chunk, the habitats or nothing, so an
	 * exception thrown inside {@code spawnOriginalMobs} (which skips the RETURN below) cannot leave the habitats of one
	 * chunk on the worker thread for the next chunk of another generator (the Nether, the End).
	 */
	@Inject(method = "spawnOriginalMobs", at = @At("HEAD"))
	private void polishforests$removeHabitats(WorldGenRegion region, CallbackInfo ci) {
		ChunkHabitats held = null;
		if (((ChunkGenerator) (Object) this).getBiomeSource() instanceof VanillaForestsBiomeSource) {
			ChunkAccess chunk = region.getChunk(region.getCenter().x(), region.getCenter().z());
			held = chunk.removeAttached(ModFeatures.CHUNK_HABITATS);
		}
		if (held != null) {
			FaunaSpawner.HELD_HABITATS.set(held);
		} else {
			FaunaSpawner.HELD_HABITATS.remove();
		}
	}

	/**
	 * Step FA1: the spawn of the mod's animals at generation, after vanilla's spawn, from the habitats the chunk held
	 * ({@code FaunaSpawner.spawnAtGeneration}); not when the generator settings disable the mob generation.
	 */
	@Inject(method = "spawnOriginalMobs", at = @At("RETURN"))
	private void polishforests$spawnFauna(WorldGenRegion region, CallbackInfo ci) {
		ChunkHabitats habitats = FaunaSpawner.HELD_HABITATS.get();
		FaunaSpawner.HELD_HABITATS.remove();
		if (habitats != null && !((NoiseBasedChunkGenerator) (Object) this).generatorSettings().value().disableMobGeneration()) {
			FaunaSpawner.spawnAtGeneration(region, habitats);
		}
	}

	@WrapOperation(method = "getBiomeGenerationSettingsForCarver", at = @At(value = "INVOKE",
			target = "Lnet/minecraft/world/level/biome/BiomeResolver;getNoiseBiome(III)Lnet/minecraft/core/Holder;"))
	private Holder<Biome> polishforests$vanillaCarvers(BiomeResolver resolver, int quartX, int quartY, int quartZ,
			Operation<Holder<Biome>> original) {
		if (resolver instanceof VanillaForestsBiomeSource.SwappedResolver) {
			return VanillaForestsBiomeSource.carverBiome(resolver, quartX, quartY, quartZ);
		}
		return original.call(resolver, quartX, quartY, quartZ);
	}
}
