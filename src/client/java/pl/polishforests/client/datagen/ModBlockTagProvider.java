package pl.polishforests.client.datagen;

import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.concurrent.CompletableFuture;
import net.fabricmc.fabric.api.datagen.v1.FabricPackOutput;
import net.fabricmc.fabric.api.datagen.v1.provider.FabricTagsProvider;
import net.minecraft.core.HolderLookup;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.ResourceKey;
import net.minecraft.tags.BlockTags;
import net.minecraft.tags.BlockItemTagId;
import net.minecraft.tags.BlockItemTags;
import net.minecraft.tags.ItemTags;
import net.minecraft.tags.TagKey;
import net.minecraft.world.item.Item;
import net.minecraft.world.level.block.Block;
import pl.polishforests.PolishForests;
import pl.polishforests.entity.spawn.FaunaRules;
import pl.polishforests.block.ModBlocks;
import pl.polishforests.block.GroundPlant;
import pl.polishforests.block.TreeFoliage;
import pl.polishforests.block.TreeTrunk;
import pl.polishforests.block.WoodBlocks;
import pl.polishforests.block.WoodParts;
import pl.polishforests.block.WoodSet;

import pl.polishforests.worldgen.habitat.Species;

/**
 * Block and item tags of the blocks of the mod (step V2, docs/04-pionowy-wycinek.md §3 V2): every trunk is in
 * {@code #polishforests:<species>_logs}; the species block tags of oak, birch and spruce go into the vanilla
 * {@code #oak_logs}, {@code #birch_logs} and {@code #spruce_logs} (D2: the wood of these species is vanilla), the others
 * into {@code #logs_that_burn}, and through them into {@code #logs} (leaves do not decay next to a trunk, axes cut it,
 * heightmaps and movement treat it as a log). All trunks are also in {@code #overworld_natural_logs},
 * {@code #mineable/axe} and {@code #polishforests:trunks}.
 * <p>The items (a trunk taken with silk touch) get {@code #polishforests:<species>_logs} and {@code #polishforests:trunks},
 * and every species item tag goes into {@code #logs_that_burn} (fuel, charcoal), also for oak, birch and spruce: in the
 * vanilla {@code #oak_logs} items a twig of radius 1 (2 × 2 px) would make 4 planks like a whole log (V2 review,
 * choice V2-d); the planks come from the vanilla log a trunk drops without silk touch.
 * <p>Step V7: the LITE Scots pine set (log, wood, stripped log, stripped wood) is in
 * {@code #polishforests:scots_pine_full_logs} (blocks and items; the planks recipe), which is part of the species tag
 * {@code #polishforests:scots_pine_logs}; the log is in {@code #overworld_natural_logs}, all four and the planks in
 * {@code #mineable/axe}, the planks in {@code #planks}; the leaves of the species in {@code #leaves} (and through it
 * {@code #mineable/hoe}, {@code #sword_efficient} …), the saplings in {@code #saplings}, the potted saplings in
 * {@code #flower_pots}.
 * <p>Step P2: every wood set ({@link WoodSet}) as the pine's: the four pillars in {@code #polishforests:<wood>_full_logs},
 * part of the species tag, the log in {@code #overworld_natural_logs}, the planks in {@code #planks}, the products in
 * vanilla's wood tags ({@code #wooden_stairs}, {@code #wooden_slabs}, {@code #wooden_fences}, {@code #fence_gates},
 * {@code #wooden_pressure_plates}, {@code #wooden_buttons}; through them in {@code #mineable/axe}, {@code #stairs} …),
 * blocks and items.
 */
final class ModBlockTagProvider {
	static final TagKey<Block> TRUNKS = TagKey.create(Registries.BLOCK, PolishForests.id("trunks"));
	/** Step V7: the full blocks of the LITE Scots pine set that make planks (log, wood, stripped log, stripped wood). */
	static final TagKey<Block> PINE_FULL_LOGS = TagKey.create(Registries.BLOCK, PolishForests.id("scots_pine_full_logs"));
	/** Serene Seasons: crops that grow in summer (step V12: the bilberry). */
	static final TagKey<Block> SUMMER_CROPS = TagKey.create(Registries.BLOCK,
			net.minecraft.resources.Identifier.fromNamespaceAndPath("sereneseasons", "summer_crops"));

	private ModBlockTagProvider() {
	}

	/** The species tags of the trunks: {@code polishforests:<species>_logs}, in the order of {@link TreeTrunk}. */
	static Map<Species, TagKey<Block>> speciesTags() {
		Map<Species, TagKey<Block>> out = new LinkedHashMap<>();
		for (TreeTrunk t : TreeTrunk.values()) {
			out.computeIfAbsent(t.species(), s -> TagKey.create(Registries.BLOCK, PolishForests.id(s.id() + "_logs")));
		}
		return out;
	}

