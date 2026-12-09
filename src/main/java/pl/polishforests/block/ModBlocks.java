package pl.polishforests.block;

import java.util.ArrayList;
import java.util.Collections;
import java.util.EnumMap;
import java.util.List;
import java.util.Map;
import net.fabricmc.fabric.api.creativetab.v1.CreativeModeTabEvents;
import net.fabricmc.fabric.api.item.v1.BlockTransformerHelper;
import net.fabricmc.fabric.api.registry.FlammableBlockRegistry;
import net.minecraft.core.Direction;
import net.minecraft.core.Registry;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.ResourceKey;
import net.minecraft.core.component.DataComponents;
import net.minecraft.world.item.BlockItem;
import net.minecraft.world.item.HangingSignItem;
import net.minecraft.world.item.StandingAndWallBlockItem;
import net.minecraft.world.item.component.ItemContainerContents;
import net.minecraft.world.item.CreativeModeTabs;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.DoubleHighBlockItem;
import net.minecraft.world.item.Items;
import net.minecraft.world.food.FoodProperties;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.Blocks;
import net.minecraft.world.level.block.ButtonBlock;
import net.minecraft.world.level.block.CeilingHangingSignBlock;
import net.minecraft.world.level.block.DoorBlock;
import net.minecraft.world.level.block.ShelfBlock;
import net.minecraft.world.level.block.StandingSignBlock;
import net.minecraft.world.level.block.TrapDoorBlock;
import net.minecraft.world.level.block.WallHangingSignBlock;
import net.minecraft.world.level.block.WallSignBlock;
import net.minecraft.world.level.block.entity.BlockEntityTypes;
import net.minecraft.world.level.block.FenceBlock;
import net.minecraft.world.level.block.FenceGateBlock;
import net.minecraft.world.level.block.PressurePlateBlock;
import net.minecraft.world.level.block.SlabBlock;
import net.minecraft.world.level.block.StairBlock;
import net.minecraft.world.level.block.CarpetBlock;
import net.minecraft.world.level.block.DoublePlantBlock;
import net.minecraft.world.level.block.FlowerPotBlock;
import net.minecraft.world.level.block.RotatedPillarBlock;
import net.minecraft.world.level.block.SoundType;
import net.minecraft.world.level.block.state.BlockBehaviour;
import net.minecraft.world.level.block.state.properties.BlockSetType;
import net.minecraft.world.level.block.state.properties.WoodType;
import net.minecraft.world.level.block.state.properties.NoteBlockInstrument;
import net.minecraft.world.level.levelgen.feature.stateproviders.CopyPropertiesProvider;
import net.minecraft.world.level.material.MapColor;
import net.minecraft.world.level.material.PushReaction;
import net.minecraft.world.level.storage.loot.providers.number.ints.ContextIntProviders;
import pl.polishforests.PolishForests;

/**
 * Blocks and block items of the mod (vertical slice, step V2: the thin trunks {@link TreeTrunk}; step V7: the leaves,
 * saplings and potted saplings of the species ({@link TreeFoliage}) and the LITE wood set of the Scots pine, decision D1
 * (b): log, wood, stripped log, stripped wood and planks, the log and the wood stripped with an axe; step I1: the root
 * flares of the species {@link RootFlare} and the underground root {@value #TREE_ROOT}; step V12: the herb layer and
 * litter {@link GroundPlant} and the fruit item {@value #BILBERRIES}; round 1 of the V12 review: the forest moss carpet
 * {@value #FOREST_MOSS_CARPET} and the mossy podzol {@value #MOSSY_PODZOL}; step P1: the stripped thin trunks
 * {@link StrippedTrunk}, made by stripping a trunk with an axe, and the thinning of trunks with a sneaking axe
 * {@link TrunkAxe}; step P2: the own wood sets {@link WoodSet} of hornbeam, linden, beech, ash and Norway maple and the
 * products of the planks of every set, the Scots pine's too, {@link WoodBlocks}). The ids, properties
 * and property values go into the saved worlds; {@code RegistrySnapshotTest} compares them with
 * {@code src/test/resources/registry_snapshot.txt} and they are frozen after checkpoint CP-B (PW-11, ZW-4).
 */
public final class ModBlocks {
	private static final Map<TreeTrunk, TrunkBlock> TRUNKS = new EnumMap<>(TreeTrunk.class);
	private static final Map<TreeFoliage, SpeciesLeavesBlock> LEAVES = new EnumMap<>(TreeFoliage.class);
	private static final Map<TreeFoliage, SpeciesSaplingBlock> SAPLINGS = new EnumMap<>(TreeFoliage.class);
	private static final Map<TreeFoliage, FlowerPotBlock> POTTED = new EnumMap<>(TreeFoliage.class);
	/** Step I1: the root flares of the species and the underground root. */
	private static final Map<RootFlare, RootFlareBlock> FLARES = new EnumMap<>(RootFlare.class);
	private static TrunkBlock treeRoot;
	/** Step V12: the herb layer and litter blocks and the bilberry fruit. */
	private static final Map<GroundPlant, Block> GROUND = new EnumMap<>(GroundPlant.class);
	private static Item bilberries;
	/** Round 1 of the V12 review: the own moss carpet and the podzol under feather moss. */
	private static Block forestMossCarpet;
	private static Block mossyPodzol;
	private static Block anthill;
	/** Step F4: the sphagnum of the bogs, a carpet and a ground block. */
	private static Block sphagnumCarpet;
	private static Block sphagnumBlock;
	/** Step TT1: the rocks of the Tatra massif, in the order of {@link #TATRA_ROCKS}. */
	private static final List<Block> TATRA_ROCK_BLOCKS = new ArrayList<>();
	/** Step TT2: the surface blocks of the Tatras, in the order of {@link #TATRA_SURFACE}. */
	private static final List<Block> TATRA_SURFACE_BLOCKS = new ArrayList<>();
	/** Step P1: the stripped thin trunks. */
	private static final Map<StrippedTrunk, TrunkBlock> STRIPPED = new EnumMap<>(StrippedTrunk.class);
	/** Step P2: the wood sets (the Scots pine's with the LITE blocks of V7). */
	private static final Map<WoodSet, WoodBlocks> WOODS = new EnumMap<>(WoodSet.class);
	/** Step FA7: the doors, trapdoors, signs and shelves of the wood sets. */
	private static final Map<WoodSet, WoodParts> PARTS = new EnumMap<>(WoodSet.class);
	/** Hardness and blast resistance of the underground root: as vanilla mangrove roots, quicker than a log. */
	private static final float ROOT_STRENGTH = 0.7F;
	/** Every block of the mod in registration order. */
	private static final List<Block> ALL = new ArrayList<>();
	/** Hardness and blast resistance of a trunk: as a vanilla log. */
	private static final float STRENGTH = 2.0F;
	/** Fire: catches and burns like a vanilla log ({@code FireBlock}: logs 5, 5). */
	private static final int IGNITE_ODDS = 5;
	private static final int BURN_ODDS = 5;
	/** Falling leaf particles per animate tick of a broadleaf leaf block (as vanilla oak) and of the needles. */
	private static final float LEAF_PARTICLES = 0.01F;
	private static final float NEEDLE_PARTICLES = 0.002F;

