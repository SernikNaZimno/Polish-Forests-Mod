package pl.polishforests.worldgen.feature;

import com.mojang.serialization.MapCodec;
import java.util.ArrayList;
import java.util.EnumMap;
import java.util.List;
import java.util.Map;
import java.util.stream.Stream;
import net.minecraft.core.BlockPos;
import net.minecraft.core.Direction;
import net.minecraft.core.Holder;
import net.minecraft.util.RandomSource;
import net.minecraft.world.level.ChunkPos;
import net.minecraft.world.level.WorldGenLevel;
import net.minecraft.world.level.block.BigDripleafBlock;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.Blocks;
import net.minecraft.world.level.block.DoublePlantBlock;
import net.minecraft.world.level.block.TallSeagrassBlock;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.block.state.properties.BlockStateProperties;
import net.minecraft.world.level.chunk.ChunkAccess;
import net.minecraft.world.level.chunk.ChunkGenerator;
import net.minecraft.world.level.levelgen.WorldgenRandom;
import net.minecraft.world.level.levelgen.XoroshiroRandomSource;
import net.minecraft.world.level.levelgen.feature.Feature;
import net.minecraft.world.level.material.FluidState;
import net.minecraft.world.level.material.Fluids;
import pl.polishforests.worldgen.chunk.ChunkHabitats;
import pl.polishforests.worldgen.chunk.ForestWorld;
import pl.polishforests.worldgen.feature.config.PlantPalette;
import pl.polishforests.worldgen.feature.plan.ColumnPlan;
import pl.polishforests.worldgen.feature.plan.Ecotone;
import pl.polishforests.worldgen.feature.plan.TreeStandPlan;

/**
 * A column layer of step 9 (docs/03-m2-biomy.md §8.2): {@code polishforests:deadwood}, {@code understory},
 * {@code waterside_zones}, {@code ground_layer} and {@code aquatic_plants}, each a feature type with its own palette
 * ({@link PlantPalette}, JSON) and its own salt. The plan is a pure function ({@link ColumnPlan}) of the chunk habitats
 * ({@link ChunkHabitats}, the levels taken from them) and the column data read from the world; this class only carries
 * it out. A block plant is set with flag 2 only where its place is free (air on land and above water, a water source on
 * the bottom) and it can survive: double plants get both halves ({@code DoublePlantBlock.placeAt}, waterlogged in water,
 * e.g. small dripleaf as cattail in water one block deep on mud), big dripleaf (butterbur) is a leaf on a stem of the
 * plant's height range (1: the leaf on the ground; not the vanilla random height of 2–5), a block with a height above 1
 * is a column (sugar cane as reed). Both halves of a double plant out of water are marked for the post-processing of the
 * chunk, which removes a half whose other half or ground a later feature of a neighbor replaced (a fallen tree, a crown,
 * a sand disk). A feature plant (shrubs, fallen trees) is a placed feature with its own filters. Step PD1 (B3-5 (b)): a
 * tall nettle or iris of step C3 whose upper half would stand in leaves or a log is set as its one-block form instead,
 * which is also what its lower half turns into when the post-processing finds such wood over it.
 *
 * <p>The random values of a plant (the facing of a litter or a flower bed, the height of a block plant, a feature plant's
 * own draws) come from a random source seeded for that plant alone from (world seed, column, layer salt,
 * {@link DecorationRandom#PLANT_SALT}; step L1 of docs/04-pionowy-wycinek.md, DP-107 and DP-115). Before L1 they came from one source
 * per chunk drawn plant after plant, so a plant whose place a neighbor chunk's object (a root flare, a log, a moss carpet)
 * had taken first was skipped without its draws and every later plant of the chunk got other values: the facings of
 * whole litter patches changed with the order in which the chunk and its neighbors were decorated.
 * {@link DecorationRandom#CHUNK_SEQUENCE} restores that sequence (test switch).
 */
public final class PlantLayerFeature implements Feature {
	private static final Map<BiomeDecoration.Dispatcher, MapCodec<PlantLayerFeature>> CODECS = new EnumMap<>(
			BiomeDecoration.Dispatcher.class);

	static {
		for (BiomeDecoration.Dispatcher d : BiomeDecoration.Dispatcher.values()) {
			if (d != BiomeDecoration.Dispatcher.TREE_STAND) {
				CODECS.put(d, PlantPalette.Rule.CODEC.listOf().fieldOf("rules")
						.xmap(rules -> new PlantLayerFeature(d, new PlantPalette(rules)), f -> f.palette.rules()));
			}
		}
	}