	/** The vanilla block tag a species tag goes into (the item tags all go into {@code #logs_that_burn}). */
	static BlockItemTagId vanillaParent(Species s) {
		return switch (s) {
			case OAK, SESSILE_OAK -> BlockItemTags.OAK_LOGS;
			case BIRCH -> BlockItemTags.BIRCH_LOGS;
			case SPRUCE -> BlockItemTags.SPRUCE_LOGS;
			default -> BlockItemTags.LOGS_THAT_BURN;
		};
	}

	/** Step P2: the full blocks of a wood set that make planks ({@code polishforests:<wood>_full_logs}). */
	static TagKey<Block> fullLogs(WoodSet set) {
		return set == WoodSet.SCOTS_PINE ? PINE_FULL_LOGS : TagKey.create(Registries.BLOCK, PolishForests.id(set.prefix() + "_full_logs"));
	}

	static TagKey<Item> item(TagKey<Block> block) {
		return TagKey.create(Registries.ITEM, block.location());
	}

	static final class Blocks extends FabricTagsProvider.BlockTagsProvider {
		Blocks(FabricPackOutput output, CompletableFuture<HolderLookup.Provider> registries) {
			super(output, registries);
		}

		@Override
		protected void addTags(HolderLookup.Provider registries) {
			Map<Species, TagKey<Block>> species = speciesTags();
			for (TreeTrunk t : TreeTrunk.values()) {
				ResourceKey<Block> key = key(t);
				builder(species.get(t.species())).add(key);
				builder(TRUNKS).add(key);
				builder(BlockTags.OVERWORLD_NATURAL_LOGS).add(key);
				builder(BlockTags.MINEABLE_WITH_AXE).add(key);
			}
			// Step I1: a root flare belongs to its tree (the species' log tag, so axes, felling mods and leaves treat it as
			// the trunk); the underground root is no log (an axe cuts it, nothing else).
			for (pl.polishforests.block.RootFlare f : pl.polishforests.block.RootFlare.values()) {
				ResourceKey<Block> key = key(ModBlocks.flare(f));
				builder(species.get(f.species())).add(key);
				builder(TRUNKS).add(key);
				builder(BlockTags.OVERWORLD_NATURAL_LOGS).add(key);
				builder(BlockTags.MINEABLE_WITH_AXE).add(key);
			}
			builder(BlockTags.MINEABLE_WITH_AXE).add(key(ModBlocks.treeRoot()));
			// Step P1: a stripped trunk as vanilla's stripped logs: in the species' log tag (so in #logs: leaves keep, felling
			// mods follow it, fuel), not a natural log.
			for (pl.polishforests.block.StrippedTrunk t : pl.polishforests.block.StrippedTrunk.values()) {
				ResourceKey<Block> key = key(ModBlocks.stripped(t));
				builder(species.get(t.species())).add(key);
				builder(TRUNKS).add(key);
				builder(BlockTags.MINEABLE_WITH_AXE).add(key);
			}
			species.forEach((s, tag) -> builder(vanillaParent(s).block()).addTag(tag));
			for (WoodSet set : WoodSet.values()) {
				WoodBlocks w = ModBlocks.wood(set);
				for (Block b : w.fullLogs()) {
					builder(fullLogs(set)).add(key(b));
					builder(BlockTags.MINEABLE_WITH_AXE).add(key(b));
				}
				builder(species.get(set.species())).addTag(fullLogs(set));
				builder(BlockTags.OVERWORLD_NATURAL_LOGS).add(key(w.log()));
				builder(BlockItemTags.PLANKS.block()).add(key(w.planks()));
				builder(BlockTags.MINEABLE_WITH_AXE).add(key(w.planks()));
				builder(BlockItemTags.WOODEN_STAIRS.block()).add(key(w.stairs()));
				builder(BlockItemTags.WOODEN_SLABS.block()).add(key(w.slab()));
				builder(BlockItemTags.WOODEN_FENCES.block()).add(key(w.fence()));
				builder(BlockItemTags.FENCE_GATES.block()).add(key(w.fenceGate()));
				builder(BlockItemTags.WOODEN_PRESSURE_PLATES.block()).add(key(w.pressurePlate()));
				builder(BlockItemTags.WOODEN_BUTTONS.block()).add(key(w.button()));
				// Step FA7: the doors, trapdoors, signs and shelves in vanilla's tags (through them in #mineable/axe,
				// #doors, #trapdoors, #signs, #all_hanging_signs, #all_signs; villagers open #wooden_doors).
				WoodParts parts = ModBlocks.woodParts(set);
				builder(BlockItemTags.WOODEN_DOORS.block()).add(key(parts.door()));
				builder(BlockItemTags.WOODEN_TRAPDOORS.block()).add(key(parts.trapdoor()));
				builder(BlockItemTags.SIGNS.block()).add(key(parts.sign()));
				builder(BlockTags.WALL_SIGNS).add(key(parts.wallSign()));
				builder(BlockItemTags.HANGING_SIGNS.block()).add(key(parts.hangingSign()));
				builder(BlockTags.WALL_HANGING_SIGNS).add(key(parts.wallHangingSign()));
				builder(BlockItemTags.WOODEN_SHELVES.block()).add(key(parts.shelf()));
			}
			for (TreeFoliage f : TreeFoliage.values()) {
				builder(BlockItemTags.LEAVES.block()).add(key(ModBlocks.leaves(f)));
				builder(BlockItemTags.SAPLINGS.block()).add(key(ModBlocks.sapling(f)));
				builder(BlockTags.FLOWER_POTS).add(key(ModBlocks.potted(f)));
			}
			// Step V12: the herb layer and litter as vanilla's plants: trees, mushrooms and water take their place, the
			// flower beds and the litter make the inside step sound, the geophytes are flowers (bees), the bilberry a
			// summer crop of Serene Seasons.
			for (GroundPlant g : GroundPlant.values()) {
				ResourceKey<Block> key = key(ModBlocks.ground(g));
				builder(BlockTags.REPLACEABLE_BY_TREES).add(key);
				builder(BlockTags.REPLACEABLE_BY_MUSHROOMS).add(key);
				builder(BlockTags.WASHED_AWAY_BY_FLUIDS).add(key);
				if (g.kind() != GroundPlant.Kind.SEASONAL) {
					builder(BlockTags.REPLACEABLE).add(key);
				}
				if (g.kind() == GroundPlant.Kind.SEASONAL) {
					builder(BlockItemTags.FLOWERS.block()).add(key);
					builder(BlockTags.BEE_ATTRACTIVE).add(key);
				}
				if (g.kind() == GroundPlant.Kind.SEASONAL || g.kind() == GroundPlant.Kind.COVER) {
					builder(BlockTags.INSIDE_STEP_SOUND_BLOCKS).add(key);
				}
				// Step F5: the hop as vanilla's vine (climbable, a sword cuts it fast).
				if (g.kind() == GroundPlant.Kind.CLIMBER) {
					builder(BlockTags.CLIMBABLE).add(key);
					builder(BlockTags.SWORD_EFFICIENT).add(key);
				}
			}
			builder(SUMMER_CROPS).add(key(ModBlocks.ground(GroundPlant.BILBERRY)));
			// The moss carpets at the trunk bases (TreeMoss, step V12) give way to wood as the pale moss carpet does in
			// vanilla: lying logs of the dead wood (written after the trees) ran into them and ended short.
			builder(BlockTags.REPLACEABLE_BY_TREES).add(key(net.minecraft.world.level.block.Blocks.MOSS_CARPET));
			// Round 1 of the V12 review: the own moss carpet as that vanilla moss carpet (trees and the dead wood take its
			// place, a hoe breaks it fast), the mossy podzol as vanilla podzol (the grass blocks: plants, saplings and
			// mushrooms grow on it, mobs spawn on it, a shovel digs it and makes a path).
			ResourceKey<Block> forestMoss = key(ModBlocks.forestMossCarpet());
			builder(BlockTags.REPLACEABLE_BY_TREES).add(forestMoss);
			builder(BlockTags.MINEABLE_WITH_HOE).add(forestMoss);
			builder(BlockTags.COMBINATION_STEP_SOUND_BLOCKS).add(forestMoss);
			ResourceKey<Block> mossyPodzol = key(ModBlocks.mossyPodzol());
			for (TagKey<Block> t : List.of(BlockTags.GRASS_BLOCKS, BlockTags.MINEABLE_WITH_SHOVEL, BlockTags.CANNOT_REPLACE_BELOW_TREE_TRUNK,
					BlockTags.VALID_SPAWN, BlockTags.FOXES_SPAWNABLE_ON, BlockTags.WOLVES_SPAWNABLE_ON, BlockTags.SNIFFER_DIGGABLE_BLOCK,
					BlockTags.TURNS_INTO_DIRT_PATH, BlockTags.OVERRIDES_MUSHROOM_LIGHT_REQUIREMENT)) {
				builder(t).add(mossyPodzol);
			}
			// Step F4: the sphagnum carpet as the own moss carpet, the sphagnum block as the vanilla moss block (the moss
			// blocks: plants and saplings grow on it, a tree trunk does not replace it, a hoe breaks it fast).
			ResourceKey<Block> sphagnum = key(ModBlocks.sphagnumCarpet());
			builder(BlockTags.REPLACEABLE_BY_TREES).add(sphagnum);
			builder(BlockTags.MINEABLE_WITH_HOE).add(sphagnum);
			builder(BlockTags.COMBINATION_STEP_SOUND_BLOCKS).add(sphagnum);
			ResourceKey<Block> sphagnumBlock = key(ModBlocks.sphagnumBlock());
			for (TagKey<Block> t : List.of(BlockTags.MOSS_BLOCKS, BlockTags.MINEABLE_WITH_HOE,
					BlockTags.VALID_SPAWN)) {
				builder(t).add(sphagnumBlock);
			}
			// Step TT1: the Tatra rocks as the vanilla overworld stones (granite, diorite, andesite): the base stone of the
			// overworld (caves, dripstone, moss, sculk, lush caves and the other tags built on it), the ore host rock, a pickaxe.
			for (Block b : ModBlocks.tatraRocks()) {
				for (TagKey<Block> t : List.of(BlockTags.BASE_STONE_OVERWORLD, BlockTags.STONE_ORE_REPLACEABLES,
						BlockTags.MINEABLE_WITH_PICKAXE)) {
					builder(t).add(key(b));
				}
			}
			// Step TT2: the scree with a shovel; the rendzina as dirt (plants, saplings and tilling take it, with a shovel).
			List<Block> surface = ModBlocks.tatraSurface();
			builder(BlockTags.MINEABLE_WITH_SHOVEL).add(key(surface.get(0))).add(key(surface.get(1))).add(key(surface.get(2)));
			builder(BlockTags.DIRT).add(key(surface.get(2)));
			// Step TT5: the solid blocks of the mod that no vanilla tag of #blocks_motion_no_leaves takes (the logs, planks,
			// dirt and grass blocks come in through their tags, the leaves through #leaves) block motion. The heightmaps of
			// 26.3 go by #blocks_motion_in_heightmap (= #blocks_motion = #blocks_motion_no_leaves + #leaves: MOTION_BLOCKING,
			// OCEAN_FLOOR and OCEAN_FLOOR_WG) and #blocks_motion_in_heightmap_no_leaves (= #blocks_motion_no_leaves:
			// MOTION_BLOCKING_NO_LEAVES, the spawns), so the blocks go into #blocks_motion_no_leaves, which feeds both; without
			// it rain, snow and the spawns fell through the Tatra rocks and the scree to the first vanilla block (as vanilla
			// lists its stones, gravel, moss block and roots there). Review TT5 round 1: TT5 put them into #blocks_motion
			// only, which left MOTION_BLOCKING_NO_LEAVES passing through them.
			for (Block b : ModBlocks.tatraRocks()) {
				builder(BlockTags.BLOCKS_MOTION_NO_LEAVES).add(key(b));
			}
			builder(BlockTags.BLOCKS_MOTION_NO_LEAVES).add(key(surface.get(0))).add(key(surface.get(1))).add(sphagnumBlock)
					.add(key(ModBlocks.treeRoot()));
			// Step FA8: the anthill is dug with a shovel and blocks motion (rain and snow stop on the mound); a tree or the
			// dead wood written after it takes its place, as the moss carpets, so the order of the decoration does not decide
			// which of the two stands in a column.
			ResourceKey<Block> anthill = key(ModBlocks.anthill());
			for (TagKey<Block> t : List.of(BlockTags.MINEABLE_WITH_SHOVEL, BlockTags.BLOCKS_MOTION_NO_LEAVES, BlockTags.REPLACEABLE_BY_TREES)) {
				builder(t).add(anthill);
			}

			// Step FA1: the ground the forest animals of the mod appear on (FaunaSpawner): the forest soils of vanilla and of the
			// mod (mossy podzol, sphagnum block, rendzina of the Tatra forests); no sand, mud, scree or rock.
			builder(FaunaRules.SPAWNABLE_ON).add(key(net.minecraft.world.level.block.Blocks.GRASS_BLOCK))
					.add(key(net.minecraft.world.level.block.Blocks.PODZOL)).add(key(net.minecraft.world.level.block.Blocks.COARSE_DIRT))
					.add(key(net.minecraft.world.level.block.Blocks.ROOTED_DIRT)).add(key(net.minecraft.world.level.block.Blocks.MOSS_BLOCK))
					.add(key(net.minecraft.world.level.block.Blocks.DIRT)).add(mossyPodzol).add(sphagnumBlock).add(key(surface.get(2)));
		}
	}