	/** The LITE wood set of the Scots pine (D1 b), set by {@link #registerContent()}. */
	private static Block pineLog;
	private static Block pineWood;
	private static Block strippedPineLog;
	private static Block strippedPineWood;
	private static Block pinePlanks;

	private ModBlocks() {
	}

	/** Registers the blocks and items, their flammability, axe stripping and their place in the creative tabs. */
	public static void register() {
		registerContent();
		FlammableBlockRegistry fire = FlammableBlockRegistry.getDefaultInstance();
		for (TrunkBlock b : TRUNKS.values()) {
			fire.add(b, IGNITE_ODDS, BURN_ODDS);
		}
		for (RootFlareBlock b : FLARES.values()) {
			fire.add(b, IGNITE_ODDS, BURN_ODDS);
		}
		fire.add(treeRoot, IGNITE_ODDS, BURN_ODDS);
		// As the vanilla FireBlock: leaves 30 / 60, logs 5 / 5, planks 5 / 20.
		for (SpeciesLeavesBlock b : LEAVES.values()) {
			fire.add(b, 30, 60);
		}
		// Step P2: every wood set as vanilla's wood (FireBlock: logs and wood 5 / 5; planks, slabs, stairs, fences and fence
		// gates 5 / 20; buttons and pressure plates do not burn).
		for (WoodBlocks w : WOODS.values()) {
			for (Block b : w.fullLogs()) {
				fire.add(b, IGNITE_ODDS, BURN_ODDS);
			}
			for (Block b : List.of(w.planks(), w.stairs(), w.slab(), w.fence(), w.fenceGate())) {
				fire.add(b, 5, 20);
			}
		}
		// Step FA7: the shelves burn as vanilla's (FireBlock 30 / 20); doors, trapdoors and signs do not (as vanilla's). The
		// signs, hanging signs and shelves get the block entities of vanilla's (text, items), so the block entity types
		// accept them (Fabric API: the valid blocks of a vanilla type; the renderers of the types draw the text and items).
		for (WoodParts w : PARTS.values()) {
			fire.add(w.shelf(), 30, 20);
			BlockEntityTypes.SIGN.addValidBlock(w.sign());
			BlockEntityTypes.SIGN.addValidBlock(w.wallSign());
			BlockEntityTypes.HANGING_SIGN.addValidBlock(w.hangingSign());
			BlockEntityTypes.HANGING_SIGN.addValidBlock(w.wallHangingSign());
			BlockEntityTypes.SHELF.addValidBlock(w.shelf());
		}
		// Step V12: the herb layer as vanilla plants (FireBlock: grass and flowers 60 / 100, leaf litter 60 / 100).
		for (Block b : GROUND.values()) {
			fire.add(b, 60, 100);
		}
		fire.add(forestMossCarpet, 60, 100);
		// Step FA8: the anthill of needles and twigs as leaves (FireBlock 30 / 60); its ant particles.
		fire.add(anthill, 30, 60);
		ModParticles.register();
		for (TrunkBlock b : STRIPPED.values()) {
			fire.add(b, IGNITE_ODDS, BURN_ODDS);
		}
		// Axe stripping of the full log and wood, keeping the axis; step P1: of every thin trunk into the stripped trunk of
		// its species, keeping the radius, the parent and the water (all four pine barks give the one stripped pine trunk).
		// Step P2: the log and wood of every wood set (the Scots pine's since V7).
		for (WoodBlocks w : WOODS.values()) {
			BlockTransformerHelper.registerStripping(w.log(), new CopyPropertiesProvider(w.strippedLog()));
			BlockTransformerHelper.registerStripping(w.wood(), new CopyPropertiesProvider(w.strippedWood()));
		}
		for (TreeTrunk t : TreeTrunk.values()) {
			BlockTransformerHelper.registerStripping(TRUNKS.get(t), new CopyPropertiesProvider(STRIPPED.get(StrippedTrunk.of(t))));
		}
		TrunkAxe.register();
		CreativeModeTabEvents.modifyOutputEvent(CreativeModeTabs.NATURAL_BLOCKS).register(out -> {
			Item previous = Items.PALE_OAK_LOG;
			for (TrunkBlock b : TRUNKS.values()) {
				out.insertAfter(previous, b);
				previous = b.asItem();
			}
			for (WoodBlocks w : WOODS.values()) {
				out.insertAfter(previous, w.log());
				previous = w.log().asItem();
			}
			for (RootFlareBlock b : FLARES.values()) {
				out.insertAfter(previous, b);
				previous = b.asItem();
			}
			out.insertAfter(previous, treeRoot);
			previous = treeRoot.asItem();
			for (TrunkBlock b : STRIPPED.values()) {
				out.insertAfter(previous, b);
				previous = b.asItem();
			}
			previous = Items.PALE_OAK_LEAVES;
			for (SpeciesLeavesBlock b : LEAVES.values()) {
				out.insertAfter(previous, b);
				previous = b.asItem();
			}
			previous = Items.PALE_OAK_SAPLING;
			for (SpeciesSaplingBlock b : SAPLINGS.values()) {
				out.insertAfter(previous, b);
				previous = b.asItem();
			}
			// Step V12: the herb layer and litter after the vanilla bush.
			previous = Items.BUSH;
			for (Block b : GROUND.values()) {
				out.insertAfter(previous, b);
				previous = b.asItem();
			}
			out.insertAfter(Items.MOSS_CARPET, forestMossCarpet);
			out.insertAfter(Items.PODZOL, mossyPodzol);
			out.insertAfter(mossyPodzol.asItem(), anthill);

			// Step TT1: the Tatra rocks after the vanilla deepslate.
			previous = Items.DEEPSLATE;
			for (Block b : TATRA_ROCK_BLOCKS) {
				out.insertAfter(previous, b);
				previous = b.asItem();
			}
			// Step TT2: the Tatra scree and the rendzina after the vanilla gravel.
			previous = Items.GRAVEL;
			for (Block b : TATRA_SURFACE_BLOCKS) {
				out.insertAfter(previous, b);
				previous = b.asItem();
			}
		});
		CreativeModeTabEvents.modifyOutputEvent(CreativeModeTabs.FOOD_AND_DRINKS).register(out ->
				out.insertAfter(Items.SWEET_BERRIES, bilberries));
		CreativeModeTabEvents.modifyOutputEvent(CreativeModeTabs.BUILDING_BLOCKS).register(out -> {
			Item previous = Items.PALE_OAK_BUTTON;
			for (Map.Entry<WoodSet, WoodBlocks> e : WOODS.entrySet()) {
				WoodBlocks w = e.getValue();
				for (Block b : w.all()) {
					out.insertAfter(previous, b);
					previous = b.asItem();
					// Step FA7: the door and the trapdoor after the fence gate, in vanilla's order of a wood family.
					if (b == w.fenceGate()) {
						WoodParts parts = PARTS.get(e.getKey());
						out.insertAfter(previous, parts.door());
						out.insertAfter(parts.door().asItem(), parts.trapdoor());
						previous = parts.trapdoor().asItem();
					}
				}
			}
		});
		// Step FA7: the shelves after vanilla's poplar shelf, the signs and hanging signs after its poplar hanging sign (the
		// last wood of the overworld in vanilla's functional blocks tab), in the order of the sets.
		CreativeModeTabEvents.modifyOutputEvent(CreativeModeTabs.FUNCTIONAL_BLOCKS).register(out -> {
			Item shelf = Items.POPLAR_SHELF;
			Item sign = Items.POPLAR_HANGING_SIGN;
			for (WoodParts w : PARTS.values()) {
				out.insertAfter(shelf, w.shelf());
				shelf = w.shelf().asItem();
				out.insertAfter(sign, w.sign());
				out.insertAfter(w.sign().asItem(), w.hangingSign());
				sign = w.hangingSign().asItem();
			}
		});
	}

