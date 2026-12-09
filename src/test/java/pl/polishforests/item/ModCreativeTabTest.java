package pl.polishforests.item;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.util.ArrayList;
import java.util.List;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.world.item.Item;
import org.junit.jupiter.api.BeforeAll;
import org.junit.jupiter.api.Test;
import pl.polishforests.PolishForests;
import pl.polishforests.block.GameRegistries;
import pl.polishforests.block.ModBlocks;
import pl.polishforests.block.TreeFoliage;
import pl.polishforests.block.WoodSet;
import pl.polishforests.entity.ModEntities;

/**
 * Step F1 of the 1.0 plan (CP1-c): the creative tab "Polish Forests" holds every item of the mod, each once, in order; step
 * FA-M of 1.1: the meat last.
 */
class ModCreativeTabTest {
	@BeforeAll
	static void registries() {
		GameRegistries.bootstrap();
	}

	private static List<Item> modItems() {
		List<Item> items = new ArrayList<>();
		for (Item item : BuiltInRegistries.ITEM) {
			if (PolishForests.MOD_ID.equals(BuiltInRegistries.ITEM.getKey(item).getNamespace())) {
				items.add(item);
			}
		}
		return items;
	}

	@Test
	void holdsEveryItemOfTheModOnceAndNothingElse() {
		List<Item> tab = ModCreativeTab.contents();
		List<Item> mod = modItems();
		assertEquals(mod.size(), tab.size(), "items of the mod vs the tab");
		assertTrue(tab.containsAll(mod) && mod.containsAll(tab));
	}

	@Test
	void namesEveryItemSoNoneFallsToTheEnd() {
		List<Item> missing = new ArrayList<>(modItems());
		missing.removeAll(ModCreativeTab.named());
		assertEquals(List.of(), missing.stream().map(i -> BuiltInRegistries.ITEM.getKey(i).toString()).toList(),
				"items of the mod the tab does not place by name (add them to ModCreativeTab.named)");
	}

	@Test
	void woodFirstThenLeavesSaplingsAndSpawnEggsLast() {
		List<Item> tab = ModCreativeTab.contents();
		assertEquals(ModBlocks.wood(WoodSet.values()[0]).log().asItem(), tab.get(0));
		TreeFoliage first = TreeFoliage.values()[0];
		int leaves = tab.indexOf(ModBlocks.leaves(first).asItem());
		int sapling = tab.indexOf(ModBlocks.sapling(first).asItem());
		int lastWood = tab.indexOf(ModBlocks.wood(WoodSet.values()[WoodSet.values().length - 1]).planks().asItem());
		assertTrue(lastWood < leaves && leaves < sapling, "wood < leaves < saplings: " + lastWood + ", " + leaves + ", " + sapling);
		// Step FA-M of 1.1: the meat (six items) after the spawn eggs.
		int foods = ModFoods.all().size();
		assertEquals(6, foods);
		assertEquals(ModEntities.eurasianJaySpawnEgg(), tab.get(tab.size() - 1 - foods));
		assertEquals(ModEntities.roeDeerSpawnEgg(), tab.get(tab.size() - 4 - foods));
	}

	/** Step FA-M of 1.1: the six meat items close the tab, per animal the raw before the cooked one. */
	@Test
	void meatClosesTheTab() {
		List<Item> tab = ModCreativeTab.contents();
		List<Item> tail = tab.subList(tab.size() - 6, tab.size());
		assertEquals(List.of("raw_boar_meat", "cooked_boar_meat", "raw_venison", "cooked_venison", "raw_squirrel", "cooked_squirrel"),
				tail.stream().map(i -> BuiltInRegistries.ITEM.getKey(i).getPath()).toList());
	}
}
