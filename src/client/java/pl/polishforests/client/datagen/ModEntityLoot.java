package pl.polishforests.client.datagen;

import java.util.concurrent.CompletableFuture;
import net.fabricmc.fabric.api.datagen.v1.FabricPackOutput;
import net.fabricmc.fabric.api.datagen.v1.provider.FabricEntityLootSubProvider;
import net.minecraft.core.HolderLookup;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.Items;
import net.minecraft.world.level.storage.loot.LootPool;
import net.minecraft.world.level.storage.loot.LootTable;
import net.minecraft.world.level.storage.loot.entries.LootItem;
import net.minecraft.world.level.storage.loot.functions.EnchantedCountIncreaseFunction;
import net.minecraft.world.level.storage.loot.functions.SetItemCountFunction;
import net.minecraft.world.level.storage.loot.functions.SmeltItemFunction;
import net.minecraft.world.level.storage.loot.providers.number.floats.ContextFloatProviders;
import net.minecraft.world.level.storage.loot.providers.number.ints.ContextIntProviders;
import pl.polishforests.entity.ModEntities;
import pl.polishforests.item.ModFoods;
import pl.polishforests.item.ModFoods.Meat;

/**
 * Loot tables of the mod's animals (step FA-M of the 1.1 plan, docs/07-wersja-1-1.md §2.5), built as vanilla's pig, cow
 * and rabbit tables: an adult wild boar drops 1-3 raw boar meat, an adult roe deer 1-2 raw venison and 0-1 leather, a red
 * squirrel 0-1 raw squirrel meat; every count gains 0-1 per level of Looting (vanilla's {@code lootingMultiplier}), and the
 * meat comes cooked when the animal dies burning or is killed with a weapon that smelts loot (vanilla's
 * {@code shouldSmeltLoot}, the furnace recipes of {@code ModRecipeProvider}). The young drop nothing, since vanilla's
 * {@code LivingEntity#shouldDropLoot} skips babies; the Eurasian jay and the boats keep no loot table.
 */
final class ModEntityLoot extends FabricEntityLootSubProvider {
	ModEntityLoot(FabricPackOutput output, CompletableFuture<HolderLookup.Provider> registries) {
		super(output, registries);
	}

	@Override
	public void generate() {
		add(ModEntities.wildBoar(), LootTable.lootTable().withPool(meat(ModFoods.raw(Meat.BOAR), 1, 3)));
		add(ModEntities.roeDeer(), LootTable.lootTable().withPool(meat(ModFoods.raw(Meat.VENISON), 1, 2))
				.withPool(drop(Items.LEATHER, 0, 1)));
		add(ModEntities.redSquirrel(), LootTable.lootTable().withPool(meat(ModFoods.raw(Meat.SQUIRREL), 0, 1)));
	}

	/** One roll of {@code min}-{@code max} raw meat, cooked by fire, plus 0-1 per level of Looting. */
	private LootPool.Builder meat(Item raw, int min, int max) {
		return LootPool.lootPool().setRolls(ContextIntProviders.exactly(1)).add(LootItem.lootTableItem(raw)
				.apply(SetItemCountFunction.setCount(ContextIntProviders.between(min, max)))
				.apply(SmeltItemFunction.smelted().when(shouldSmeltLoot()))
				.apply(EnchantedCountIncreaseFunction.lootingMultiplier(enchantments, ContextFloatProviders.between(0.0F, 1.0F))));
	}

	/** One roll of {@code min}-{@code max} of {@code item}, plus 0-1 per level of Looting. */
	private LootPool.Builder drop(Item item, int min, int max) {
		return LootPool.lootPool().setRolls(ContextIntProviders.exactly(1)).add(LootItem.lootTableItem(item)
				.apply(SetItemCountFunction.setCount(ContextIntProviders.between(min, max)))
				.apply(EnchantedCountIncreaseFunction.lootingMultiplier(enchantments, ContextFloatProviders.between(0.0F, 1.0F))));
	}

	@Override
	public String getName() {
		return "Polish Forests entity loot";
	}
}