	/**
	 * Only the registry entries (blocks and block items), without the Fabric API registries: {@link #register()} in the
	 * game, alone in the unit tests that compare the registry with the snapshot.
	 */
	public static void registerContent() {
		if (!TRUNKS.isEmpty()) {
			throw new IllegalStateException("The blocks of " + PolishForests.MOD_ID + " are already registered");
		}
		for (TreeTrunk t : TreeTrunk.values()) {
			TrunkBlock block = (TrunkBlock) block(t.id(), TrunkBlock::new, trunkProperties(t));
			item(t.id(), block, woodFuel());
			TRUNKS.put(t, block);
		}
		pineLog = block("scots_pine_log", RotatedPillarBlock::new, Blocks.logProperties(MapColor.WOOD, MapColor.PODZOL, SoundType.WOOD));
		item("scots_pine_log", pineLog, woodFuel());
		pineWood = block("scots_pine_wood", RotatedPillarBlock::new, Blocks.logProperties(MapColor.PODZOL, MapColor.PODZOL, SoundType.WOOD));
		item("scots_pine_wood", pineWood, woodFuel());
		strippedPineLog = block("stripped_scots_pine_log", RotatedPillarBlock::new,
				Blocks.logProperties(MapColor.WOOD, MapColor.WOOD, SoundType.WOOD));
		item("stripped_scots_pine_log", strippedPineLog, woodFuel());
		strippedPineWood = block("stripped_scots_pine_wood", RotatedPillarBlock::new,
				Blocks.logProperties(MapColor.WOOD, MapColor.WOOD, SoundType.WOOD));
		item("stripped_scots_pine_wood", strippedPineWood, woodFuel());
		pinePlanks = block("scots_pine_planks", Block::new, BlockBehaviour.Properties.of().mapColor(MapColor.WOOD)
				.instrument(NoteBlockInstrument.BASS).strength(2.0F, 3.0F).sound(SoundType.WOOD).ignitedByLava());
		item("scots_pine_planks", pinePlanks, woodFuel());
		for (TreeFoliage f : TreeFoliage.values()) {
			float particles = f.conifer() ? NEEDLE_PARTICLES : LEAF_PARTICLES;
			SpeciesLeavesBlock leaves = (SpeciesLeavesBlock) block(f.leavesId(), p -> f.marcescent()
					? new MarcescentLeavesBlock(f, particles, p) : new SpeciesLeavesBlock(f, particles, p),
					Blocks.leavesProperties(SoundType.GRASS));
			item(f.leavesId(), leaves, new Item.Properties().compostable(ContextIntProviders.COMPOSTABLE_LOW));
			LEAVES.put(f, leaves);
			SpeciesSaplingBlock sapling = (SpeciesSaplingBlock) block(f.saplingId(), p -> new SpeciesSaplingBlock(f, p),
					BlockBehaviour.Properties.of().mapColor(MapColor.PLANT).noCollision().randomTicks().instabreak()
							.sound(SoundType.GRASS).pushReaction(PushReaction.POPPED));
			item(f.saplingId(), sapling, new Item.Properties().compostable(ContextIntProviders.COMPOSTABLE_LOW)
					.cookingFuel(ContextIntProviders.COOKING_TIME_DRY_PLANTS));
			SAPLINGS.put(f, sapling);
			POTTED.put(f, (FlowerPotBlock) block(f.pottedId(), p -> new FlowerPotBlock(sapling, p), Blocks.flowerPotProperties()));
		}
		// Step I1 (roots), registered after the frozen blocks of CP-B: a root flare per species and the underground root.
		for (RootFlare f : RootFlare.values()) {
			RootFlareBlock block = (RootFlareBlock) block(f.id(), p -> new RootFlareBlock(p, f.flat()), trunkProperties(f.trunk()));
			item(f.id(), block, woodFuel());
			FLARES.put(f, block);
		}
		treeRoot = (TrunkBlock) block(TREE_ROOT, TrunkBlock::new, BlockBehaviour.Properties.of().mapColor(MapColor.DIRT)
				.instrument(NoteBlockInstrument.BASS).strength(ROOT_STRENGTH).sound(SoundType.MANGROVE_ROOTS).ignitedByLava());
		item(TREE_ROOT, treeRoot, woodFuel());
		// Step V12 (herb layer, litter, decision PW-6), registered after the frozen blocks of CP-B.
		bilberries = Registry.register(BuiltInRegistries.ITEM, ResourceKey.create(Registries.ITEM, PolishForests.id(BILBERRIES)),
				new Item(new Item.Properties().setId(ResourceKey.create(Registries.ITEM, PolishForests.id(BILBERRIES)))
						.food(BILBERRY_FOOD).compostable(ContextIntProviders.COMPOSTABLE_LOW)));
		// Step O2: the dwarf shrub and the litter have no collision through their classes, not noCollision(), which also
		// turns off the occlusion of their moss layer (FloorCulling).
		for (GroundPlant g : GroundPlant.values()) {
			Block block = switch (g.kind()) {
				case BERRY_SHRUB -> block(g.id(), p -> new BerryShrubBlock(ModBlocks::bilberries, p), BlockBehaviour.Properties.of()
						.mapColor(MapColor.PLANT).replaceable().randomTicks().instabreak().sound(SoundType.GRASS).ignitedByLava()
						.pushReaction(PushReaction.POPPED));
				case SEASONAL -> block(g.id(), p -> new SeasonalPlantBlock(g, p), BlockBehaviour.Properties.of().mapColor(MapColor.PLANT)
						.noCollision().sound(SoundType.PINK_PETALS).pushReaction(PushReaction.POPPED));
				case COVER -> block(g.id(), GroundCoverBlock::new, BlockBehaviour.Properties.of().mapColor(MapColor.COLOR_BROWN)
						.replaceable().sound(SoundType.LEAF_LITTER).pushReaction(PushReaction.POPPED));
				case TALL -> block(g.id(), DoublePlantBlock::new, BlockBehaviour.Properties.of().mapColor(MapColor.PLANT)
						.replaceable().noCollision().instabreak().sound(SoundType.GRASS).offsetType(BlockBehaviour.OffsetType.XZ)
						.ignitedByLava().pushReaction(PushReaction.POPPED));
				case HERB -> block(g.id(), p -> new SeasonalHerbBlock(g, p), BlockBehaviour.Properties.of().mapColor(MapColor.PLANT)
						.replaceable().noCollision().instabreak().sound(SoundType.GRASS).offsetType(BlockBehaviour.OffsetType.XZ)
						.ignitedByLava().pushReaction(PushReaction.POPPED));
				// Step F5: the hop, a climber on trunks and shrubs as vanilla's vine.
				case CLIMBER -> block(g.id(), p -> new ClimberBlock(g, p), BlockBehaviour.Properties.of().mapColor(MapColor.PLANT)
						.replaceable().noCollision().strength(0.2F).sound(SoundType.VINE).ignitedByLava()
						.pushReaction(PushReaction.POPPED));
				// Step C3: the tall nettle and the tall yellow iris, double plants with the properties of the one-block herbs.
				case TALL_HERB -> block(g.id(), p -> new SeasonalTallHerbBlock(g, p), BlockBehaviour.Properties.of()
						.mapColor(MapColor.PLANT).replaceable().noCollision().instabreak().sound(SoundType.GRASS)
						.offsetType(BlockBehaviour.OffsetType.XZ).ignitedByLava().pushReaction(PushReaction.POPPED));
			};
			// The double plants compost as vanilla's large fern (medium), the others as its fern (low).
			Item.Properties props = new Item.Properties().compostable(g.doubleHigh()
					? ContextIntProviders.COMPOSTABLE_MEDIUM : ContextIntProviders.COMPOSTABLE_LOW);
			if (g.doubleHigh()) {
				ResourceKey<Item> key = ResourceKey.create(Registries.ITEM, PolishForests.id(g.id()));
				DoubleHighBlockItem item = new DoubleHighBlockItem(block, props.setId(key).useBlockDescriptionPrefix());
				item.registerBlocks(Item.BY_BLOCK, item);
				Registry.register(BuiltInRegistries.ITEM, key, item);
			} else {
				item(g.id(), block, props);
			}
			GROUND.put(g, block);
		}
		// Round 1 of the V12 review, registered after the blocks of V12: the moss at the trunk bases and on the floor of the
		// broadleaved forests of the slice as the own feather moss (the moss layer of the pine forest; the vanilla moss
		// carpet read as yellow-olive rugs), and the podzol under the trunks and the root flares of the pine forests,
		// overgrown with it (no plant can stand in these cells, and the bare podzol read as orange squares at every trunk).
		forestMossCarpet = block(FOREST_MOSS_CARPET, CarpetBlock::new, BlockBehaviour.Properties.of().mapColor(MapColor.COLOR_GREEN)
				.strength(0.1F).sound(SoundType.MOSS_CARPET).pushReaction(PushReaction.POPPED));
		item(FOREST_MOSS_CARPET, forestMossCarpet, new Item.Properties().compostable(ContextIntProviders.COMPOSTABLE_LOW));
		mossyPodzol = block(MOSSY_PODZOL, Block::new, BlockBehaviour.Properties.of().mapColor(MapColor.PODZOL).strength(0.5F)
				.sound(SoundType.MOSS));
		item(MOSSY_PODZOL, mossyPodzol, new Item.Properties());
		// Step P1, registered after the blocks of V12: the stripped thin trunks (the properties of a trunk, PW-11).
		for (StrippedTrunk t : StrippedTrunk.values()) {
			TrunkBlock block = (TrunkBlock) block(t.id(), TrunkBlock::new, BlockBehaviour.Properties.of().mapColor(t.mapColor())
					.instrument(NoteBlockInstrument.BASS).strength(STRENGTH).sound(SoundType.WOOD).ignitedByLava());
			item(t.id(), block, woodFuel());
			STRIPPED.put(t, block);
		}
		// Step P2, registered after the blocks of P1: the products of the Scots pine planks, then the wood sets of the other
		// species (the order of WoodSet).
		WOODS.put(WoodSet.SCOTS_PINE, products(WoodSet.SCOTS_PINE, pineLog, pineWood, strippedPineLog, strippedPineWood, pinePlanks));
		for (WoodSet w : WoodSet.values()) {
			if (w != WoodSet.SCOTS_PINE) {
				WOODS.put(w, woodSet(w));
			}
		}
		// Step F4, registered after the wood sets: the sphagnum of the bog woodland, the moist pine forest's hollows and the
		// raised bog, a carpet over the peat and the ground block of the peat's living top (the plant layer turns the vanilla
		// moss block of the bog peat into it; the terrain keeps its moss block).
		sphagnumCarpet = block(SPHAGNUM_CARPET, CarpetBlock::new, BlockBehaviour.Properties.of().mapColor(MapColor.COLOR_LIGHT_GREEN)
				.strength(0.1F).sound(SoundType.MOSS_CARPET).pushReaction(PushReaction.POPPED));
		item(SPHAGNUM_CARPET, sphagnumCarpet, new Item.Properties().compostable(ContextIntProviders.COMPOSTABLE_LOW));
		sphagnumBlock = block(SPHAGNUM_BLOCK, Block::new, BlockBehaviour.Properties.of().mapColor(MapColor.COLOR_LIGHT_GREEN)
				.strength(0.1F).sound(SoundType.MOSS));
		item(SPHAGNUM_BLOCK, sphagnumBlock, new Item.Properties().compostable(ContextIntProviders.COMPOSTABLE_MEDIUM));
		// Step TT1, registered after the sphagnum: the rocks of the Tatra massif, with the properties of vanilla stone
		// (hardness, blast resistance, a pickaxe for the drop) in their own map colors; each drops itself.
		MapColor[] rockColors = {MapColor.STONE, MapColor.COLOR_GRAY, MapColor.TERRACOTTA_WHITE, MapColor.QUARTZ};
		for (int r = 0; r < TATRA_ROCKS.size(); r++) {
			String id = TATRA_ROCKS.get(r);
			Block b = block(id, Block::new, BlockBehaviour.Properties.of().mapColor(rockColors[r])
					.instrument(NoteBlockInstrument.BASEDRUM).requiresCorrectToolForDrops().strength(1.5F, 6.0F));
			item(id, b, new Item.Properties());
			TATRA_ROCK_BLOCKS.add(b);
		}
		// Step TT2, registered after the rocks: the scree of the granite and the limestone (loose but not falling, so the
		// cones keep their slopes: as vanilla gravel without the fall, a shovel) and the rendzina, the black soil of the
		// limestone (as vanilla dirt).
		BlockBehaviour.Properties scree = BlockBehaviour.Properties.of().instrument(NoteBlockInstrument.SNARE).strength(0.6F)
				.sound(SoundType.GRAVEL);
		Block[] surface = {
				block(GRANITE_SCREE, Block::new, scree.mapColor(MapColor.STONE)),
				block(LIMESTONE_SCREE, Block::new, BlockBehaviour.Properties.of().instrument(NoteBlockInstrument.SNARE).strength(0.6F)
						.sound(SoundType.GRAVEL).mapColor(MapColor.TERRACOTTA_WHITE)),
				block(RENDZINA, Block::new, BlockBehaviour.Properties.of().mapColor(MapColor.COLOR_BLACK).strength(0.5F)
						.sound(SoundType.GRAVEL))};
		for (int s = 0; s < surface.length; s++) {
			item(TATRA_SURFACE.get(s), surface[s], new Item.Properties());
			TATRA_SURFACE_BLOCKS.add(surface[s]);
		}
		// Step FA7, registered last: the doors, trapdoors, signs and shelves of every wood set (the order of WoodSet).
		for (WoodSet w : WoodSet.values()) {
			PARTS.put(w, parts(w, WOODS.get(w)));
		}
		// Step FA8, registered last: the mound of the red wood ant (needles and twigs: dug as rooted dirt, burns as litter).
		anthill = block(ANTHILL, AnthillBlock::new, BlockBehaviour.Properties.of().mapColor(MapColor.COLOR_BROWN).strength(0.5F)
				.sound(SoundType.ROOTED_DIRT).ignitedByLava());
		item(ANTHILL, anthill, new Item.Properties());
	}

