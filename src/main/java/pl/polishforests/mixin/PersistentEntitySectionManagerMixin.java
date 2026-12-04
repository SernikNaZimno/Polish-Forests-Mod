package pl.polishforests.mixin;

import java.util.List;
import net.minecraft.world.entity.animal.frog.Frog;
import net.minecraft.world.level.entity.EntityAccess;
import net.minecraft.world.level.entity.EntitySection;
import net.minecraft.world.level.entity.EntitySectionStorage;
import net.minecraft.world.level.entity.PersistentEntitySectionManager;
import org.spongepowered.asm.mixin.Final;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Shadow;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;
import pl.polishforests.entity.spawn.FrogSpawner;

/**
 * Step HG2 (S-1, DP-185): before the entities of a chunk are saved and unloaded ({@code processChunkUnload}: a chunk no
 * player keeps loaded any more, also during an autosave or the save at the stop of the server), the frogs of the mod's
 * frog spawner in it are dropped when {@link FrogSpawner#dropsOnUnload} says so, so they do not pile up in the save with
 * every wet forest a player passed. The frogs are collected first and discarded afterwards (discarding removes them from
 * their section). Every other entity, and every save of a chunk that stays loaded, is unchanged.
 */
@Mixin(PersistentEntitySectionManager.class)
abstract class PersistentEntitySectionManagerMixin<T extends EntityAccess> {
	@Shadow
	@Final
	private EntitySectionStorage<T> sectionStorage;

	@Inject(method = "processChunkUnload", at = @At("HEAD"))
	private void polishforests$dropForestFrogs(long chunkKey, CallbackInfoReturnable<Boolean> cir) {
		List<Frog> frogs = sectionStorage.getExistingSectionsInChunk(chunkKey).flatMap(EntitySection::getEntities)
				.filter(e -> e instanceof Frog f && FrogSpawner.dropsOnUnload(f)).map(e -> (Frog) e).toList();
		for (Frog frog : frogs) {
			FrogSpawner.dropOnUnload(frog);
		}
	}
}