	static final class Items extends FabricTagsProvider.ItemTagsProvider {
		Items(FabricPackOutput output, CompletableFuture<HolderLookup.Provider> registries, Blocks blocks) {
			super(output, registries, blocks);
		}

		@Override
		protected void addTags(HolderLookup.Provider registries) {
			Map<Species, TagKey<Block>> species = speciesTags();
			species.forEach((s, tag) -> {
				copy(tag, item(tag));
				builder(BlockItemTags.LOGS_THAT_BURN.item()).addTag(item(tag));
			});
			copy(TRUNKS, item(TRUNKS));
			for (WoodSet set : WoodSet.values()) {
				copy(fullLogs(set), item(fullLogs(set)));
			}
			copy(BlockItemTags.PLANKS.block(), BlockItemTags.PLANKS.item());
			for (var t : List.of(BlockItemTags.WOODEN_STAIRS, BlockItemTags.WOODEN_SLABS, BlockItemTags.WOODEN_FENCES,
					BlockItemTags.FENCE_GATES, BlockItemTags.WOODEN_PRESSURE_PLATES, BlockItemTags.WOODEN_BUTTONS,
					// Step FA7.
					BlockItemTags.WOODEN_DOORS, BlockItemTags.WOODEN_TRAPDOORS, BlockItemTags.SIGNS, BlockItemTags.HANGING_SIGNS,
					BlockItemTags.WOODEN_SHELVES)) {
				copy(t.block(), t.item());
			}
			copy(BlockItemTags.LEAVES.block(), BlockItemTags.LEAVES.item());
			copy(BlockItemTags.SAPLINGS.block(), BlockItemTags.SAPLINGS.item());
			// Step V12: the geophytes are flowers, the bilberry fruit fox food.
			copy(BlockItemTags.FLOWERS.block(), BlockItemTags.FLOWERS.item());
			builder(ItemTags.FOX_FOOD).add(BuiltInRegistries.ITEM.getResourceKey(ModBlocks.bilberries()).orElseThrow());
			copy(SUMMER_CROPS, item(SUMMER_CROPS));
			// Step FA8: the boats and chest boats of the wood sets (vanilla's #boats, #chest_boats).
			for (pl.polishforests.entity.WoodBoats.Set s : pl.polishforests.entity.WoodBoats.all().values()) {
				builder(ItemTags.BOATS).add(BuiltInRegistries.ITEM.getResourceKey(s.boatItem()).orElseThrow());
				builder(ItemTags.CHEST_BOATS).add(BuiltInRegistries.ITEM.getResourceKey(s.chestBoatItem()).orElseThrow());
			}

			// Step TT1: the Tatra rocks make stone tools and the stone recipes (furnace, stone cutter) as cobblestone.
			for (Block b : ModBlocks.tatraRocks()) {
				for (TagKey<net.minecraft.world.item.Item> t : List.of(ItemTags.STONE_TOOL_MATERIALS, ItemTags.STONE_CRAFTING_MATERIALS)) {
					builder(t).add(BuiltInRegistries.ITEM.getResourceKey(b.asItem()).orElseThrow());
				}
			}
			// Step FA-M of 1.1 (track HG): the meat is vanilla's #meat (wolves eat it, tame and breed with it) and the
			// convention tags of raw and cooked meat (other mods' recipes and foods).
			for (pl.polishforests.item.ModFoods.Meat m : pl.polishforests.item.ModFoods.Meat.values()) {
				ResourceKey<net.minecraft.world.item.Item> raw = BuiltInRegistries.ITEM.getResourceKey(pl.polishforests.item.ModFoods.raw(m)).orElseThrow();
				ResourceKey<net.minecraft.world.item.Item> cooked = BuiltInRegistries.ITEM.getResourceKey(pl.polishforests.item.ModFoods.cooked(m)).orElseThrow();
				builder(ItemTags.MEAT).add(raw).add(cooked);
				builder(net.fabricmc.fabric.api.tag.convention.v2.ConventionalItemTags.RAW_MEAT_FOODS).add(raw);
				builder(net.fabricmc.fabric.api.tag.convention.v2.ConventionalItemTags.COOKED_MEAT_FOODS).add(cooked);
			}
		}
	}

	private static ResourceKey<Block> key(TreeTrunk t) {
		return key(ModBlocks.trunk(t));
	}

	private static ResourceKey<Block> key(Block b) {
		return BuiltInRegistries.BLOCK.getResourceKey(b).orElseThrow();
	}
}
