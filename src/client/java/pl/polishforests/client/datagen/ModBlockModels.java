package pl.polishforests.client.datagen;

import java.util.ArrayList;
import java.util.List;
import java.util.Optional;
import net.fabricmc.fabric.api.client.datagen.v1.provider.FabricModelProvider;
import net.fabricmc.fabric.api.datagen.v1.FabricPackOutput;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.client.data.models.BlockModelGenerators;
import net.minecraft.client.data.models.ItemModelGenerators;
import net.minecraft.client.data.models.MultiVariant;
import net.minecraft.client.data.models.blockstates.ConditionBuilder;
import net.minecraft.client.data.models.blockstates.MultiPartGenerator;
import net.minecraft.client.data.models.blockstates.MultiVariantGenerator;
import net.minecraft.client.data.models.blockstates.PropertyDispatch;
import net.minecraft.client.data.models.model.ItemModelUtils;
import net.minecraft.client.data.models.model.ModelLocationUtils;
import net.minecraft.client.data.models.model.ModelTemplate;
import net.minecraft.client.data.models.model.ModelTemplates;
import net.minecraft.client.data.models.model.TextureMapping;
import net.minecraft.client.data.models.model.TextureSlot;
import net.minecraft.client.renderer.block.dispatch.Variant;
import net.minecraft.client.renderer.block.dispatch.VariantMutator;
import net.minecraft.client.resources.model.sprite.Material;
import net.minecraft.core.Direction;
import net.minecraft.resources.Identifier;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.state.properties.BlockStateProperties;
import net.minecraft.world.level.block.state.properties.IntegerProperty;
import net.minecraft.world.level.block.state.properties.SideChainPart;
import pl.polishforests.block.BerryShrubBlock;
import pl.polishforests.block.GroundPlant;
import net.minecraft.world.item.Item;
import pl.polishforests.PolishForests;
import pl.polishforests.block.ModBlocks;
import pl.polishforests.block.TreeFoliage;
import pl.polishforests.block.TreeTrunk;
import pl.polishforests.block.TrunkBlock;
import pl.polishforests.block.WoodBlocks;
import pl.polishforests.block.WoodParts;
import pl.polishforests.block.WoodSet;
import pl.polishforests.season.FoliageCurve;
import pl.polishforests.entity.ModEntities;

/**
 * Blockstates, block models and item models of the blocks of the mod (step V2: the thin trunks; step V7: the LITE Scots
 * pine set, the leaves, saplings and potted saplings of the species). A trunk has one model
 * per radius and bark texture ({@code <trunk>_r<radius>}, a second bark variant {@code _r<radius>_2}) made from the
 * templates of {@link TrunkTemplates}; the blockstate picks the model by {@code radius} (random among the bark variants,
 * like vanilla's weighted variants) and rotates it to the {@code parent} ({@code PropertyDispatch.modify(PARENT)}).
 * {@code waterlogged} does not change the model.
 */
final class ModBlockModels extends FabricModelProvider {
	static final TextureSlot BARK = TextureSlot.create("bark");

	ModBlockModels(FabricPackOutput output) {
		super(output);
	}

	/**
	 * The template is the arm pointing down; rotations to the parent (vanilla's {@code ROTATIONS_COLUMN_WITH_FACING}
	 * turned upside down: x 270 brings the down arm to the north).
	 */
	static final PropertyDispatch<VariantMutator> PARENT_ROTATIONS = PropertyDispatch.modify(TrunkBlock.PARENT)
			.select(Direction.DOWN, BlockModelGenerators.NOP)
			.select(Direction.UP, BlockModelGenerators.X_ROT_180)
			.select(Direction.NORTH, BlockModelGenerators.X_ROT_270)
			.select(Direction.SOUTH, BlockModelGenerators.X_ROT_270.then(BlockModelGenerators.Y_ROT_180))
			.select(Direction.WEST, BlockModelGenerators.X_ROT_270.then(BlockModelGenerators.Y_ROT_270))
			.select(Direction.EAST, BlockModelGenerators.X_ROT_270.then(BlockModelGenerators.Y_ROT_90));

	/** Bark textures of a trunk (one to three variants with the same top and bottom rows). */
	static List<Identifier> barks(TreeTrunk t) {
		return switch (t) {
			case SCOTS_PINE -> List.of(own("scots_pine_bark"), own("scots_pine_bark_2"));
			case SCOTS_PINE_UPPER -> List.of(own("scots_pine_upper_bark"), own("scots_pine_upper_bark_2"));
			case SCOTS_PINE_TRANSITION -> List.of(own("scots_pine_transition_bark"), own("scots_pine_transition_bark_2"));
			case SCOTS_PINE_TRANSITION_UPPER ->
					List.of(own("scots_pine_transition_upper_bark"), own("scots_pine_transition_upper_bark_2"));
			// D2: birch and spruce take the vanilla bark by id (no copy of the file).
			case SPRUCE -> List.of(vanilla("spruce_log"));
			case BIRCH -> List.of(vanilla("birch_log"));
			case OAK -> List.of(own("oak_bark"), own("oak_bark_2"));
			case HORNBEAM -> List.of(own("hornbeam_bark"), own("hornbeam_bark_2"));
			case LINDEN -> List.of(own("linden_bark"), own("linden_bark_2"), own("linden_bark_3"));
			case BEECH -> List.of(own("beech_bark"), own("beech_bark_2"), own("beech_bark_3"));
			// The shared substitute bark of the broad-crowned archetype (§1.1).
			case ASH, NORWAY_MAPLE -> List.of(own("broadleaf_bark"));
			// Step F2: the own barks of the black alder (fissured into plates in old age) and the elm (furrowed).
			case BLACK_ALDER -> List.of(own("black_alder_bark"), own("black_alder_bark_2"), own("black_alder_bark_3"));
			case ELM -> List.of(own("elm_bark"), own("elm_bark_2"));
			// Step F3: the smooth gray fir bark with resin blisters (cracked into flat plates in old age) and the sycamore's
			// flaking plates.
			case FIR -> List.of(own("fir_bark"), own("fir_bark_2"));
			case SYCAMORE_MAPLE -> List.of(own("sycamore_maple_bark"), own("sycamore_maple_bark_2"));
			// Step F5: the own white willow bark (deep crossing furrows), the poplar's vanilla bark by id (D2, the vanilla
			// poplar wood; decision F5-a).
			case WHITE_WILLOW -> List.of(own("white_willow_bark"), own("white_willow_bark_2"));
			case POPLAR -> List.of(vanilla("poplar_log"));
			// Step F6: the smooth light gray bark of the gray alder and the shining gray bark of the rowan.
			case GRAY_ALDER -> List.of(own("gray_alder_bark"), own("gray_alder_bark_2"));
			case ROWAN -> List.of(own("rowan_bark"), own("rowan_bark_2"));
			// Step TT4: the stone pine's gray bark with resin blisters, scaly in old age, and the larch's deeply fissured
			// plates, red-brown in the furrows.
			case STONE_PINE -> List.of(own("stone_pine_bark"), own("stone_pine_bark_2"));
			case LARCH -> List.of(own("larch_bark"), own("larch_bark_2"));
			// Step DR2: the aspen's smooth greenish gray bark with dark diamond lenticels (the thick radii: thickBarks).
			case ASPEN -> List.of(own("aspen_bark"), own("aspen_bark_2"));
			// Step DR2: the sessile oak's fine, regular gray-brown ridges.
			case SESSILE_OAK -> List.of(own("sessile_oak_bark"), own("sessile_oak_bark_2"));
		};
	}