	/** Codec of the feature type of a column layer (a separate instance for each, as the registry needs). */
	public static MapCodec<PlantLayerFeature> codec(BiomeDecoration.Dispatcher dispatcher) {
		return CODECS.get(dispatcher);
	}

	/**
	 * Least distance (blocks) of a feature plant (shrub, fallen tree) from a structure piece; block plants only stay off
	 * the footprints themselves (ChunkHabitats mask, {@code StructureGround}).
	 */
	public static final int FEATURE_GAP = 3;

	private final BiomeDecoration.Dispatcher dispatcher;
	private final PlantPalette palette;
	private final List<PlantPalette.Plant> plants = new ArrayList<>();
	private final ColumnPlan.Palette plan;
	/**
	 * Block the podzol under a placed plant of a rule turns into, or null (rounds 1 and 2 of the V12 review,
	 * {@link PlantPalette.Rule#plantGround}).
	 */
	private final BlockState[] plantGround;
	/** Whether a plant of the palette has its own mossy underside, so the ground under it stays (the plant indices). */
	private final boolean[] ownUnderside;
	private final boolean anyPlantGround;
	/** Step C3: the plant indices of the nettle and the yellow iris, one-block or tall ({@link ModFeatures#HERB_PLANS}). */
	private final boolean[] nettleIris;
	private final boolean anyNettleIris;
	/** Rules whose plant ground covers every podzol column they claim (step V13, {@link PlantPalette.Rule#plantGroundColumns}). */
	private final boolean[] plantGroundColumns;
	private final boolean anyPlantGroundColumns;
	private final boolean shore;
	private final boolean seaward;
	/** Whether a rule of the palette asks for a forest edge class (the mantle and fringe of step S8b). */
	private final boolean edges;
	private final long salt;

	public PlantLayerFeature(BiomeDecoration.Dispatcher dispatcher, PlantPalette palette) {
		this.dispatcher = dispatcher;
		this.palette = palette;
		this.salt = TreeStandPlan.SALT * 31 + dispatcher.ordinal() * 0x6A09_E667L;
		List<ColumnPlan.Rule> rules = new ArrayList<>();
		boolean anyShore = false;
		boolean anySeaward = false;
		boolean anyEdge = false;
		for (PlantPalette.Rule r : palette.rules()) {
			List<PlantPalette.Plant> all = r.allPlants();
			int[] index = new int[all.size()];
			int[] weights = new int[all.size()];
			for (int k = 0; k < index.length; k++) {
				PlantPalette.Plant p = all.get(k);
				PlantPalette.Plant key = p.withWeight(1);
				int at = plants.indexOf(key);
				if (at < 0) {
					plants.add(key);
					at = plants.size() - 1;
				}
				index[k] = at;
				weights[k] = p.weight();
			}
			int grounds = 0;
			for (ColumnPlan.Ground g : r.grounds()) {
				grounds |= 1 << g.ordinal();
			}
			anyShore |= r.medium() == ColumnPlan.Medium.SHORE || r.medium() == ColumnPlan.Medium.PUDDLE_SHORE;
			anySeaward |= r.medium() == ColumnPlan.Medium.SEAWARD_EDGE;
			int edgeMask = 0;
			for (Ecotone.Edge e : r.edges()) {
				edgeMask |= 1 << e.ordinal();
			}
			anyEdge |= edgeMask != 0;
			rules.add(new ColumnPlan.Rule(r.condition().match(), r.medium(), r.minDepth(), r.maxDepth(), grounds, r.coverage(),
					r.patch(), index, weights, edgeMask, r.shape(), r.plants().size()));
		}
		this.plan = new ColumnPlan.Palette(rules);
		this.plantGround = new BlockState[rules.size()];
		this.plantGroundColumns = new boolean[rules.size()];
		boolean anyColumns = false;
		for (int r = 0; r < rules.size(); r++) {
			plantGroundColumns[r] = palette.rules().get(r).plantGroundColumns() && palette.rules().get(r).plantGround().isPresent();
			anyColumns |= plantGroundColumns[r];
		}
		this.anyPlantGroundColumns = anyColumns;
		boolean any = false;
		for (int r = 0; r < rules.size(); r++) {
			plantGround[r] = palette.rules().get(r).plantGround().orElse(null);
			any |= plantGround[r] != null;
		}
		this.anyPlantGround = any;
		this.ownUnderside = new boolean[plants.size()];
		for (int k = 0; k < ownUnderside.length; k++) {
			ownUnderside[k] = plants.get(k).block().map(PlantLayerFeature::ownUnderside).orElse(true);
		}
		this.nettleIris = new boolean[plants.size()];
		boolean anyHerb = false;
		for (int k = 0; k < nettleIris.length; k++) {
			nettleIris[k] = plants.get(k).block().map(PlantLayerFeature::nettleOrIris).orElse(false);
			anyHerb |= nettleIris[k];
		}
		this.anyNettleIris = anyHerb;
		this.shore = anyShore;
		this.seaward = anySeaward;
		this.edges = anyEdge;
	}