	/**
	 * Step FA7: the door, trapdoor, standing and wall sign, hanging and wall hanging sign and shelf of a wood set, each with
	 * the properties of vanilla's oak one (hardness, sound, collision, the pop on a piston) in the map color of the planks
	 * (the hanging signs in the color of the log, as vanilla's), the block set type and wood type of the set
	 * ({@link WoodSet#blockSetType()}, {@link WoodSet#woodType()}), and the items of vanilla's: the door a double high
	 * block item, the signs 16 to a stack with their text, the shelf with an empty container, the fuel of vanilla's items.
	 * The wall forms take the loot table and the name of their standing form (vanilla's {@code wallVariant}).
	 */
	private static WoodParts parts(WoodSet w, WoodBlocks wood) {
		MapColor color = wood.planks().defaultMapColor();
		MapColor logColor = wood.log().defaultMapColor();
		String p = w.prefix();
		Block door = block(p + "_door", q -> new DoorBlock(w.blockSetType(), q),
				BlockBehaviour.Properties.ofFullCopy(Blocks.OAK_DOOR).mapColor(color));
		item(p + "_door", door, q -> new DoubleHighBlockItem(door, q),
				new Item.Properties().cookingFuel(ContextIntProviders.COOKING_TIME_WOOD_ITEMS_LARGE));
		Block trapdoor = block(p + "_trapdoor", q -> new TrapDoorBlock(w.blockSetType(), q),
				BlockBehaviour.Properties.ofFullCopy(Blocks.OAK_TRAPDOOR).mapColor(color));
		item(p + "_trapdoor", trapdoor, woodFuel());
		Block sign = block(p + "_sign", q -> new StandingSignBlock(w.woodType(), q), signProperties(color));
		Block wallSign = block(p + "_wall_sign", q -> new WallSignBlock(w.woodType(), q), wallVariant(sign, signProperties(color)));
		item(p + "_sign", sign, q -> new StandingAndWallBlockItem(sign, wallSign, Direction.DOWN, q), new Item.Properties()
				.cookingFuel(ContextIntProviders.COOKING_TIME_WOOD_ITEMS_LARGE).stacksTo(16).signText());
		Block hanging = block(p + "_hanging_sign", q -> new CeilingHangingSignBlock(w.woodType(), q), signProperties(logColor));
		Block wallHanging = block(p + "_wall_hanging_sign", q -> new WallHangingSignBlock(w.woodType(), q),
				wallVariant(hanging, signProperties(logColor)));
		item(p + "_hanging_sign", hanging, q -> new HangingSignItem(hanging, wallHanging, q), new Item.Properties()
				.cookingFuel(ContextIntProviders.COOKING_TIME_HANGING_SIGNS).stacksTo(16).signText());
		Block shelf = block(p + "_shelf", ShelfBlock::new, BlockBehaviour.Properties.ofFullCopy(Blocks.OAK_SHELF).mapColor(color));
		item(p + "_shelf", shelf, new Item.Properties().component(DataComponents.CONTAINER, ItemContainerContents.EMPTY)
				.cookingFuel(ContextIntProviders.COOKING_TIME_WOOD_BLOCKS));
		return new WoodParts(door, trapdoor, sign, wallSign, hanging, wallHanging, shelf);
	}