	/**
	 * Step DR2: the bark of the thick radii of a trunk, when it differs from {@link #barks} (from {@link #thickFrom}): the
	 * dark, furrowed base of an old aspen (the smooth greenish bark cracks into dark gray ridges at the bottom of the stem
	 * and on the root flares); null for every other trunk (their models stay as they were).
	 */
	static @org.jspecify.annotations.Nullable List<Identifier> thickBarks(TreeTrunk t) {
		return t == TreeTrunk.ASPEN ? List.of(own("aspen_base_bark"), own("aspen_base_bark_2")) : null;
	}

	/** The least radius (px) that takes {@link #thickBarks}: a trunk of about 50 cm and more, the base of an old aspen. */
	static final int THICK_FROM = 4;

	/** The barks of a trunk at a radius ({@link #barks}, or {@link #thickBarks} from {@link #THICK_FROM}). */
	static List<Identifier> barks(TreeTrunk t, int radius) {
		List<Identifier> thick = thickBarks(t);
		return thick != null && radius >= THICK_FROM ? thick : barks(t);
	}

	/**
	 * The end (rings) of a branch tip or a cut trunk: the top of the log the trunk drops ({@link TreeTrunk#log()}): the
	 * own Scots pine log top (step V7) and, since step P2, the own log tops of the wood sets; spruce, birch and oak by id;
	 * own ends for every diameter are M3 (docs/04 §1.2).
	 */
	static Identifier end(TreeTrunk t) {
		return switch (t) {
			case SCOTS_PINE, SCOTS_PINE_UPPER, SCOTS_PINE_TRANSITION, SCOTS_PINE_TRANSITION_UPPER -> own("scots_pine_log_top");
			case SPRUCE -> vanilla("spruce_log_top");
			case BIRCH -> vanilla("birch_log_top");
			case OAK, SESSILE_OAK -> vanilla("oak_log_top");
			// Step DR2: the aspen drops the vanilla poplar log, so its ends are the poplar log's top.
			case POPLAR, ASPEN -> vanilla("poplar_log_top");
			case HORNBEAM, LINDEN, BEECH, ASH, NORWAY_MAPLE, BLACK_ALDER, ELM, FIR, SYCAMORE_MAPLE, WHITE_WILLOW, GRAY_ALDER, ROWAN,
					STONE_PINE, LARCH ->
					own(woodOf(t).prefix() + "_log_top");
		};
	}

	/** The wood set of a broadleaf trunk with its own wood (step P2). */
	private static WoodSet woodOf(TreeTrunk t) {
		for (WoodSet w : WoodSet.values()) {
			if (w.species() == t.species()) {
				return w;
			}
		}
		throw new IllegalArgumentException("no wood set for " + t);
	}

	/**
	 * The side of a stripped trunk (step P1): the own stripped wood of {@code tools/art} (the Scots pine shares the side of its
	 * stripped log), the vanilla stripped logs of spruce and birch by id (D2, as their barks; default choice P1-e).
	 */
	static Identifier strippedSide(pl.polishforests.block.StrippedTrunk t) {
		return switch (t) {
			case SCOTS_PINE -> own("stripped_scots_pine_log");
			case SPRUCE -> vanilla("stripped_spruce_log");
			case BIRCH -> vanilla("stripped_birch_log");
			case POPLAR -> vanilla("stripped_poplar_log");
			// Step DR2: the sessile oak's wood is the oak's (the oak's own stripped trunk).
			case SESSILE_OAK -> own(pl.polishforests.block.StrippedTrunk.OAK.id());
			default -> own(t.id());
		};
	}

	/** The end of a stripped trunk: the top of the stripped log it drops ({@link pl.polishforests.block.StrippedTrunk#log()}). */
	static Identifier strippedEnd(pl.polishforests.block.StrippedTrunk t) {
		return switch (t) {
			case SCOTS_PINE -> own("stripped_scots_pine_log_top");
			case SPRUCE -> vanilla("stripped_spruce_log_top");
			case BIRCH -> vanilla("stripped_birch_log_top");
			case OAK, SESSILE_OAK -> vanilla("stripped_oak_log_top");
			case POPLAR, ASPEN -> vanilla("stripped_poplar_log_top");
			case HORNBEAM, LINDEN, BEECH, ASH, NORWAY_MAPLE, BLACK_ALDER, ELM, FIR, SYCAMORE_MAPLE, WHITE_WILLOW, GRAY_ALDER, ROWAN,
					STONE_PINE, LARCH ->
					own("stripped_" + woodOf(t.trunk()).prefix() + "_log_top");
		};
	}