	public BiomeDecoration.Dispatcher dispatcher() {
		return dispatcher;
	}

	public PlantPalette palette() {
		return palette;
	}

	/** The resolved plan palette (tests and the game test read its rules). */
	public ColumnPlan.Palette plan() {
		return plan;
	}

	public List<PlantPalette.Plant> plants() {
		return plants;
	}

	@Override
	public MapCodec<PlantLayerFeature> codec() {
		return CODECS.get(dispatcher);
	}

	@Override
	public boolean place(WorldGenLevel level, ChunkGenerator generator, RandomSource random, BlockPos origin) {
		long t0 = System.nanoTime();
		int placed = 0;
		try {
			placed = plant(level, generator, origin);
			return placed > 0;
		} finally {
			ModFeatures.STATS.get(dispatcher).add(System.nanoTime() - t0, placed);
		}
	}

	private int plant(WorldGenLevel level, ChunkGenerator generator, BlockPos origin) {
		ChunkAccess chunk = level.getChunk(origin.getX() >> 4, origin.getZ() >> 4);
		ChunkHabitats habitats = ModFeatures.habitats(chunk, generator, level.getSeed());
		if (habitats == null) {
			return 0;
		}
		ChunkPos pos = chunk.getPos();
		ColumnPlan.Columns columns = VegetationColumns.of(level, chunk, habitats, shore, seaward);
		if (dispatcher == BiomeDecoration.Dispatcher.DEADWOOD || dispatcher == BiomeDecoration.Dispatcher.UNDERSTORY
				|| dispatcher == BiomeDecoration.Dispatcher.GROUND_LAYER) {
			// Ecotones (rule Z10, step S8b): the palette of each column from the code of a column across the border within
			// the belt of the pair, and the mantle and fringe of the forest edges (shared by the layers of the chunk; the
			// waterside zones and the aquatic plants follow the water, whose borders are sharp). The understory sees the
			// mantle, the ground layer the fringe.
			ForestWorld world = ForestWorld.of(generator);
			double k = world != null ? world.localScale() : 1;
			ChunkEcotones e = ChunkEcotones.of(level, chunk, habitats, k, world != null ? world.forestBlend(level.getSeed()) : null);
			boolean groundLayer = dispatcher == BiomeDecoration.Dispatcher.GROUND_LAYER;
			columns = columns.with(groundLayer ? e.ground() : e.plants(),
					edges ? groundLayer ? e.groundEdges() : e.shrubEdges() : null);
		}
		int[] planned = ColumnPlan.of(columns, plan, level.getSeed(), pos.x(), pos.z(), salt);
		if (planned.length == 0) {
			return 0;
		}
		WorldgenRandom random = new WorldgenRandom(new XoroshiroRandomSource(TreeStandPlan.seed(level.getSeed(), pos.x(),
				pos.z(), salt)));
		int placed = 0;
		BlockPos.MutableBlockPos at = new BlockPos.MutableBlockPos();
		boolean positional = !DecorationRandom.CHUNK_SEQUENCE;
		ModFeatures.HerbPlans herbPlans = anyNettleIris ? ModFeatures.HERB_PLANS : null;
		for (int p : planned) {
			int column = ColumnPlan.column(p);
			PlantPalette.Plant plant = plants.get(ColumnPlan.plant(p));
			if (herbPlans != null && nettleIris[ColumnPlan.plant(p)]) {
				herbPlans.planned(pos.getMinBlockX() + (column >> 4), pos.getMinBlockZ() + (column & 15));
			}
			if (positional) {
				// Step L1: the draws of this plant depend on its column only, not on the plants before it in the chunk.
				random.setSeed(DecorationRandom.plantSeed(level.getSeed(), pos.getMinBlockX() + (column >> 4),
						pos.getMinBlockZ() + (column & 15), salt));
			}
			int piece = habitats.pieceDistance(column);
			if (piece == 0 || piece <= FEATURE_GAP && plant.feature().isPresent() || habitats.blocked(column)) {
				// Round 1 of the S8 review: nothing on the footprint of a structure piece (moss carpet on the floor
				// planks of a house), no shrub or fallen tree reaching into it.
				continue;
			}
			ColumnPlan.Medium medium = ColumnPlan.medium(p);
			int top = habitats.top()[column];
			int y = medium == ColumnPlan.Medium.WATER_SURFACE ? habitats.water()[column] + 1 : top + 1;
			at.set(pos.getMinBlockX() + (column >> 4), y, pos.getMinBlockZ() + (column & 15));
			if (place(level, generator, random, plant, medium, at)) {
				placed++;
				BlockState ground = plantGround(columns, column, ColumnPlan.plant(p));
				if (ground != null) {
					// Rounds 1 and 2 of the V12 review: a plant without its own mossy underside stands on the ground of its
					// rule (the mossy podzol in the pine forests, the turf in the mixed forest): on bare podzol the plants
					// and their patches read as orange plates (CP-B).
					at.move(Direction.DOWN);
					if (turns(level.getBlockState(at), ground)) {
						level.setBlock(at, ground, Block.UPDATE_CLIENTS);
					}
				}
			}
		}
		if (anyPlantGroundColumns) {
			groundOfColumns(level, habitats, columns, pos, at);
		}
		return placed;
	}