	/** Step FA7: the properties of vanilla's signs and hanging signs (no collision, a solid block for the pistons). */
	private static BlockBehaviour.Properties signProperties(MapColor color) {
		return BlockBehaviour.Properties.of().mapColor(color).forceSolidOn().instrument(NoteBlockInstrument.BASS).noCollision()
				.strength(1.0F).ignitedByLava();
	}

	/** Step FA7: the wall form of a sign takes the loot table and the name of the standing form (vanilla's wallVariant). */
	private static BlockBehaviour.Properties wallVariant(Block standing, BlockBehaviour.Properties properties) {
		return properties.overrideLootTable(standing.getLootTable()).overrideDescription(standing.getDescriptionId());
	}

	/** Step FA7: the doors, trapdoors, signs and shelf of a wood set. */
	public static WoodParts woodParts(WoodSet w) {
		return registered(PARTS.get(w));
	}

	public static Map<WoodSet, WoodParts> woodPartSets() {
		return Collections.unmodifiableMap(PARTS);
	}

	/**
	 * Step P2: the four pillars and the planks of a wood set with the properties of vanilla's (the map colors of the bark
	 * of {@link WoodSet#trunk()} and of the bare wood of {@link WoodSet#stripped()}), then the products of the planks.
	 */
	private static WoodBlocks woodSet(WoodSet w) {
		MapColor bare = w.stripped().mapColor();
		MapColor bark = w.trunk().mapColor();
		String p = w.prefix();
		Block log = block(p + "_log", RotatedPillarBlock::new, Blocks.logProperties(bare, bark, SoundType.WOOD));
		item(p + "_log", log, woodFuel());
		Block wood = block(p + "_wood", RotatedPillarBlock::new, BlockBehaviour.Properties.of().mapColor(bark)
				.instrument(NoteBlockInstrument.BASS).strength(STRENGTH).sound(SoundType.WOOD).ignitedByLava());
		item(p + "_wood", wood, woodFuel());
		Block strippedLog = block("stripped_" + p + "_log", RotatedPillarBlock::new, Blocks.logProperties(bare, bare, SoundType.WOOD));
		item("stripped_" + p + "_log", strippedLog, woodFuel());
		Block strippedWood = block("stripped_" + p + "_wood", RotatedPillarBlock::new, BlockBehaviour.Properties.of().mapColor(bare)
				.instrument(NoteBlockInstrument.BASS).strength(STRENGTH).sound(SoundType.WOOD).ignitedByLava());
		item("stripped_" + p + "_wood", strippedWood, woodFuel());
		Block planks = block(w.planksId(), Block::new, BlockBehaviour.Properties.of().mapColor(bare)
				.instrument(NoteBlockInstrument.BASS).strength(2.0F, 3.0F).sound(SoundType.WOOD).ignitedByLava());
		item(w.planksId(), planks, woodFuel());
		return products(w, log, wood, strippedLog, strippedWood, planks);
	}