	@Override
	public void generateBlockStateModels(BlockModelGenerators gen) {
		for (TreeTrunk t : TreeTrunk.values()) {
			trunk(gen, t);
		}
		// Step V8: the spawn egg of the roe deer, a flat item with the egg texture of tools/fauna. Written here, where the
		// item model output is reachable (the flat item helpers of ItemModelGenerators are private in 26.3).
		// Step FA3: the same for the wild boar.
		for (Item egg : List.of(ModEntities.roeDeerSpawnEgg(), ModEntities.wildBoarSpawnEgg(), ModEntities.redSquirrelSpawnEgg(),
				ModEntities.eurasianJaySpawnEgg())) {
			Identifier eggModel = ModelTemplates.FLAT_ITEM.create(ModelLocationUtils.getModelLocation(egg),
					TextureMapping.layer0(egg), gen.modelOutput);
			gen.itemModelOutput.accept(egg, ItemModelUtils.plainModel(eggModel));
		}
		// Step FA-M of 1.1 (track HG): the meat, flat items with the textures of tools/art (textures/item/<id>.png).
		for (Item food : pl.polishforests.item.ModFoods.all()) {
			Identifier foodModel = ModelTemplates.FLAT_ITEM.create(ModelLocationUtils.getModelLocation(food),
					TextureMapping.layer0(food), gen.modelOutput);
			gen.itemModelOutput.accept(food, ItemModelUtils.plainModel(foodModel));
		}
		// Step I1: the root flares (the bark of the species' lower trunk) and the underground root (own root bark, the oak
		// log top as its rings, by id).
		for (pl.polishforests.block.RootFlare f : pl.polishforests.block.RootFlare.values()) {
			flare(gen, f);
		}
		trunk(gen, ModBlocks.treeRoot(), List.of(own("tree_root_bark")), vanilla("oak_log_top"));
		// Step P1: the stripped trunks (the trunk templates with the stripped wood and the top of the stripped log they drop).
		for (pl.polishforests.block.StrippedTrunk t : pl.polishforests.block.StrippedTrunk.values()) {
			trunk(gen, ModBlocks.stripped(t), List.of(strippedSide(t)), strippedEnd(t));
		}
		// Step V7: the LITE Scots pine set; step P2: the wood sets of the other species. The log side is the first bark of
		// the species' thin trunk, the stripped side the side of its stripped trunk, the tops the own log tops; the planks
		// texture (polishforests:block/<wood>_planks) is derived in the client from the vanilla planks (DerivedPlanksSource),
		// the products of the planks are vanilla's family models.
		for (WoodSet set : WoodSet.values()) {
			WoodBlocks w = ModBlocks.wood(set);
			Material bark = new Material(barks(set.trunk()).getFirst());
			gen.new WoodProvider(TextureMapping.column(bark, new Material(end(set.trunk())))).logWithHorizontal(w.log()).wood(w.wood());
			gen.new WoodProvider(TextureMapping.column(new Material(strippedSide(set.stripped())),
					new Material(strippedEnd(set.stripped())))).logWithHorizontal(w.strippedLog()).wood(w.strippedWood());
			gen.family(w.planks()).generateFor(ModWoodFamilies.family(set));
			parts(gen, set);
			// Step FA8: the boat and chest boat items, flat items of the sprites polishforests:item/<wood>_boat and
			// _chest_boat, which the client derives from vanilla's boat items of the base wood (DerivedWoodSource).
			pl.polishforests.entity.WoodBoats.Set boats = pl.polishforests.entity.WoodBoats.of(set);
			gen.registerSimpleFlatItemModel(boats.boatItem());
			gen.registerSimpleFlatItemModel(boats.chestBoatItem());
		}
		anthill(gen);

		for (TreeFoliage f : TreeFoliage.values()) {
			leaves(gen, f);
			sapling(gen, f);
		}
		// Step V12: the herb layer and litter.
		MultiVariant moss = mossLayer(gen);
		for (GroundPlant g : GroundPlant.values()) {
			ground(gen, g, moss);
		}
		// Review round 1 of V13: the leaves of the vanilla lily of the valley without flowers (a seasonal alternative of the
		// client in the Polska world), the vanilla tinted cross with the own texture.
		ModelTemplates.TINTED_CROSS.create(pl.polishforests.client.ClientSeasonModels.lilyLeaves(),
				TextureMapping.cross(new Material(own("lily_of_the_valley_leaves"))), gen.modelOutput);
		gen.registerSimpleItemModel(ModBlocks.bilberries(), gen.createFlatItemModel(ModBlocks.bilberries(),
				new Material(own(ModBlocks.BILBERRIES))));
		// Round 1 of the V12 review: the own moss carpet (the moss layer model, four turns) and the mossy podzol (the own
		// feather moss on top, the vanilla podzol side and dirt bottom by id, four turns of the top).
		gen.blockStateOutput.accept(MultiVariantGenerator.dispatch(ModBlocks.forestMossCarpet(), moss));
		gen.registerSimpleItemModel(ModBlocks.forestMossCarpet(), PolishForests.id("block/forest_moss_layer"));
		Identifier podzol = ModelTemplates.CUBE_BOTTOM_TOP.create(ModBlocks.mossyPodzol(), new TextureMapping()
				.put(TextureSlot.TOP, new Material(own("forest_moss"))).put(TextureSlot.SIDE, new Material(vanilla("podzol_side")))
				.put(TextureSlot.BOTTOM, new Material(vanilla("dirt"))), gen.modelOutput);
		gen.blockStateOutput.accept(MultiVariantGenerator.dispatch(ModBlocks.mossyPodzol(), BlockModelGenerators.variants(
				BlockModelGenerators.plainModel(podzol), BlockModelGenerators.plainModel(podzol).with(BlockModelGenerators.Y_ROT_90),
				BlockModelGenerators.plainModel(podzol).with(BlockModelGenerators.Y_ROT_180),
				BlockModelGenerators.plainModel(podzol).with(BlockModelGenerators.Y_ROT_270))));
		gen.registerSimpleItemModel(ModBlocks.mossyPodzol(), podzol);
		// Step F4: the sphagnum carpet (the carpet model with the own sphagnum texture, four turns) and the sphagnum block (a
		// cube of the same texture, four turns of the top).
		Identifier sphagnumLayer = new ModelTemplate(Optional.of(Identifier.withDefaultNamespace("block/carpet")), Optional.empty(),
				TextureSlot.WOOL).create(PolishForests.id("block/sphagnum_layer"), new TextureMapping().put(TextureSlot.WOOL,
						new Material(own("sphagnum"))), gen.modelOutput);
		gen.blockStateOutput.accept(MultiVariantGenerator.dispatch(ModBlocks.sphagnumCarpet(), turns(sphagnumLayer)));
		gen.registerSimpleItemModel(ModBlocks.sphagnumCarpet(), sphagnumLayer);
		Identifier sphagnumCube = ModelTemplates.CUBE_ALL.create(ModBlocks.sphagnumBlock(), TextureMapping.cube(new Material(own("sphagnum"))),
				gen.modelOutput);
		gen.blockStateOutput.accept(MultiVariantGenerator.dispatch(ModBlocks.sphagnumBlock(), turns(sphagnumCube)));
		gen.registerSimpleItemModel(ModBlocks.sphagnumBlock(), sphagnumCube);
		// Step TT1: the Tatra rocks, a cube of the own texture in four turns of the top (as vanilla stone).
		for (Block b : java.util.stream.Stream.concat(ModBlocks.tatraRocks().stream(), ModBlocks.tatraSurface().stream()).toList()) {
			String path = BuiltInRegistries.BLOCK.getKey(b).getPath();
			Identifier cube = ModelTemplates.CUBE_ALL.create(b, TextureMapping.cube(new Material(own(path))), gen.modelOutput);
			gen.blockStateOutput.accept(MultiVariantGenerator.dispatch(b, turns(cube)));
			gen.registerSimpleItemModel(b, cube);
		}
	}