	/**
	 * Step V13 (finding 3 of the V12 review): the podzol of every land column claimed by a rule with
	 * {@link PlantPalette.Rule#plantGroundColumns} turns into the rule's plant ground, with or without a plant (the columns
	 * left uncovered and the patches whose plant was not placed read as bare orange plates). Under a plant with its own
	 * mossy underside the change is hidden. No randomness: the result is a pure function of the columns.
	 */
	private void groundOfColumns(WorldGenLevel level, ChunkHabitats habitats, ColumnPlan.Columns columns, ChunkPos pos,
			BlockPos.MutableBlockPos at) {
		for (int column = 0; column < 256; column++) {
			if (habitats.pieceDistance(column) == 0 || habitats.blocked(column)) {
				continue;
			}
			int r = plan.ruleFor(columns.codes()[column], columns.waterDepth()[column], columns.ground()[column], columns.side()[column],
					columns.edge() == null ? 0 : columns.edge()[column]);
			if (r < 0 || !plantGroundColumns[r]) {
				continue;
			}
			at.set(pos.getMinBlockX() + (column >> 4), habitats.top()[column], pos.getMinBlockZ() + (column & 15));
			if (turns(level.getBlockState(at), plantGround[r])) {
				level.setBlock(at, plantGround[r], Block.UPDATE_CLIENTS);
			}
		}
	}

	/**
	 * Whether the ground block {@code here} turns into the plant ground of a rule: the podzol (rounds 1 and 2 of the V12
	 * review); step F4: the moss block of the bog peat into the sphagnum block (only for that plant ground, so the moss
	 * blocks under the other rules stay).
	 */
	private static boolean turns(BlockState here, BlockState ground) {
		return here.is(Blocks.PODZOL) || here.is(Blocks.MOSS_BLOCK) && ground.is(pl.polishforests.block.ModBlocks.sphagnumBlock());
	}

	/** The ground block of the rule of a column for its placed plant, or null when the ground stays. */
	private BlockState plantGround(ColumnPlan.Columns columns, int column, int plant) {
		if (!anyPlantGround || ownUnderside[plant]) {
			return null;
		}
		int r = plan.ruleFor(columns.codes()[column], columns.waterDepth()[column], columns.ground()[column], columns.side()[column],
				columns.edge() == null ? 0 : columns.edge()[column]);
		return r < 0 ? null : plantGround[r];
	}