	/**
	 * Step P2: stairs, slab, fence, fence gate, pressure plate and button of the planks, each with the properties of vanilla's
	 * oak one (hardness, sound, collision, the view blocking of stairs and slabs) in the map color of the planks, the oak
	 * block set and wood type (the sounds of the gate, the plate and the button; the button stays pressed 30 ticks), and the
	 * fuel of vanilla's items.
	 */
	private static WoodBlocks products(WoodSet w, Block log, Block wood, Block strippedLog, Block strippedWood, Block planks) {
		MapColor color = planks.defaultMapColor();
		String p = w.prefix();
		Block stairs = block(p + "_stairs", q -> new StairBlock(planks.defaultBlockState(), q),
				BlockBehaviour.Properties.ofFullCopy(Blocks.OAK_STAIRS).mapColor(color));
		item(p + "_stairs", stairs, woodFuel());
		Block slab = block(p + "_slab", SlabBlock::new, BlockBehaviour.Properties.ofFullCopy(Blocks.OAK_SLAB).mapColor(color));
		item(p + "_slab", slab, new Item.Properties().cookingFuel(ContextIntProviders.COOKING_TIME_WOOD_SLABS));
		Block fence = block(p + "_fence", FenceBlock::new, BlockBehaviour.Properties.ofFullCopy(Blocks.OAK_FENCE).mapColor(color));
		item(p + "_fence", fence, woodFuel());
		Block gate = block(p + "_fence_gate", q -> new FenceGateBlock(WoodType.OAK, q),
				BlockBehaviour.Properties.ofFullCopy(Blocks.OAK_FENCE_GATE).mapColor(color));
		item(p + "_fence_gate", gate, woodFuel());
		Block plate = block(p + "_pressure_plate", q -> new PressurePlateBlock(BlockSetType.OAK, q),
				BlockBehaviour.Properties.ofFullCopy(Blocks.OAK_PRESSURE_PLATE).mapColor(color));
		item(p + "_pressure_plate", plate, woodFuel());
		Block button = block(p + "_button", q -> new ButtonBlock(BlockSetType.OAK, 30, q),
				BlockBehaviour.Properties.ofFullCopy(Blocks.OAK_BUTTON));
		item(p + "_button", button, new Item.Properties().cookingFuel(ContextIntProviders.COOKING_TIME_WOOD_ITEMS_EXTRA_SMALL));
		return new WoodBlocks(log, wood, strippedLog, strippedWood, planks, stairs, slab, fence, gate, plate, button);
	}