	/** A model in four turns about the vertical, drawn at random per position. */
	private static MultiVariant turns(Identifier m) {
		return BlockModelGenerators.variants(BlockModelGenerators.plainModel(m), BlockModelGenerators.plainModel(m).with(BlockModelGenerators.Y_ROT_90),
				BlockModelGenerators.plainModel(m).with(BlockModelGenerators.Y_ROT_180),
				BlockModelGenerators.plainModel(m).with(BlockModelGenerators.Y_ROT_270));
	}

	/**
	 * The moss layer of a mossy block (PW-7): the vanilla carpet model by id with the own feather moss texture
	 * {@code forest_moss} (duller and greener than the vanilla moss carpet, V0 review), in four random rotations.
	 */
	private static MultiVariant mossLayer(BlockModelGenerators gen) {
		Identifier m = new ModelTemplate(Optional.of(Identifier.withDefaultNamespace("block/carpet")), Optional.empty(), TextureSlot.WOOL)
				.create(PolishForests.id("block/forest_moss_layer"), new TextureMapping().put(TextureSlot.WOOL, new Material(own("forest_moss"))),
						gen.modelOutput);
		return BlockModelGenerators.variants(BlockModelGenerators.plainModel(m), BlockModelGenerators.plainModel(m).with(BlockModelGenerators.Y_ROT_90),
				BlockModelGenerators.plainModel(m).with(BlockModelGenerators.Y_ROT_180),
				BlockModelGenerators.plainModel(m).with(BlockModelGenerators.Y_ROT_270));
	}
	/** The texture slot of the berries template. */
	static final TextureSlot BERRIES = TextureSlot.create("berries");