	/** Step C3: the nettle or the yellow iris, one-block or tall. */
	static boolean nettleOrIris(BlockState state) {
		Block b = state.getBlock();
		return b == pl.polishforests.block.ModBlocks.ground(pl.polishforests.block.GroundPlant.NETTLE)
				|| b == pl.polishforests.block.ModBlocks.ground(pl.polishforests.block.GroundPlant.YELLOW_IRIS)
				|| b == pl.polishforests.block.ModBlocks.ground(pl.polishforests.block.GroundPlant.TALL_NETTLE)
				|| b == pl.polishforests.block.ModBlocks.ground(pl.polishforests.block.GroundPlant.TALL_YELLOW_IRIS);
	}

	/**
	 * Whether a block plant hides the ground with its own mossy underside: a moss carpet or a state with
	 * {@code mossy=true} (the bilberry over moss, the needle litter over moss of step V12).
	 */
	static boolean ownUnderside(BlockState state) {
		if (state.is(Blocks.MOSS_CARPET) || state.is(Blocks.PALE_MOSS_CARPET)
				|| state.is(pl.polishforests.block.ModBlocks.forestMossCarpet())) {
			return true;
		}
		for (net.minecraft.world.level.block.state.properties.Property<?> property : state.getProperties()) {
			if (property.getName().equals("mossy") && Boolean.TRUE.equals(state.getValue(property))) {
				return true;
			}
		}
		return false;
	}

	/** Places one plant at its position; false when the place is taken or the plant cannot survive there. */
	private static boolean place(WorldGenLevel level, ChunkGenerator generator, RandomSource random, PlantPalette.Plant plant,
			ColumnPlan.Medium medium, BlockPos.MutableBlockPos at) {
		boolean underwater = medium == ColumnPlan.Medium.WATER_BOTTOM;
		BlockState here = level.getBlockState(at);
		// A feature plant (dead wood, a shrub) may also take the place of a moss carpet of the trunk bases (TreeMoss, step
		// V12: written with the trees, before these layers; without this the dead wood of the oak-hornbeam forest lost
		// about a tenth of its objects), as the trees' wood does.
		// A block plant also takes the place of a hanging vine of a placeholder tree ({@link #open}, second stage of step L1).
		boolean feature = plant.feature().isPresent();
		if (underwater ? !isWaterSource(here, level.getFluidState(at))
				: !(feature ? here.isAir() || here.is(Blocks.MOSS_CARPET) || here.is(pl.polishforests.block.ModBlocks.forestMossCarpet())
						: open(here))) {
			return false;
		}
		BlockPos pos = at.immutable();
		if (plant.feature().isPresent()) {
			boolean placed = plant.feature().get().value().place(level, generator, random, pos);
			if (placed && ModFeatures.WOODY_PLACEMENTS != null) {
				ModFeatures.woodyPlaced(pos, ModFeatures.woodySpecies(plant.feature().get()));
			}
			return placed;
		}
		BlockState state = plant.block().orElseThrow();
		if (state.hasProperty(BlockStateProperties.HORIZONTAL_FACING)) {
			state = state.setValue(BlockStateProperties.HORIZONTAL_FACING, Direction.Plane.HORIZONTAL.getRandomDirection(random));
		}
		Block block = state.getBlock();
		if (block instanceof BigDripleafBlock) {
			if (!state.canSurvive(level, pos)) {
				return false;
			}
			int height = height(plant, random);
			Direction facing = state.getValue(BlockStateProperties.HORIZONTAL_FACING);
			BlockPos.MutableBlockPos up = pos.mutable();
			int stems = 0;
			while (stems < height - 1 && open(level.getBlockState(up.move(Direction.UP)))) {
				stems++;
			}
			up.set(pos);
			for (int k = 0; k < stems; k++) {
				level.setBlock(up, Blocks.BIG_DRIPLEAF_STEM.defaultBlockState().setValue(BlockStateProperties.HORIZONTAL_FACING, facing),
						Block.UPDATE_CLIENTS);
				up.move(Direction.UP);
			}
			level.setBlock(up, state, Block.UPDATE_CLIENTS);
			return true;
		}
		if (block instanceof DoublePlantBlock) {
			BlockPos above = pos.above();
			BlockState upper = level.getBlockState(above);
			// Tall seagrass holds water in both halves, so its upper half needs water too (in air it would be a new water
			// source above the surface, which spills); a waterloggable plant may stand with its upper half in air or water.
			boolean free = block instanceof TallSeagrassBlock ? isWaterSource(upper, level.getFluidState(above))
					: open(upper) || state.hasProperty(BlockStateProperties.WATERLOGGED) && isWaterSource(upper, level.getFluidState(above));
			if (!free && !underwater && block instanceof pl.polishforests.block.SeasonalTallHerbBlock herb
					&& pl.polishforests.block.SeasonalTallHerbBlock.woodOver(upper)) {
				// Step PD1 (B3-5 (b), C3-c): under leaves or a log the tall nettle or iris stands as its one-block form, the
				// same block its lower half turns into when the wood comes later (SeasonalTallHerbBlock#updateShape at the
				// post-processing of the chunk), so the floor is the same in any order of the chunks. No draw of the random
				// source (the double plant takes none either), marked for the post-processing as a one-block plant.
				BlockState one = herb.oneBlock();
				if (!one.canSurvive(level, pos)) {
					return false;
				}
				level.setBlock(pos, one, Block.UPDATE_CLIENTS);
				if (level.getFluidState(pos).isEmpty()) {
					level.getChunk(pos).markPosForPostProcessing(pos);
				}
				return true;
			}
			if (!free || !state.canSurvive(level, pos)) {
				return false;
			}
			DoublePlantBlock.placeAt(level, state, pos, Block.UPDATE_CLIENTS);
			ChunkAccess chunk = level.getChunk(pos);
			// Lower half first: the post-processing of a section goes in this order and removes the upper half after the
			// lower one; a waterlogged half is left alone (its fluid would be ticked).
			if (level.getFluidState(pos).isEmpty()) {
				chunk.markPosForPostProcessing(pos);
			}
			if (level.getFluidState(above).isEmpty()) {
				chunk.markPosForPostProcessing(above);
			}
			return true;
		}
		if (underwater && state.hasProperty(BlockStateProperties.WATERLOGGED)) {
			state = state.setValue(BlockStateProperties.WATERLOGGED, true);
		}
		if (!state.canSurvive(level, pos)) {
			return false;
		}
		int height = height(plant, random);
		level.setBlock(pos, state, Block.UPDATE_CLIENTS);
		if (height == 1 && level.getFluidState(pos).isEmpty()) {
			// Review of F1, round 1 (DP-127): a neighbor chunk decorated later can still change the block under the plant (a
			// glacial erratic, the vanilla block blob, sinks its lowest blocks into the ground), and a plant placed after that
			// change fails canSurvive above; the post-processing of the chunk removes a plant that cannot stand where it
			// ended up, so the floor is the same in any order of the chunks.
			level.getChunk(pos).markPosForPostProcessing(pos);
		}
		BlockPos.MutableBlockPos up = pos.mutable();
		for (int k = 1; k < height; k++) {
			up.move(Direction.UP);
			if (!open(level.getBlockState(up))) {
				break;
			}
			level.setBlock(up, state, Block.UPDATE_CLIENTS);
		}
		return true;
	}