	/** Step P2: the blocks of a wood set. */
	public static WoodBlocks wood(WoodSet w) {
		return registered(WOODS.get(w));
	}

	public static Map<WoodSet, WoodBlocks> woodSets() {
		return Collections.unmodifiableMap(WOODS);
	}


	/** Block and item path of the own moss carpet (round 1 of the V12 review). */
	public static final String FOREST_MOSS_CARPET = "forest_moss_carpet";
	/** Block and item path of the podzol under feather moss (round 1 of the V12 review). */
	public static final String MOSSY_PODZOL = "mossy_podzol";
	/** Block and item paths of the sphagnum (step F4). */
	public static final String SPHAGNUM_CARPET = "sphagnum_carpet";
	public static final String SPHAGNUM_BLOCK = "sphagnum_block";

	/**
	 * Block and item paths of the Tatra rocks (step TT1): the gray granite of the High Tatras, the gneiss of the crystalline
	 * core of the Western Tatras, the limestone and the dolomite of the regle and the Belianske Tatras.
	 */
	public static final String TATRA_GRANITE = "tatra_granite";
	public static final String GNEISS = "gneiss";
	public static final String LIMESTONE = "limestone";
	public static final String DOLOMITE = "dolomite";
	public static final List<String> TATRA_ROCKS = List.of(TATRA_GRANITE, GNEISS, LIMESTONE, DOLOMITE);

	/** Block and item paths of the surface of the Tatras (step TT2): the granite and limestone scree, the rendzina. */
	public static final String GRANITE_SCREE = "granite_scree";
	public static final String LIMESTONE_SCREE = "limestone_scree";
	public static final String RENDZINA = "rendzina";
	public static final List<String> TATRA_SURFACE = List.of(GRANITE_SCREE, LIMESTONE_SCREE, RENDZINA);

	/** The Tatra surface blocks (step TT2), in the order of {@link #TATRA_SURFACE}. */
	public static List<Block> tatraSurface() {
		return Collections.unmodifiableList(registered(TATRA_SURFACE_BLOCKS.isEmpty() ? null : TATRA_SURFACE_BLOCKS));
	}

	/** The Tatra rock blocks (step TT1), in the order of {@link #TATRA_ROCKS}. */
	public static List<Block> tatraRocks() {
		return Collections.unmodifiableList(registered(TATRA_ROCK_BLOCKS.isEmpty() ? null : TATRA_ROCK_BLOCKS));
	}