	/**
	 * A block of the herb layer (step V12). The dwarf shrub: the vanilla tinted cross with its texture, the berries as
	 * the untinted cross {@link GroundTemplates#BERRIES} when {@code berries} is on, the moss layer under it when
	 * {@code mossy} is on; the item flat and tinted with the grass color. A spring geophyte: the vanilla flowerbed models
	 * with its texture and the shared stem {@code forest_flower_stem}, segments as vanilla's flower beds. A litter: the
	 * vanilla leaf litter templates with its texture, or with {@code mossy} the templates one pixel higher
	 * ({@link GroundTemplates#mossyLitter}) over the moss layer; segments as vanilla's leaf litter. The tall fern: the
	 * vanilla tinted double plant with the textures {@code <id>_bottom} and {@code <id>_top}. Step C3: the tall herbs as
	 * untinted double plants with leaves-only alternatives of both halves.
	 */
	private static void ground(BlockModelGenerators gen, GroundPlant g, MultiVariant moss) {
		Block block = ModBlocks.ground(g);
		switch (g.kind()) {
			case BERRY_SHRUB -> {
				Identifier shrub = ModelTemplates.TINTED_CROSS.create(block, TextureMapping.cross(new Material(own(g.id()))), gen.modelOutput);
				// Round 1 of the V12 review: the vanilla cross and the own turned and shifted crosses, each in four turns of
				// the block, drawn at random per position (a carpet of bilberry read as rows of a planted crop).
				List<Variant> shrubs = new ArrayList<>();
				for (int k = 0; k <= GroundTemplates.SHRUB_VARIANTS; k++) {
					Identifier m = k == 0 ? shrub : new ModelTemplate(Optional.of(PolishForests.id(GroundTemplates.shrubCross(k))),
							Optional.of("_" + k), TextureSlot.CROSS).create(block, TextureMapping.cross(new Material(own(g.id()))),
							gen.modelOutput);
					for (VariantMutator y : List.of(BlockModelGenerators.NOP, BlockModelGenerators.Y_ROT_90, BlockModelGenerators.Y_ROT_180,
							BlockModelGenerators.Y_ROT_270)) {
						shrubs.add(BlockModelGenerators.plainModel(m).with(y));
					}
				}
				ModelTemplate berriesTemplate = new ModelTemplate(Optional.of(PolishForests.id(GroundTemplates.BERRIES)), Optional.of("_berries"),
						BERRIES);
				Identifier berries = berriesTemplate.create(block, new TextureMapping().put(BERRIES, new Material(own(g.id() + "_berries"))),
						gen.modelOutput);
				// Step V13: the flowers over the shrub in May (a seasonal alternative of the client, not in the block state).
				berriesTemplate.create(pl.polishforests.client.ClientSeasonModels.flowers(g), new TextureMapping().put(BERRIES,
						new Material(own(g.id() + "_flowers"))), gen.modelOutput);
				gen.blockStateOutput.accept(MultiPartGenerator.multiPart(block)
						.with(BlockModelGenerators.variants(shrubs.toArray(Variant[]::new)))
						.with(BlockModelGenerators.condition().term(BerryShrubBlock.BERRIES, true), BlockModelGenerators.plainVariant(berries))
						.with(BlockModelGenerators.condition().term(BerryShrubBlock.MOSSY, true), moss));
				gen.createItemWithGrassTint(block);
			}
			case SEASONAL -> {
				IntegerProperty amount = BlockStateProperties.FLOWER_AMOUNT;
				TextureMapping textures = new TextureMapping().put(TextureSlot.FLOWERBED, new Material(own(g.id())))
						.put(TextureSlot.STEM, new Material(own("forest_flower_stem")));
				MultiVariant[] m = {
						BlockModelGenerators.plainVariant(ModelTemplates.FLOWERBED_1.create(block, textures, gen.modelOutput)),
						BlockModelGenerators.plainVariant(ModelTemplates.FLOWERBED_2.create(block, textures, gen.modelOutput)),
						BlockModelGenerators.plainVariant(ModelTemplates.FLOWERBED_3.create(block, textures, gen.modelOutput)),
						BlockModelGenerators.plainVariant(ModelTemplates.FLOWERBED_4.create(block, textures, gen.modelOutput))};
				// Step V13: the leaves without flowers (block/<id>_leaves_1 … 4), a seasonal alternative of the client.
				TextureMapping leaves = new TextureMapping().put(TextureSlot.FLOWERBED, new Material(own(g.id() + "_leaves")))
						.put(TextureSlot.STEM, new Material(own("forest_flower_stem")));
				for (ModelTemplate t : List.of(ModelTemplates.FLOWERBED_1, ModelTemplates.FLOWERBED_2, ModelTemplates.FLOWERBED_3,
						ModelTemplates.FLOWERBED_4)) {
					t.createWithSuffix(block, "_leaves", leaves, gen.modelOutput);
				}
				// As vanilla's flower beds: model k with k or more flowers. Model 1 has no amount term (step HG1, S-7: the term
				// 1|2|3|4 is always true, and the game logged a warning for each facing of each block on every resource load).
				gen.createSegmentedBlock(block, m[0], c -> c, m[1], c -> c.term(amount, 2, 3, 4),
						m[2], c -> c.term(amount, 3, 4), m[3], c -> c.term(amount, 4));
				gen.registerSimpleFlatItemModel(block);
			}
			case COVER -> {
				IntegerProperty amount = BlockStateProperties.SEGMENT_AMOUNT;
				TextureMapping textures = new TextureMapping().put(TextureSlot.TEXTURE, new Material(own(g.id())));
				ModelTemplate[] plain = {ModelTemplates.LEAF_LITTER_1, ModelTemplates.LEAF_LITTER_2, ModelTemplates.LEAF_LITTER_3,
						ModelTemplates.LEAF_LITTER_4};
				MultiPartGenerator parts = MultiPartGenerator.multiPart(block);
				// As vanilla's leaf litter: model 1 with one segment, 2 with two or three, 3 with three, 4 with four.
				int[][] amounts = {{1}, {2, 3}, {3}, {4}};
				for (int k = 1; k <= 4; k++) {
					Identifier low = plain[k - 1].create(block, textures, gen.modelOutput);
					Identifier high = new ModelTemplate(Optional.of(PolishForests.id(GroundTemplates.mossyLitter(k))), Optional.of("_mossy_" + k),
							TextureSlot.TEXTURE).create(block, textures, gen.modelOutput);
					for (boolean mossy : new boolean[] {false, true}) {
						MultiVariant model = BlockModelGenerators.plainVariant(mossy ? high : low);
						for (Direction d : Direction.Plane.HORIZONTAL) {
							ConditionBuilder c = BlockModelGenerators.condition().term(BlockStateProperties.HORIZONTAL_FACING, d)
									.term(BerryShrubBlock.MOSSY, mossy);
							c = amounts[k - 1].length == 1 ? c.term(amount, amounts[k - 1][0])
									: c.term(amount, amounts[k - 1][0], amounts[k - 1][1]);
							parts.with(c, model.with(facing(d)));
						}
					}
				}
				parts.with(BlockModelGenerators.condition().term(BerryShrubBlock.MOSSY, true), moss);
				gen.blockStateOutput.accept(parts);
				gen.registerSimpleFlatItemModel(block);
			}
			case TALL -> gen.createTintedDoublePlant(block);
			// Step F2: an untinted cross as vanilla's flowers with the texture <id> (in flower), and the cross
			// block/<id>_leaves with <id>_leaves (leaves only), a seasonal alternative of the client.
			case HERB -> {
				gen.createCrossBlock(block, BlockModelGenerators.PlantType.NOT_TINTED, TextureMapping.cross(new Material(own(g.id()))));
				ModelTemplates.CROSS.create(pl.polishforests.client.ClientSeasonModels.herbLeaves(g),
						TextureMapping.cross(new Material(own(g.id() + "_leaves"))), gen.modelOutput);
				gen.registerSimpleFlatItemModel(block);
			}
			// Step F5: the climber as vanilla's vine (the vanilla plane model by id, on the north face, turned to the
			// support) with the texture <id> (with cones), and block/<id>_leaves with <id>_leaves (leaves only), a seasonal
			// alternative of the client.
			case CLIMBER -> {
				ModelTemplate plane = new ModelTemplate(Optional.of(Identifier.withDefaultNamespace("block/vine")), Optional.empty(), VINE);
				Identifier cones = plane.create(block, new TextureMapping().put(VINE, new Material(own(g.id()))), gen.modelOutput);
				plane.create(pl.polishforests.client.ClientSeasonModels.herbLeaves(g), new TextureMapping().put(VINE,
						new Material(own(g.id() + "_leaves"))), gen.modelOutput);
				gen.blockStateOutput.accept(MultiVariantGenerator.dispatch(block, BlockModelGenerators.plainVariant(cones))
						.with(PropertyDispatch.modify(pl.polishforests.block.ClimberBlock.FACING).generate(ModBlockModels::facing)));
				gen.registerSimpleFlatItemModel(block);
			}
			// Step C3: a tall herb as vanilla's untinted double plants (the sunflower's lower half, the vanilla cross by id)
			// with the textures <id>_bottom and <id>_top (in flower), the item flat from <id>_top; the leaves-only crosses
			// block/<id>_bottom_leaves (the lower half has no flowers: its own texture) and block/<id>_top_leaves with
			// <id>_top_leaves, the seasonal alternatives of the client.
			case TALL_HERB -> {
				gen.createDoublePlantWithDefaultItem(block, BlockModelGenerators.PlantType.NOT_TINTED);
				ModelTemplates.CROSS.create(pl.polishforests.client.ClientSeasonModels.tallHerbLeaves(g, false),
						TextureMapping.cross(new Material(own(g.id() + "_bottom"))), gen.modelOutput);
				ModelTemplates.CROSS.create(pl.polishforests.client.ClientSeasonModels.tallHerbLeaves(g, true),
						TextureMapping.cross(new Material(own(g.id() + "_top_leaves"))), gen.modelOutput);
			}
		}
	}

