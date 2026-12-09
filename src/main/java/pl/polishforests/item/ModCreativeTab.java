package pl.polishforests.item;

import java.util.ArrayList;
import java.util.LinkedHashSet;
import java.util.List;
import java.util.Map;
import java.util.Set;
import net.fabricmc.fabric.api.creativetab.v1.FabricCreativeModeTab;
import net.minecraft.core.Registry;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.core.registries.Registries;
import net.minecraft.network.chat.Component;
import net.minecraft.resources.ResourceKey;
import net.minecraft.world.item.CreativeModeTab;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.Items;
import net.minecraft.world.level.ItemLike;
import net.minecraft.world.level.block.Block;
import pl.polishforests.PolishForests;
import pl.polishforests.block.ModBlocks;
import pl.polishforests.block.TreeFoliage;
import pl.polishforests.block.WoodBlocks;
import pl.polishforests.block.WoodParts;
import pl.polishforests.block.WoodSet;
import pl.polishforests.entity.ModEntities;
import pl.polishforests.entity.WoodBoats;

/**
 * Step F1 of the 1.0 plan (CP1-c, docs/00 I.14): the creative tab "Polish Forests" with every item of the mod and nothing
 * else. The entries of the mod in vanilla's tabs stay (step FA7-f); this tab only adds a place with the mod's items alone.
 *
 * <p><b>Order</b> ({@link #contents()}): the wood of every set in the order of {@link WoodSet} (the wood family in
 * vanilla's order: log, wood, stripped log and wood, planks, stairs, slab, fence, fence gate, door, trapdoor, pressure
 * plate, button, sign, hanging sign, shelf, boat, chest boat), the thin trunks, the stripped thin trunks, the root flares
 * and the underground root, the leaves, the saplings, the herb layer and litter (with the mushrooms) and the bilberries,
 * the mosses, the ground blocks, the anthill, the Tatra rocks and surface, the spawn eggs and the meat (step FA-M of 1.1,
 * {@link ModFoods}). Any item of the mod the list
 * does not name comes last in registration order, so a new item is never missing from the tab.
 *
 * <p>The tab's id is not saved in worlds (a world stores items, not tabs), so the registry snapshot (PW-11) does not list
 * it; it is a new id and never renamed.
 */
public final class ModCreativeTab {
	/** The tab's id. */
	public static final ResourceKey<CreativeModeTab> KEY = ResourceKey.create(Registries.CREATIVE_MODE_TAB,
			PolishForests.id(PolishForests.MOD_ID));
	/** The translation key of the tab's title. */
	public static final String TITLE = "itemGroup." + PolishForests.MOD_ID;

	private ModCreativeTab() {
	}

	/** Registers the tab (the mod's initializer, after the blocks, items and spawn eggs). */
	public static void register() {
		Registry.register(BuiltInRegistries.CREATIVE_MODE_TAB, KEY, FabricCreativeModeTab.builder()
				.title(Component.translatable(TITLE))
				.icon(() -> new ItemStack(ModBlocks.sapling(TreeFoliage.values()[0])))
				.displayItems((parameters, output) -> contents().forEach(output::accept))
				.build());
	}

	/** Every item of the mod in the order of the tab, each once. */
	public static List<Item> contents() {
		Set<Item> out = named();
		for (Item item : BuiltInRegistries.ITEM) {
			if (PolishForests.MOD_ID.equals(BuiltInRegistries.ITEM.getKey(item).getNamespace())) {
				out.add(item);
			}
		}
		return new ArrayList<>(out);
	}

	/** The items the tab places by name, in its order (without the catch-all of {@link #contents()}). */
	static Set<Item> named() {
		Set<Item> out = new LinkedHashSet<>();
		Map<WoodSet, WoodBoats.Set> boats = WoodBoats.all();
		for (WoodSet s : WoodSet.values()) {
			WoodBlocks w = ModBlocks.wood(s);
			WoodParts p = ModBlocks.woodParts(s);
			for (Block b : w.all()) {
				if (b == w.pressurePlate()) {
					// The door and the trapdoor after the fence gate, as in vanilla's wood family.
					add(out, p.door());
					add(out, p.trapdoor());
				}
				add(out, b);
			}
			add(out, p.sign());
			add(out, p.hangingSign());
			add(out, p.shelf());
			WoodBoats.Set boat = boats.get(s);
			if (boat != null) {
				add(out, boat.boatItem());
				add(out, boat.chestBoatItem());
			}
		}
		ModBlocks.trunks().values().forEach(b -> add(out, b));
		ModBlocks.strippedTrunks().values().forEach(b -> add(out, b));
		ModBlocks.flares().values().forEach(b -> add(out, b));
		add(out, ModBlocks.treeRoot());
		for (TreeFoliage f : TreeFoliage.values()) {
			add(out, ModBlocks.leaves(f));
		}
		for (TreeFoliage f : TreeFoliage.values()) {
			add(out, ModBlocks.sapling(f));
		}
		ModBlocks.groundPlants().values().forEach(b -> add(out, b));
		add(out, ModBlocks.bilberries());
		add(out, ModBlocks.forestMossCarpet());
		add(out, ModBlocks.sphagnumCarpet());
		add(out, ModBlocks.sphagnumBlock());
		add(out, ModBlocks.mossyPodzol());
		add(out, ModBlocks.anthill());
		ModBlocks.tatraRocks().forEach(b -> add(out, b));
		ModBlocks.tatraSurface().forEach(b -> add(out, b));
		add(out, ModEntities.roeDeerSpawnEgg());
		add(out, ModEntities.wildBoarSpawnEgg());
		add(out, ModEntities.redSquirrelSpawnEgg());
		add(out, ModEntities.eurasianJaySpawnEgg());
		// Step FA-M of 1.1: the meat after the spawn eggs (per animal the raw, then the cooked one).
		ModFoods.all().forEach(i -> add(out, i));
		return out;
	}

	/** Adds the item of {@code like}, if it has one (the wall forms of the signs and the potted saplings do not). */
	private static void add(Set<Item> out, ItemLike like) {
		Item item = like.asItem();
		if (item != Items.AIR) {
			out.add(item);
		}
	}
}