	/** Height of a block plant: uniform in the plant's range. */
	private static int height(PlantPalette.Plant plant, RandomSource random) {
		return plant.minHeight() + (plant.maxHeight() > plant.minHeight()
				? random.nextInt(plant.maxHeight() - plant.minHeight() + 1) : 0);
	}

	/**
	 * Whether a block plant may take this place: air, or a hanging vine (second stage of step L1 of
	 * docs/04-pionowy-wycinek.md). The vines of a placeholder tree ({@code leave_vine}) hang down until they meet a block;
	 * when the tree belongs to a neighbor chunk, a vine decorated first took the place of the plant, and a plant placed
	 * first stopped the vine above it, so the forest floor under the crown depended on the order of the chunks. A plant
	 * that replaces the vine's lowest blocks leaves the same vine above it as a vine that met the plant, in both orders.
	 * Step F5: the hop on trunks and shrubs likewise (it goes only on air, so a plant takes its place in both orders).
	 */
	static boolean open(BlockState state) {
		return state.isAir() || state.is(Blocks.VINE) || state.getBlock() instanceof pl.polishforests.block.ClimberBlock;
	}

	private static boolean isWaterSource(BlockState state, FluidState fluid) {
		return fluid.is(Fluids.WATER) && fluid.isSource() && state.is(Blocks.WATER);
	}

	@Override
	public Stream<Holder<Feature>> getSubFeatures() {
		return plants.stream().flatMap(p -> p.feature().stream()).flatMap(f -> f.value().getFeatures());
	}
}