	/** The texture slot of vanilla's vine model. */
	static final TextureSlot VINE = TextureSlot.create("vine");

	/** Rotation of a segment model drawn facing north, as vanilla's segmented blocks. */
	private static VariantMutator facing(Direction d) {
		return switch (d) {
			case EAST -> BlockModelGenerators.Y_ROT_90;
			case SOUTH -> BlockModelGenerators.Y_ROT_180;
			case WEST -> BlockModelGenerators.Y_ROT_270;
			default -> BlockModelGenerators.NOP;
		};
	}

	/** The leaves texture of a species (D2, V7): own needles and broadleaf leaves, birch and spruce from vanilla by id. */
	static Identifier leavesTexture(TreeFoliage f) {
		return switch (f) {
			case SCOTS_PINE -> own("scots_pine_leaves");
			case SPRUCE -> vanilla("spruce_leaves");
			case BIRCH -> vanilla("birch_leaves");
			// Step F3: the fir's own needles (dark green flat needles in two rows, the pale bands of the underside).
			case FIR -> own("fir_leaves");
			// Step F5: the narrow lanceolate leaves of the white willow and the osier (silvery undersides).
			case WHITE_WILLOW, OSIER -> own("willow_leaves");
			// Step F6: the rowan's pinnate leaves and the dwarf mountain pine's dense needles.
			case ROWAN -> own("rowan_leaves");
			case DWARF_MOUNTAIN_PINE -> own("dwarf_mountain_pine_leaves");
			// Step TT4: the stone pine's dense tufts of long blue-green needles and the larch's soft needle clusters.
			case STONE_PINE -> own("stone_pine_leaves");
			case LARCH -> own("larch_leaves");
			// Step DR2: the aspen's round leaves on long stalks.
			case ASPEN -> own("aspen_leaves");
			default -> own("broadleaf_leaves");
		};
	}

	/** The bare twigs of a deciduous species: its own, the sessile oak the pedunculate oak's (step DR2). */
	static Identifier twigsTexture(TreeFoliage f) {
		return own((f == TreeFoliage.SESSILE_OAK ? TreeFoliage.OAK : f).species().id() + "_twigs");
	}

	/** The sapling texture of a species: own, except oak, birch and spruce from vanilla by id (D2). */
	static Identifier saplingTexture(TreeFoliage f) {
		return switch (f) {
			case OAK -> vanilla("oak_sapling");
			case BIRCH -> vanilla("birch_sapling");
			case SPRUCE -> vanilla("spruce_sapling");
			default -> own(f.saplingId());
		};
	}

	/**
	 * Leaves: vanilla's leaves template (cutout, {@code tintindex} 0) for every state (phase, distance, persistence and
	 * water do not change the model); the item is tinted with the species' summer color over vanilla's default foliage
	 * color ({@link FoliageCurve#summer}).
	 */
	private static void leaves(BlockModelGenerators gen, TreeFoliage f) {
		Block block = ModBlocks.leaves(f);
		Identifier model = ModelTemplates.LEAVES.create(block, TextureMapping.cube(new Material(leavesTexture(f))), gen.modelOutput);
		gen.blockStateOutput.accept(BlockModelGenerators.createSimpleBlock(block, BlockModelGenerators.plainVariant(model)));
		gen.registerSimpleTintedItemModel(block, model,
				ItemModelUtils.constantTint(0xFF000000 | FoliageCurve.summer(f.species(), FoliageCurve.DEFAULT_FOLIAGE)));
		if (!f.evergreen()) {
			// Step V13 (T-D5): the bare twigs of the leafless crown, a seasonal alternative of the client (tint index 1);
			// step TT4: also the larch, the only conifer that sheds its needles.
			new ModelTemplate(Optional.of(PolishForests.id(GroundTemplates.TWIGS)), Optional.empty(), TextureSlot.ALL)
					.create(pl.polishforests.client.ClientSeasonModels.twigs(f), TextureMapping.cube(new Material(twigsTexture(f))),
							gen.modelOutput);
		}
		if (f == TreeFoliage.ROWAN) {
			// Step F6: the rowan's fruit clusters over its leaves, unripe and ripe (seasonal alternatives of the client).
			ModelTemplate fruit = new ModelTemplate(Optional.of(PolishForests.id(GroundTemplates.FRUIT)), Optional.empty(), TextureSlot.ALL);
			for (boolean ripe : new boolean[] {false, true}) {
				fruit.create(pl.polishforests.client.ClientSeasonModels.fruit(f, ripe), TextureMapping.cube(new Material(own(f.species().id()
						+ (ripe ? "_fruit" : "_fruit_unripe")))), gen.modelOutput);
			}
		}
	}

	/** A sapling (cross, not tinted), its flat item model and its flower pot, as vanilla's saplings. */
	private static void sapling(BlockModelGenerators gen, TreeFoliage f) {
		Material texture = new Material(saplingTexture(f));
		Block sapling = ModBlocks.sapling(f);
		Block potted = ModBlocks.potted(f);
		gen.createCrossBlock(sapling, BlockModelGenerators.PlantType.NOT_TINTED, TextureMapping.cross(texture));
		gen.registerSimpleItemModel(sapling.asItem(), gen.createFlatItemModel(sapling.asItem(), texture));
		Identifier pot = ModelTemplates.FLOWER_POT_CROSS.create(potted, TextureMapping.plant(texture), gen.modelOutput);
		gen.blockStateOutput.accept(BlockModelGenerators.createSimpleBlock(potted, BlockModelGenerators.plainVariant(pot)));
	}

	@Override
	public void generateItemModels(ItemModelGenerators gen) {
		// The block items get their models with the blocks (registerSimpleItemModel).
	}

	private static void trunk(BlockModelGenerators gen, TreeTrunk t) {
		trunk(gen, ModBlocks.trunk(t), barks(t), end(t), thickBarks(t));
	}