	/** The sphagnum carpet over the peat of the bogs (step F4). */
	public static Block sphagnumCarpet() {
		return registered(sphagnumCarpet);
	}

	/** The sphagnum ground block, the living top of the peat (step F4). */
	public static Block sphagnumBlock() {
		return registered(sphagnumBlock);
	}

	/** The own moss carpet: the feather moss of the forest floor (round 1 of the V12 review). */
	public static Block forestMossCarpet() {
		return registered(forestMossCarpet);
	}

	/** The podzol under feather moss, under the trunks and root flares of the pine forests (round 1 of the V12 review). */
	public static Block mossyPodzol() {
		return registered(mossyPodzol);
	}

	/** Block and item path of the mound of the red wood ant (step FA8). */
	public static final String ANTHILL = "anthill";

	/** The mound of the red wood ant (step FA8, {@link AnthillBlock}). */
	public static Block anthill() {
		return registered(anthill);
	}

	/** Item path of the bilberry fruit (step V12). */
	public static final String BILBERRIES = "bilberries";
	/** The bilberry fruit as food: as vanilla sweet berries. */
	private static final FoodProperties BILBERRY_FOOD = new FoodProperties.Builder().nutrition(2).saturationModifier(0.1F).build();

	/** A block of the herb layer or the litter (step V12). */
	public static Block ground(GroundPlant g) {
		return registered(GROUND.get(g));
	}

	public static Map<GroundPlant, Block> groundPlants() {
		return Collections.unmodifiableMap(GROUND);
	}

	/** The bilberry fruit (step V12). */
	public static Item bilberries() {
		return registered(bilberries);
	}

	/** Block and item path of the underground root (step I1). */
	public static final String TREE_ROOT = "tree_root";

	private static Item.Properties woodFuel() {
		return new Item.Properties().cookingFuel(ContextIntProviders.COOKING_TIME_WOOD_BLOCKS);
	}

	public static TrunkBlock trunk(TreeTrunk trunk) {
		return registered(TRUNKS.get(trunk));
	}

	public static Map<TreeTrunk, TrunkBlock> trunks() {
		return Collections.unmodifiableMap(TRUNKS);
	}

	/** The root flare of a species (step I1). */
	/** Step P1: the stripped trunk of a species. */
	public static TrunkBlock stripped(StrippedTrunk t) {
		return registered(STRIPPED.get(t));
	}

	public static Map<StrippedTrunk, TrunkBlock> strippedTrunks() {
		return Collections.unmodifiableMap(STRIPPED);
	}

	public static RootFlareBlock flare(RootFlare f) {
		return registered(FLARES.get(f));
	}

	public static Map<RootFlare, RootFlareBlock> flares() {
		return Collections.unmodifiableMap(FLARES);
	}

	/** The underground root (step I1): a thin trunk block with the root bark, not a log. */
	public static TrunkBlock treeRoot() {
		return registered(treeRoot);
	}

	/** Whether the block is the underground root (step H1 of 1.1: no lookup of the registered block, so safe before it is). */
	static boolean isTreeRoot(Block block) {
		return block != null && block == treeRoot;
	}

	public static SpeciesLeavesBlock leaves(TreeFoliage f) {
		return registered(LEAVES.get(f));
	}

	public static SpeciesSaplingBlock sapling(TreeFoliage f) {
		return registered(SAPLINGS.get(f));
	}

	public static FlowerPotBlock potted(TreeFoliage f) {
		return registered(POTTED.get(f));
	}

	public static Block pineLog() {
		return registered(pineLog);
	}

	public static Block pineWood() {
		return registered(pineWood);
	}

	public static Block strippedPineLog() {
		return registered(strippedPineLog);
	}

	public static Block strippedPineWood() {
		return registered(strippedPineWood);
	}

	public static Block pinePlanks() {
		return registered(pinePlanks);
	}

	/** Every block of the mod, in registration order. */
	public static List<Block> all() {
		return Collections.unmodifiableList(ALL);
	}

	private static <B> B registered(B b) {
		if (b == null) {
			throw new IllegalStateException("The blocks of " + PolishForests.MOD_ID + " are not registered yet");
		}
		return b;
	}

	/** Properties of a trunk: as a vanilla log (hardness, sound, note block bass, burns in lava), without its full shape. */
	private static BlockBehaviour.Properties trunkProperties(TreeTrunk t) {
		return BlockBehaviour.Properties.of().mapColor(t.mapColor()).instrument(NoteBlockInstrument.BASS).strength(STRENGTH)
				.sound(SoundType.WOOD).ignitedByLava();
	}

	private static Block block(String path, java.util.function.Function<BlockBehaviour.Properties, Block> factory,
			BlockBehaviour.Properties properties) {
		ResourceKey<Block> key = ResourceKey.create(Registries.BLOCK, PolishForests.id(path));
		Block b = Registry.register(BuiltInRegistries.BLOCK, key, factory.apply(properties.setId(key)));
		ALL.add(b);
		return b;
	}

	private static Item item(String path, Block block, Item.Properties properties) {
		return item(path, block, q -> new BlockItem(block, q), properties);
	}

	/** A block item made by {@code factory} (step FA7: the double high door, the sign items that also place the wall form). */
	private static Item item(String path, Block block, java.util.function.Function<Item.Properties, BlockItem> factory,
			Item.Properties properties) {
		ResourceKey<Item> key = ResourceKey.create(Registries.ITEM, PolishForests.id(path));
		BlockItem item = factory.apply(properties.setId(key).useBlockDescriptionPrefix());
		item.registerBlocks(Item.BY_BLOCK, item);
		return Registry.register(BuiltInRegistries.ITEM, key, item);
	}
}