	private static void trunk(BlockModelGenerators gen, TrunkBlock block, List<Identifier> thinBarks, Identifier end) {
		trunk(gen, block, thinBarks, end, null);
	}

	/** A trunk block; {@code thick}, when not null, are the barks of the radii from {@link #THICK_FROM} (step DR2). */
	private static void trunk(BlockModelGenerators gen, TrunkBlock block, List<Identifier> thinBarks, Identifier end,
			@org.jspecify.annotations.Nullable List<Identifier> thick) {
		List<Identifier> barks = thinBarks;
		PropertyDispatch.C1<MultiVariant, Integer> radii = PropertyDispatch.initial(TrunkBlock.RADIUS);
		for (int r = TrunkBlock.MIN_RADIUS; r <= TrunkBlock.MAX_RADIUS; r++) {
			barks = thick != null && r >= THICK_FROM ? thick : thinBarks;
			ModelTemplate template = new ModelTemplate(Optional.of(PolishForests.id(TrunkTemplates.template(r))), Optional.empty(), BARK,
					TextureSlot.END);
			List<Variant> variants = new ArrayList<>();
			for (int k = 0; k < barks.size(); k++) {
				String suffix = "_r" + r + (k == 0 ? "" : "_" + (k + 1));
				Identifier model = template.createWithSuffix(block, suffix, textures(barks.get(k), end), gen.modelOutput);
				variants.add(BlockModelGenerators.plainModel(model));
			}
			radii.select(r, BlockModelGenerators.variants(variants.toArray(Variant[]::new)));
		}
		gen.blockStateOutput.accept(MultiVariantGenerator.dispatch(block).with(radii).with(PARENT_ROTATIONS));
		ModelTemplate item = new ModelTemplate(Optional.of(PolishForests.id(TrunkTemplates.ITEM_TEMPLATE)), Optional.of("_inventory"),
				BARK, TextureSlot.END);
		gen.registerSimpleItemModel(block, item.create(block, textures(thinBarks.get(0), end), gen.modelOutput));
	}

	/** The rotation of a lying flare template (drawn with the parent to the north) to a horizontal parent. */
	private static VariantMutator flareRotation(Direction parent) {
		return switch (parent) {
			case EAST -> BlockModelGenerators.Y_ROT_90;
			case SOUTH -> BlockModelGenerators.Y_ROT_180;
			case WEST -> BlockModelGenerators.Y_ROT_270;
			default -> BlockModelGenerators.NOP;
		};
	}

	/** The rotation of the trunk template (the arm down) to a parent, as {@link #PARENT_ROTATIONS}. */
	private static VariantMutator rotation(Direction parent) {
		return switch (parent) {
			case DOWN -> BlockModelGenerators.NOP;
			case UP -> BlockModelGenerators.X_ROT_180;
			case NORTH -> BlockModelGenerators.X_ROT_270;
			case SOUTH -> BlockModelGenerators.X_ROT_270.then(BlockModelGenerators.Y_ROT_180);
			case WEST -> BlockModelGenerators.X_ROT_270.then(BlockModelGenerators.Y_ROT_270);
			case EAST -> BlockModelGenerators.X_ROT_270.then(BlockModelGenerators.Y_ROT_90);
		};
	}

	/**
	 * A root flare (step I1): the models of the species' trunk (same bark variants and end) for a vertical parent, the
	 * lying templates {@link TrunkTemplates#flareTemplate} for a horizontal one; each state takes its rotation directly (the
	 * model depends on the parent too, so the parent cannot be a second stage of the dispatch).
	 */
	private static void flare(BlockModelGenerators gen, pl.polishforests.block.RootFlare f) {
		Block block = ModBlocks.flare(f);
		List<Identifier> barks = barks(f.trunk());
		Identifier end = end(f.trunk());
		PropertyDispatch.C2<MultiVariant, Integer, Direction> states = PropertyDispatch.initial(TrunkBlock.RADIUS, TrunkBlock.PARENT);
		for (int r = TrunkBlock.MIN_RADIUS; r <= TrunkBlock.MAX_RADIUS; r++) {
			// Step DR2: the thick base bark of the aspen on its flares too (the other species: barks(f.trunk()) at every radius).
			barks = barks(f.trunk(), r);
			List<Variant> standing = new ArrayList<>();
			List<Variant> lying = new ArrayList<>();
			for (int lie = 0; lie <= 1; lie++) {
				ModelTemplate template = new ModelTemplate(Optional.of(PolishForests.id(lie == 1 ? TrunkTemplates.flareTemplate(f.flat(), r)
						: TrunkTemplates.template(r))), Optional.empty(), BARK, TextureSlot.END);
				for (int k = 0; k < barks.size(); k++) {
					String suffix = (lie == 1 ? "_lying" : "") + "_r" + r + (k == 0 ? "" : "_" + (k + 1));
					Identifier model = template.createWithSuffix(block, suffix, textures(barks.get(k), end), gen.modelOutput);
					(lie == 1 ? lying : standing).add(BlockModelGenerators.plainModel(model));
				}
			}
			for (Direction d : Direction.values()) {
				List<Variant> v = d.getAxis() == Direction.Axis.Y ? standing : lying;
				states.select(r, d, BlockModelGenerators.variants(v.toArray(Variant[]::new)).with(d.getAxis() == Direction.Axis.Y
						? rotation(d) : flareRotation(d)));
			}
		}
		gen.blockStateOutput.accept(MultiVariantGenerator.dispatch(block).with(states));
		ModelTemplate item = new ModelTemplate(Optional.of(PolishForests.id(TrunkTemplates.ITEM_TEMPLATE)), Optional.of("_inventory"),
				BARK, TextureSlot.END);
		gen.registerSimpleItemModel(block, item.create(block, textures(barks(f.trunk()).get(0), end), gen.modelOutput));
	}

	private static TextureMapping textures(Identifier bark, Identifier end) {
		return new TextureMapping().put(BARK, new Material(bark)).put(TextureSlot.END, new Material(end));
	}

	/**
	 * Step FA7: the parts of a wood set outside its family of models (the door and the signs are family models): the
	 * trapdoor as vanilla's of the base (oak's does not turn with its facing, spruce's does), the hanging and wall hanging
	 * sign and the shelf as vanilla's with the particle of the side of the stripped log (vanilla's family helper and shelf
	 * helper take a texture named after the stripped log block, which the wood sets do not have). The textures
	 * ({@code polishforests:block/<wood>_trapdoor}, {@code _hanging_sign}, {@code _shelf}, the door and sign ones, the flat
	 * items {@code polishforests:item/<wood>_door}, {@code _sign}, {@code _hanging_sign}) are derived in the client from
	 * vanilla's of the same part ({@code DerivedWoodSource}).
	 */
	private static void parts(BlockModelGenerators gen, WoodSet set) {
		WoodParts parts = ModBlocks.woodParts(set);
		if (set.partsBase().equals("oak")) {
			gen.createTrapdoor(parts.trapdoor());
		} else {
			gen.createOrientableTrapdoor(parts.trapdoor());
		}
		Material particle = new Material(strippedSide(set.stripped()));
		Block hanging = parts.hangingSign();
		TextureMapping signs = new TextureMapping().put(TextureSlot.ALL, TextureMapping.getBlockTexture(hanging))
				.put(TextureSlot.PARTICLE, particle);
		ModelTemplate[] free = {ModelTemplates.HANGING_SIGN_ROT_0, ModelTemplates.HANGING_SIGN_ROT_1, ModelTemplates.HANGING_SIGN_ROT_2,
				ModelTemplates.HANGING_SIGN_ROT_3};
		ModelTemplate[] attached = {ModelTemplates.ATTACHED_HANGING_SIGN_ROT_0, ModelTemplates.ATTACHED_HANGING_SIGN_ROT_1,
				ModelTemplates.ATTACHED_HANGING_SIGN_ROT_2, ModelTemplates.ATTACHED_HANGING_SIGN_ROT_3};
		MultiVariant[] v = new MultiVariant[8];
		for (int r = 0; r < 4; r++) {
			v[r] = BlockModelGenerators.plainVariant(free[r].create(ModelLocationUtils.getModelLocation(hanging, "_rot_" + r), signs,
					gen.modelOutput));
			v[4 + r] = BlockModelGenerators.plainVariant(attached[r].create(ModelLocationUtils.getModelLocation(hanging,
					"_attached_rot_" + r), signs, gen.modelOutput));
		}
		gen.blockStateOutput.accept(BlockModelGenerators.createHangingSign(hanging, v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7]));
		MultiVariant wall = BlockModelGenerators.plainVariant(ModelTemplates.WALL_HANGING_SIGN.create(parts.wallHangingSign(), signs,
				gen.modelOutput));
		gen.blockStateOutput.accept(MultiVariantGenerator.dispatch(parts.wallHangingSign(), wall)
				.with(BlockModelGenerators.ROTATION_HORIZONTAL_FACING_ALT));
		gen.registerSimpleFlatItemModel(hanging.asItem());
		Block shelf = parts.shelf();
		TextureMapping shelfMapping = new TextureMapping().put(TextureSlot.ALL, TextureMapping.getBlockTexture(shelf))
				.put(TextureSlot.PARTICLE, particle);
		MultiPartGenerator shelfParts = MultiPartGenerator.multiPart(shelf);
		gen.addShelfPart(shelf, shelfMapping, shelfParts, ModelTemplates.SHELF_BODY, null, null);
		gen.addShelfPart(shelf, shelfMapping, shelfParts, ModelTemplates.SHELF_UNPOWERED, false, null);
		gen.addShelfPart(shelf, shelfMapping, shelfParts, ModelTemplates.SHELF_UNCONNECTED, true, SideChainPart.UNCONNECTED);
		gen.addShelfPart(shelf, shelfMapping, shelfParts, ModelTemplates.SHELF_LEFT, true, SideChainPart.LEFT);
		gen.addShelfPart(shelf, shelfMapping, shelfParts, ModelTemplates.SHELF_CENTER, true, SideChainPart.CENTER);
		gen.addShelfPart(shelf, shelfMapping, shelfParts, ModelTemplates.SHELF_RIGHT, true, SideChainPart.RIGHT);
		gen.blockStateOutput.accept(shelfParts);
		gen.registerSimpleItemModel(shelf, ModelTemplates.SHELF_INVENTORY.create(shelf, shelfMapping, gen.modelOutput));
	}

	/**
	 * Step FA8: the anthill in its eight heights (the own templates {@code template_anthill_height_<layers>} of
	 * {@link GroundTemplates} up to 7 layers, vanilla's {@code cube_column} for the full block), the own textures
	 * {@code polishforests:block/anthill} on the sides and {@code anthill_top} on top (tools/art); the item is the model of
	 * one layer, as vanilla's snow layer item.
	 */
	private static void anthill(BlockModelGenerators gen) {
		Block anthill = ModBlocks.anthill();
		TextureMapping textures = new TextureMapping().put(TextureSlot.SIDE, new Material(own("anthill")))
				.put(TextureSlot.TOP, new Material(own("anthill_top"))).put(TextureSlot.END, new Material(own("anthill_top")));
		PropertyDispatch.C1<MultiVariant, Integer> heights = PropertyDispatch.initial(pl.polishforests.block.AnthillBlock.LAYERS);
		Identifier one = null;
		for (int layers = 1; layers <= pl.polishforests.block.AnthillBlock.MAX_LAYERS; layers++) {
			Identifier model = layers == pl.polishforests.block.AnthillBlock.MAX_LAYERS
					? ModelTemplates.CUBE_COLUMN.create(anthill, textures, gen.modelOutput)
					: new ModelTemplate(Optional.of(PolishForests.id(GroundTemplates.anthillHeight(layers))), Optional.of("_height" + 2 * layers),
							TextureSlot.SIDE, TextureSlot.TOP).create(anthill, textures, gen.modelOutput);
			if (layers == 1) {
				one = model;
			}
			heights.select(layers, BlockModelGenerators.plainVariant(model));
		}
		gen.blockStateOutput.accept(MultiVariantGenerator.dispatch(anthill).with(heights));
		gen.registerSimpleItemModel(anthill, one);
	}

	private static Identifier own(String name) {

		return PolishForests.id("block/" + name);
	}

	private static Identifier vanilla(String name) {
		return Identifier.withDefaultNamespace("block/" + name);
	}

	@Override
	public String getName() {
		return "Polish Forests block models";
	}
}
