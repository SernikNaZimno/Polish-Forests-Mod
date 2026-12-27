package pl.polishforests.worldgen.vanilla;

import it.unimi.dsi.fastutil.longs.Long2ObjectOpenHashMap;
import java.util.List;
import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.atomic.LongAdder;
import net.minecraft.core.BlockPos;
import net.minecraft.core.Holder;
import net.minecraft.core.QuartPos;
import net.minecraft.tags.BiomeTags;
import net.minecraft.tags.BlockTags;
import net.minecraft.tags.FluidTags;
import net.minecraft.tags.TagKey;
import net.minecraft.world.level.ChunkPos;
import net.minecraft.world.level.StructureManager;
import net.minecraft.world.level.WorldGenLevel;
import net.minecraft.world.level.biome.Biome;
import net.minecraft.world.level.biome.BiomeManager;
import net.minecraft.world.level.biome.BiomeResolver;
import net.minecraft.world.level.biome.Biomes;
import net.minecraft.world.level.biome.Climate;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.Blocks;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.chunk.ChunkAccess;
import net.minecraft.world.level.chunk.status.ChunkStatus;
import net.minecraft.world.level.levelgen.Heightmap;
import net.minecraft.world.level.levelgen.RandomState;
import org.jspecify.annotations.Nullable;
import pl.polishforests.climate.ClimateBinding;
import pl.polishforests.climate.ColumnClimate;
import pl.polishforests.climate.ColumnClimates;
import pl.polishforests.worldgen.chunk.ChunkHabitats;
import pl.polishforests.worldgen.chunk.ForestWorld;
import pl.polishforests.worldgen.chunk.LooseCover;
import pl.polishforests.worldgen.chunk.MaterialStates;
import pl.polishforests.worldgen.chunk.PolandChunkGenerator;
import pl.polishforests.worldgen.chunk.PolandScale;
import pl.polishforests.worldgen.chunk.PolandSettings;
import pl.polishforests.worldgen.feature.ChunkEcotones;
import pl.polishforests.worldgen.feature.ModFeatures;
import pl.polishforests.worldgen.feature.plan.Ecotone;
import pl.polishforests.worldgen.feature.plan.ForestBlend;
import pl.polishforests.worldgen.habitat.Habitat;
import pl.polishforests.worldgen.habitat.HabitatBiome;
import pl.polishforests.worldgen.landscape.LandscapeScale;
import pl.polishforests.worldgen.landscape.Noise;
import pl.polishforests.worldgen.surface.Material;
import pl.polishforests.worldgen.surface.SoilBlend;
import pl.polishforests.worldgen.surface.StructureGround;
import pl.polishforests.worldgen.surface.SurfaceBuilder;
import pl.polishforests.worldgen.tree.ForestStandMap;

/**
 * The forests of the mod in the world type "Default + Polish Forests" (step W1 of docs/04-pionowy-wycinek.md): the
 * source of the data that the planners read from the landscape model in a "Poland" world.
 *
 * <p><b>Chunk habitats.</b> At the end of the TERRAIN stage of each chunk ({@code NoiseBasedChunkGeneratorMixin}), before
 * any feature of the chunk or of its neighbors writes into it, {@link #attach} stores the {@link ChunkHabitats} of the
 * chunk: the top ground block of each column (heightmap {@code OCEAN_FLOOR_WG}), the water above it (heightmap
 * {@code WORLD_SURFACE_WG} on a water block), the code of the column's biome (the biome the biome filter of the features
 * reads there: the vanilla zoom of the noise biomes at the top block, {@link VanillaForests}), the vegetation mask of the
 * structure pieces and the blocked columns (a vanilla biome, a slope of at least {@link #STEEP} blocks to a neighbor in the
 * chunk, a top that is not soil ({@link #SOIL_TAG}), sand or gravel). The dry columns of a habitat biome with a grass top get the top of the
 * biome's soil (podzol in the pine forests, the litter of the beech forest, muck in the alder carr; the soil patches of
 * {@link SurfaceBuilder#soilTop}). The values are pure functions of the world seed and the chunk's own terrain, so they do
 * not depend on the order in which chunks are generated.
 *
 * <p><b>Fields of the forest.</b> The scale of the objects is the gameplay scale's ({@link #localScale}), the managed share
 * the default of D9, the stand map has a seed of its own (salt {@value #STAND_SALT}), the soil patches too
 * ({@value #SOIL_SALT}), and the blend of the slice forests reads the habitat of the surface biome at each lattice point.
 *
 * <p><b>Mod soils (step W1S).</b> With the option {@link W1Options#modSoils} of the world (on in new worlds) every column
 * with a habitat code whose top is vanilla loose ground gets the full soil profile of the mod instead of the soil top alone
 * ({@link W1Soils}; a site forest its own soil, not its host's): the shape of the terrain stays vanilla. Off (a world made
 * before W1S) the world is that of step DR4R. Step W1S2: with the option the soil ecotones are part of the profile at the
 * end of TERRAIN ({@link #soilBlend}, from codes computed for the chunk and its neighbors), not written before the
 * decoration ({@link #blendSoil} does nothing then), so the soil of a column is a function of the seed and the column.
 */
public final class VanillaForestWorld implements ForestWorld {
	/** Salt of the stand map's seed (a new field, a new salt). */
	public static final String STAND_SALT = "vanilla_forests.stands";
	/** Salt of the seed of the soil patches (a new field, a new salt). */
	public static final String SOIL_SALT = "vanilla_forests.soil";
	/** Least height difference (blocks) to a neighbor of the chunk that makes a column too steep for the vegetation. */
	public static final int STEEP = 4;
	/**
	 * Block Y at which the surface biome of a column is read for the blend, the commands and the column climates: the top of
	 * the vanilla overworld, above any terrain, so never a cave biome. Step DR4-lite (DP-120): Y 256 until then, below the
	 * highest vanilla peaks, where the probe could read a cave biome; above the terrain the depth parameter of every surface
	 * biome is the same, so every column whose surface lies below Y 256 reads the same biome as before.
	 */
	static final int SURFACE_BIOME_Y = 319;

	/** Chunks whose habitats were attached, and the soil tops changed (diagnostics of the game test). */
	public static final LongAdder ATTACHED = new LongAdder();
	public static final LongAdder SOIL_TOPS = new LongAdder();
	public static final LongAdder SOIL_BLENDED = new LongAdder();
	/** DP-225: chunks of an older version whose habitats were computed again ({@link #renew}; diagnostics of the game test). */
	public static final LongAdder RENEWED = new LongAdder();
	/** Step W1S: the columns that got the soil profile of the mod, and the blocks it wrote (diagnostics of the game test). */
	public static final LongAdder SOIL_PROFILES = new LongAdder();
	public static final LongAdder SOIL_PROFILE_BLOCKS = new LongAdder();

	private final VanillaForestsBiomeSource source;
	private final Map<Holder<Biome>, Integer> codes = new ConcurrentHashMap<>();
	/**
	 * Steps DR4-lite and DR4R: the open land of each biome ({@code {ordinal of VanillaForests.OpenLand, stand code}}, the
	 * ordinal -1 for none, the stand code 0 unless {@link VanillaForests.OpenLand#STAND}).
	 */
	private final Map<Holder<Biome>, int[]> openLands = new ConcurrentHashMap<>();
	private static final int[] NO_OPEN_LAND = {-1, 0};
	private volatile @Nullable Binding binding;
	private volatile @Nullable ForestStandMap standMap;
	private volatile @Nullable ForestBlend forestBlend;
	/** Step C2: whether the habitat biomes got their climate profile ({@link #bindClimate}). */
	private volatile boolean climateBound;

	/**
	 * The random state of the world and what is built from its seed (step DR4R, stage 2: the climate samplers of the vanilla
	 * source and the noises of the site forests, {@link VanillaSites}).
	 */
	private record Binding(RandomState randomState, long seed, SurfaceBuilder soil, ThreadLocal<BiomeResolver> resolvers,
			Noise copses, ThreadLocal<Climate.Sampler> climates, Noise siteBands, Noise sitePatches) {
	}

	/**
	 * Step DR4R, stage 2: the site forest of each quart column a thread has asked for ({@link #siteAt}; 0 none, else 1 + the
	 * index in {@link VanillaSites#FORESTS}), for the binding it was computed with.
	 */
	private static final class SiteMemo {
		final it.unimi.dsi.fastutil.longs.Long2ByteOpenHashMap sites = new it.unimi.dsi.fastutil.longs.Long2ByteOpenHashMap();
		@Nullable Binding binding;
	}

	private static final ThreadLocal<SiteMemo> SITE_MEMO = ThreadLocal.withInitial(SiteMemo::new);
	/** Most quart columns a thread remembers before it forgets them all (about 1 MB). */
	private static final int SITE_MEMO_SIZE = 1 << 16;
	/** Step DR4R, stage 2: the host of each biome ({@link VanillaSites.Host} ordinal, -1 none). */
	private final Map<Holder<Biome>, Integer> hosts = new ConcurrentHashMap<>();
	/**
	 * Step DR4R, stage 2: the world whose chunk this thread decorates (null when none): during the decoration the biomes a
	 * feature reads through the biome manager of the generation region are the site forests ({@link #decorationBiome}).
	 */
	private static final ThreadLocal<@Nullable VanillaForestWorld> DECORATING = new ThreadLocal<>();

	VanillaForestWorld(VanillaForestsBiomeSource source) {
		this.source = source;
	}

	/** The biome source of this world. */
	public VanillaForestsBiomeSource source() {
		return source;
	}

	/** Binds the world's random state (the server binds it when the level loads, the TERRAIN hook again). */
	public void bind(RandomState randomState) {
		Binding b = binding;
		if (b != null && b.randomState() == randomState) {
			return;
		}
		long seed = randomState.seed();
		SurfaceBuilder soil = new SurfaceBuilder(new Noise(seed).derive(SOIL_SALT).seed(), PolandScale.GAMEPLAY.vertical(), true,
				LooseCover.THIN, false);
		binding = new Binding(randomState, seed, soil,
				ThreadLocal.withInitial(() -> source.stableResolver(randomState)),
				new Noise(seed).derive(VanillaForests.COPSE_SALT),
				ThreadLocal.withInitial(() -> randomState.createClimateSampler(
						net.minecraft.world.level.levelgen.densityfunction.SamplerContext.EMPTY_UNCACHED)),
				new Noise(seed).derive(VanillaSites.BAND_SALT), new Noise(seed).derive(VanillaSites.PATCH_SALT));
	}

	private Binding binding() {
		Binding b = binding;
		if (b == null) {
			throw new IllegalStateException("The world type Default + Polish Forests is not bound to a world yet");
		}
		return b;
	}

	/** Whether a random state is bound (the commands need one). */
	public boolean bound() {
		return binding != null;
	}

	// ------------------------------------------------------------------ ForestWorld

	@Override
	public double localScale() {
		return LandscapeScale.GAMEPLAY.local();
	}

	@Override
	public double managedForestShare() {
		return PolandSettings.DEFAULT.managedForestShare();
	}

	@Override
	public long standSeed(long worldSeed) {
		return new Noise(worldSeed).derive(STAND_SALT).seed();
	}

	@Override
	public ForestStandMap standMap(long worldSeed) {
		ForestStandMap m = standMap;
		long s = standSeed(worldSeed);
		if (m != null && m.matches(s, localScale(), managedForestShare())) {
			return m;
		}
		// Step F1: the stand profiles by forest from the world's blend lattice (a pure function of the world).
		m = new ForestStandMap(s, localScale(), managedForestShare(), forestBlend(worldSeed).standProfiles());
		standMap = m;
		return m;
	}

	@Override
	public ForestBlend forestBlend(long worldSeed) {
		ForestBlend b = forestBlend;
		if (b != null && b.worldSeed() == worldSeed) {
			return b;
		}
		b = new ForestBlend(worldSeed, localScale(), this::surfaceCode);
		forestBlend = b;
		return b;
	}

	@Override
	public boolean caveFeatures() {
		return true;
	}

	@Override
	public boolean vanilla() {
		return true;
	}

	/**
	 * Step DR4R, stage 2 (M3-11): the vertical scale of that world, for the ranges of the species by elevation H (the larch;
	 * the sessile oak of DR2): {@value #METERS_PER_BLOCK} m per block above the sea level Y 63 (minor choice DR4R-h), so the
	 * vanilla lowlands (Y 63–83) are 0–200 m, the hills up to about Y 125 600 m, the snowy slopes above Y 150 the
	 * subalpine belt (900 m and more).
	 */
	@Override
	public pl.polishforests.worldgen.chunk.VerticalScale vertical() {
		return VERTICAL;
	}

	/** Meters per block above the sea level in {@link #vertical()} (minor choice DR4R-h). */
	public static final double METERS_PER_BLOCK = 10;

	/** The vertical scale of that world ({@link #vertical()}): the vanilla overworld frame, linear above the sea. */
	static final pl.polishforests.worldgen.chunk.VerticalScale VERTICAL = new pl.polishforests.worldgen.chunk.VerticalScale() {
		@Override
		public int minY() {
			return -64;
		}

		@Override
		public int height() {
			return 384;
		}

		@Override
		public int seaLevelY() {
			return 63;
		}

		@Override
		public double blocksForMeters(double meters) {
			return meters / METERS_PER_BLOCK;
		}

		@Override
		public double metersForBlocks(double blocks) {
			return blocks * METERS_PER_BLOCK;
		}
	};

	// ------------------------------------------------------------------ codes

	/** The habitat code of a column of this biome ({@link VanillaForests}). */
	public int code(Holder<Biome> biome) {
		Integer c = codes.get(biome);
		if (c == null) {
			c = computeCode(biome);
			codes.put(biome, c);
		}
		return c;
	}

	private static int computeCode(Holder<Biome> biome) {
		HabitatBiome habitat = biome.unwrapKey()
				.filter(k -> pl.polishforests.PolishForests.MOD_ID.equals(k.identifier().getNamespace()))
				.map(k -> HabitatBiome.byId(k.identifier().getPath())).orElse(null);
		if (habitat != null && VanillaForests.present(habitat)) {
			return VanillaForests.code(habitat);
		}
		String path = biome.unwrapKey().map(k -> k.identifier().getPath()).orElse("");
		return VanillaForests.foreignCode(VanillaForests.foreign(path, biome.is(BiomeTags.IS_RIVER), biome.is(BiomeTags.IS_OCEAN),
				biome.is(BiomeTags.IS_BEACH)));
	}

	/** Step DR4-lite: the open land of a vanilla biome whose trees are the planner's, or null. */
	public VanillaForests.@Nullable OpenLand openLand(Holder<Biome> biome) {
		int o = openLandEntry(biome)[0];
		return o < 0 ? null : VanillaForests.OpenLand.values()[o];
	}

	/** Step DR4R: the stand code of a vanilla biome of {@link VanillaForests.OpenLand#STAND}, else 0. */
	public int standCode(Holder<Biome> biome) {
		return openLandEntry(biome)[1];
	}

	private int[] openLandEntry(Holder<Biome> biome) {
		int[] o = openLands.get(biome);
		if (o == null) {
			String path = biome.unwrapKey().filter(k -> "minecraft".equals(k.identifier().getNamespace()))
					.map(k -> k.identifier().getPath()).orElse(null);
			VanillaForests.OpenLand land = path == null ? null : VanillaForests.openLand(path);
			if (land == null) {
				o = NO_OPEN_LAND;
			} else {
				HabitatBiome stand = land == VanillaForests.OpenLand.STAND ? VanillaForests.standForest(path) : null;
				o = new int[] {land.ordinal(), stand == null ? 0 : VanillaForests.standCode(stand)};
			}
			openLands.put(biome, o);
		}
		return o;
	}

	/**
	 * Whether a code is the code of a forest column of the mod in this world (a habitat biome; not a foreign column, and
	 * since step DR4R not a stand of the open land, {@link VanillaForests#forestCode}).
	 */
	public static boolean forest(int code) {
		return VanillaForests.forestCode(code);
	}

	/**
	 * The surface biome of column (x, z) (no zoom; the quart at {@link #SURFACE_BIOME_Y}); step DR4R, stage 2: the site
	 * forest where one grows ({@link #siteBiome}).
	 */
	public Holder<Biome> surfaceBiome(int x, int z) {
		int qx = QuartPos.fromBlock(x);
		int qz = QuartPos.fromBlock(z);
		return siteBiome(binding().resolvers().get().getNoiseBiome(qx, QuartPos.fromBlock(SURFACE_BIOME_Y), qz), qx, qz);
	}

	// ------------------------------------------------------------------ site forests (step DR4R, stage 2)

	/**
	 * Step DR4R, stage 2: the biome of a quart of the quart column (qx, qz) whose biome in the biome source is {@code biome}:
	 * the site forest of the column ({@link VanillaSites#site}) when the biome is its host, else the biome itself (a cave
	 * biome below the surface stays). A pure function of the world seed and the quart column: the climate of the vanilla
	 * source at the column and the noises of the site forests.
	 */
	public Holder<Biome> siteBiome(Holder<Biome> biome, int qx, int qz) {
		int host = host(biome);
		if (host < 0) {
			return biome;
		}
		HabitatBiome site = siteAt(VanillaSites.Host.values()[host], qx, qz);
		return site == null ? biome : source.holder(site);
	}

	/** The host of a biome of the source ({@link VanillaSites.Host} ordinal), or -1. */
	private int host(Holder<Biome> biome) {
		Integer h = hosts.get(biome);
		if (h == null) {
			VanillaSites.Host host = biome.unwrapKey().map(k -> {
				String path = k.identifier().getPath();
				if ("minecraft".equals(k.identifier().getNamespace())) {
					return VanillaSites.host(path);
				}
				HabitatBiome habitat = pl.polishforests.PolishForests.MOD_ID.equals(k.identifier().getNamespace())
						? HabitatBiome.byId(path) : null;
				return habitat != null && VanillaForests.REPLACEMENTS.containsValue(habitat) ? VanillaSites.host(habitat) : null;
			}).orElse(null);
			h = host == null ? -1 : host.ordinal();
			hosts.put(biome, h);
		}
		return h;
	}

	/**
	 * The site forest of the quart column (qx, qz) of a host (memoized per thread). The key holds the host too: the quarts
	 * of one column can hold biomes of different hosts (the vanilla biome changes with the height), and a key of the column
	 * alone made the answer depend on which quart asked first, so on the order of the chunks (determinism, plains window).
	 */
	private @Nullable HabitatBiome siteAt(VanillaSites.Host host, int qx, int qz) {
		Binding b = binding();
		SiteMemo memo = SITE_MEMO.get();
		if (memo.binding != b || memo.sites.size() >= SITE_MEMO_SIZE) {
			memo.sites.clear();
			memo.binding = b;
		}
		long key = (long) host.ordinal() << 42 | ((long) qx & 0x1F_FFFFL) << 21 | (long) qz & 0x1F_FFFFL;
		byte known = memo.sites.getOrDefault(key, (byte) -1);
		if (known < 0) {
			Climate.TargetPoint p = b.climates().get().sample(qx, QuartPos.fromBlock(SURFACE_BIOME_Y), qz);
			double x = QuartPos.toBlock(qx) + 2;
			double z = QuartPos.toBlock(qz) + 2;
			HabitatBiome site = VanillaSites.site(host, Climate.unquantizeCoord(p.temperature()), Climate.unquantizeCoord(p.humidity()),
					Climate.unquantizeCoord(p.continentalness()), Climate.unquantizeCoord(p.erosion()),
					Climate.unquantizeCoord(p.weirdness()),
					VanillaSites.baseHeight(Climate.unquantizeCoord(p.depth()), QuartPos.toBlock(QuartPos.fromBlock(SURFACE_BIOME_Y))),
					b.siteBands().at(x, z, VanillaSites.BAND_WAVELENGTH),
					b.sitePatches().fbm(x, z, VanillaSites.PATCH_WAVELENGTH, 2, 0.5));
			known = (byte) (site == null ? 0 : 1 + VanillaSites.FORESTS.indexOf(site));
			memo.sites.put(key, known);
		}
		return known == 0 ? null : VanillaSites.FORESTS.get(known - 1);
	}

	/**
	 * Step DR4R, stage 2: at the start of the decoration of a chunk (its neighbors all hold their terrain, so no surface rule
	 * reads its biomes any more) its biomes become the site forests ({@link #siteBiome}), the biomes the game keeps, shows and
	 * spawns by. Until then the chunk holds the biomes of the source, so its terrain and the terrain of its neighbors are
	 * vanilla.
	 *
	 * <p>Batch Q2: the biomes of the source are read before the fill. zFastNoise (optimization pack) fills the sections in
	 * place, so reading the chunk inside the resolver met half-written palettes ({@code MissingPaletteEntryException},
	 * chunks that never finished their features); the vanilla fill swaps each section only after it, so the result there is
	 * the same.
	 */
	public void writeSites(ChunkAccess chunk) {
		int qx0 = QuartPos.fromBlock(chunk.getPos().getMinBlockX());
		int qz0 = QuartPos.fromBlock(chunk.getPos().getMinBlockZ());
		int qy0 = QuartPos.fromBlock(chunk.getMinY());
		int quartsY = QuartPos.fromBlock(chunk.getHeight());
		@SuppressWarnings("unchecked")
		Holder<Biome>[] source = new Holder[16 * quartsY];
		for (int y = 0; y < quartsY; y++) {
			for (int x = 0; x < 4; x++) {
				for (int z = 0; z < 4; z++) {
					source[(y * 4 + x) * 4 + z] = chunk.getNoiseBiome(qx0 + x, qy0 + y, qz0 + z);
				}
			}
		}
		boolean[] any = {false};
		chunk.fillBiomesFromNoise((qx, qy, qz) -> {
			int y = Math.clamp(qy - qy0, 0, quartsY - 1);
			Holder<Biome> b = source[(y * 4 + ((qx - qx0) & 3)) * 4 + ((qz - qz0) & 3)];
			Holder<Biome> s = siteBiome(b, qx, qz);
			any[0] |= s != b;
			return s;
		});
		if (any[0]) {
			SITE_CHUNKS.increment();
		}
	}

	/** Step DR4R, stage 2: chunks whose biomes got a site forest (diagnostics of the game test). */
	public static final LongAdder SITE_CHUNKS = new LongAdder();

	/** Step DR4R, stage 2: marks the thread as decorating a chunk of this world; returns the previous mark. */
	public @Nullable VanillaForestWorld decorating() {
		VanillaForestWorld previous = DECORATING.get();
		DECORATING.set(this);
		return previous;
	}

	/** Step DR4R, stage 2: restores the mark of {@link #decorating()}. */
	public static void doneDecorating(@Nullable VanillaForestWorld previous) {
		if (previous == null) {
			DECORATING.remove();
		} else {
			DECORATING.set(previous);
		}
	}

	/**
	 * Step DR4R, stage 2: the biome a feature reads at quart (qx, qz) through the biome manager of a generation region while
	 * this thread decorates a chunk of that world type: the site forest, whether or not the chunk that holds the quart has
	 * been decorated (and so got its site forests, {@link #writeSites}) already. Without such a decoration the biome itself.
	 */
	public static Holder<Biome> decorationBiome(Holder<Biome> biome, int qx, int qz) {
		VanillaForestWorld world = DECORATING.get();
		return world == null ? biome : world.siteBiome(biome, qx, qz);
	}

	/** Step DR4R, stage 2: the holders of the site forests (the decoration tries their features in every chunk). */
	public List<Holder<Biome>> siteHolders() {
		return VanillaSites.FORESTS.stream().map(source::holder).toList();
	}

	/** The habitat code of the surface biome of column (x, z): the sampler of the blend and of the commands. */
	public int surfaceCode(int x, int z) {
		return code(surfaceBiome(x, z));
	}

	// ------------------------------------------------------------------ chunk habitats

	/**
	 * Computes and attaches the habitats of a chunk at the end of its TERRAIN stage, and writes the soil tops. Step C2: a
	 * chunk with a habitat biome on the surface also gets its column climate ({@link ColumnClimates#TYPE}: the base
	 * temperature of each column's vanilla biome before the swap), and the habitat biomes get their climate profile before
	 * the first chunk is decorated ({@code freeze_top_layer} reads it).
	 */
	public void attach(ChunkAccess chunk, RandomState randomState, StructureManager structureManager) {
		bind(randomState);
		bindClimate();
		float[] bases = new float[256];
		put(chunk, habitats(chunk, structureManager, true, bases), bases);
		ATTACHED.increment();
	}

	private void bindClimate() {
		if (!climateBound) {
			climateBound = true;
			ClimateBinding.attachVanillaColumns(source.possibleBiomes());
		}
	}

	/** Attaches the habitats and, where a habitat biome is on the surface, the column climate (step C2). */
	private static void put(ChunkAccess chunk, ChunkHabitats h, float[] bases) {
		chunk.setAttached(ModFeatures.CHUNK_HABITATS, h);
		for (int i = 0; i < 256; i++) {
			if (forest(h.codes()[i])) {
				chunk.setAttached(ColumnClimates.TYPE, ColumnClimate.of(bases));
				ColumnClimates.ATTACHED.increment();
				break;
			}
		}
	}

	/**
	 * DP-225: before the decoration of a chunk the habitats that an older version computed for it and its neighbors are
	 * computed again. Around the explored land a save keeps a ring of chunks with their terrain only, and 1.0 left the
	 * savanna, the jungle and the other wooded biomes to the trees of vanilla, which this version skips ({@link
	 * VanillaTrees}), so that ring stayed without trees. The neighbors too, because the features read their columns at the
	 * border, whichever chunk comes first; a neighbor that has its features keeps the habitats they were placed by. What
	 * this version saved stays: a neighbor's features may have changed the ground of such a chunk since its terrain was done.
	 */
	public void renew(WorldGenLevel level, ChunkAccess chunk) {
		ChunkPos here = chunk.getPos();
		for (int dx = -1; dx <= 1; dx++) {
			for (int dz = -1; dz <= 1; dz++) {
				ChunkAccess c = dx == 0 && dz == 0 ? chunk : level.getChunk(here.x() + dx, here.z() + dz);
				ChunkHabitats saved = c.getAttached(ModFeatures.CHUNK_HABITATS);
				if (saved != null && saved.outdated() && !c.getPersistedStatus().isOrAfter(ChunkStatus.FEATURES)) {
					bindClimate();
					float[] bases = new float[256];
					put(c, renewed(c, saved, bases), bases);
					RENEWED.increment();
				}
			}
		}
	}

	/**
	 * DP-225: the habitats of a chunk with its terrain only, from the ground, the water and the structures of its saved ones
	 * (the terrain is that of the save) and the biomes as this version reads them. Public for the census of the game test.
	 */
	public ChunkHabitats renewed(ChunkAccess chunk, ChunkHabitats saved) {
		return renewed(chunk, saved, null);
	}

	private ChunkHabitats renewed(ChunkAccess chunk, ChunkHabitats saved, float @Nullable [] bases) {
		return columns(chunk, saved.top(), saved.water(), saved.structures(), new boolean[256], bases);
	}

	/**
	 * The habitats of a chunk that holds its terrain only (see the class description); with {@code soil} the dry tops of the
	 * habitat biomes are turned into their soil.
	 */
	ChunkHabitats habitats(ChunkAccess chunk, StructureManager structureManager, boolean soil) {
		return habitats(chunk, structureManager, soil, null);
	}

	/**
	 * As {@link #habitats(ChunkAccess, StructureManager, boolean)}; with {@code bases} (256 entries) also the base
	 * temperature of the vanilla biome of each column before the swap (step C2): the noise biome that the vanilla zoom
	 * picks at the top block, unswapped ({@link #vanillaBase}).
	 */
	ChunkHabitats habitats(ChunkAccess chunk, StructureManager structureManager, boolean soil, float @Nullable [] bases) {
		Binding b = binding();
		ChunkPos pos = chunk.getPos();
		int x0 = pos.getMinBlockX();
		int z0 = pos.getMinBlockZ();
		short[] tops = new short[256];
		short[] water = new short[256];
		BlockPos.MutableBlockPos at = new BlockPos.MutableBlockPos();
		for (int i = 0; i < 256; i++) {
			int x = x0 + (i >> 4);
			int z = z0 + (i & 15);
			int top = chunk.getHeight(Heightmap.Types.OCEAN_FLOOR_WG, x, z);
			int surface = chunk.getHeight(Heightmap.Types.WORLD_SURFACE_WG, x, z);
			tops[i] = (short) top;
			water[i] = surface > top && chunk.getFluidState(at.set(x, surface, z)).is(FluidTags.WATER) ? (short) surface
					: ChunkHabitats.NO_WATER;
		}
		byte[] structures = StructureGround.mask(tops, PolandChunkGenerator.structurePieces(structureManager, pos), x0, z0);
		// Step W1S (round 1): the columns of the snowy plains keep their vanilla top (docs/07 section 2.5: the snowy biomes stay).
		boolean[] snowy = new boolean[256];
		ChunkHabitats h = columns(chunk, tops, water, structures == null ? ChunkHabitats.NO_STRUCTURES : structures, snowy, bases);
		if (soil) {
			if (modSoils()) {
				soilProfiles(chunk, h, b, at, snowy);
			} else {
				soilTops(chunk, h, b.soil(), at, b);
			}
		}
		return h;
	}

	/**
	 * The habitats of a chunk whose ground, water and structures are known: the codes of its biomes and the masks of the
	 * vegetation. Marks the columns of the snowy plains in {@code snowy}; {@code bases} as in {@link #habitats}.
	 */
	private ChunkHabitats columns(ChunkAccess chunk, short[] tops, short[] water, byte[] structures, boolean[] snowy,
			float @Nullable [] bases) {
		Binding b = binding();
		int x0 = chunk.getPos().getMinBlockX();
		int z0 = chunk.getPos().getMinBlockZ();
		int[] codes = new int[256];
		long[] blocked = new long[4];
		boolean anyBlocked = false;
		// Step DR4R, stage 2: the site forests of the chunk and of its neighbors (the chunk holds the biomes of the source until
		// its decoration, writeSites).
		BiomeResolver plain = resolver(chunk, b);
		LastQuart quart = new LastQuart((qx, qy, qz) -> siteBiome(plain.getNoiseBiome(qx, qy, qz), qx, qz));
		BiomeManager zoom = new BiomeManager(quart, BiomeManager.obfuscateSeed(b.seed()));
		BlockPos.MutableBlockPos at = new BlockPos.MutableBlockPos();
		boolean[] ground = new boolean[256];
		// Steps DR4-lite and DR4R: the open land with trees of each column (null: none) and the snowy ground of a grove.
		VanillaForests.OpenLand[] open = new VanillaForests.OpenLand[256];
		boolean anyOpen = false;
		for (int i = 0; i < 256; i++) {
			int x = x0 + (i >> 4);
			int z = z0 + (i & 15);
			Holder<Biome> biome = zoom.getBiome(at.set(x, tops[i], z));
			codes[i] = code(biome);
			snowy[i] = biome.is(Biomes.SNOWY_PLAINS);
			VanillaForests.OpenLand land = openLand(biome);
			if (land != null) {
				open[i] = land;
				anyOpen = true;
				codes[i] = VanillaForests.columnCode(land, land == VanillaForests.OpenLand.MEADOW && VanillaForests.copse(b.copses(), x, z),
						codes[i], standCode(biome));
			}
			if (bases != null) {
				bases[i] = vanillaBase(biome, quart, b);
			}
			BlockState state = chunk.getBlockState(at.set(x, tops[i], z));
			// Step DR4R, stage 2: the dwarf pine scrub of the snowy slopes stands on their snow, as the spruces of the grove.
			ground[i] = soil(state) || (open[i] == VanillaForests.OpenLand.GROVE
					|| Habitat.biome(codes[i]) == HabitatBiome.DWARF_PINE_SCRUB) && state.is(Blocks.SNOW_BLOCK);
		}
		long[] openTrees = ChunkHabitats.NO_OPEN_TREES;
		if (anyOpen) {
			openTrees = new long[4];
			for (int i = 0; i < 256; i++) {
				if (open[i] != null && ground[i] && !steep(tops, i)) {
					openTrees[i >> 6] |= 1L << (i & 63);
				}
			}
		}
		for (int i = 0; i < 256; i++) {
			if (!forest(codes[i]) || !ground[i] || steep(tops, i)) {
				blocked[i >> 6] |= 1L << (i & 63);
				anyBlocked = true;
			}
		}
		return new ChunkHabitats(codes, tops, water, VanillaForests.OCEANICITY, VanillaForests.MOUNTAIN_INFLUENCE, structures,
				ChunkHabitats.NO_CAVES, anyBlocked ? blocked : ChunkHabitats.NONE_BLOCKED, openTrees);
	}

	/**
	 * The ground blocks of the vegetation besides sand and gravel: in 26.3 {@code #minecraft:dirt} holds only dirt, coarse
	 * dirt and rooted dirt, the grass block, podzol and mycelium are {@code #minecraft:grass_blocks}, and
	 * {@code #minecraft:substrate_overworld} joins them with mud and moss (round 1 of stage 2 of W1: with {@code #dirt} every
	 * grass column was blocked).
	 */
	public static final TagKey<Block> SOIL_TAG = BlockTags.SUBSTRATE_OVERWORLD;

	/** Whether a top block carries vegetation: soil, sand or gravel (not rock, ice or snow). */
	public static boolean soil(BlockState state) {
		return state.is(SOIL_TAG) || state.is(BlockTags.SAND) || state.is(Blocks.GRAVEL);
	}

	/** Whether column i differs by at least {@link #STEEP} blocks from a neighbor column of the chunk. */
	public static boolean steep(short[] tops, int i) {
		int x = i >> 4;
		int z = i & 15;
		int t = tops[i];
		return x > 0 && Math.abs(t - tops[i - 16]) >= STEEP || x < 15 && Math.abs(t - tops[i + 16]) >= STEEP
				|| z > 0 && Math.abs(t - tops[i - 1]) >= STEEP || z < 15 && Math.abs(t - tops[i + 1]) >= STEEP;
	}

	/** A resolver that remembers the quart of its last answer (the vanilla zoom asks exactly one per position). */
	private static final class LastQuart implements BiomeResolver {
		private final BiomeResolver inner;
		/** Base temperatures of the unswapped vanilla biomes by quart, memoized for the chunk (step C2). */
		final it.unimi.dsi.fastutil.longs.Long2FloatOpenHashMap unswapped = new it.unimi.dsi.fastutil.longs.Long2FloatOpenHashMap();
		int x;
		int y;
		int z;

		LastQuart(BiomeResolver inner) {
			this.inner = inner;
			unswapped.defaultReturnValue(Float.NaN);
		}

		@Override
		public Holder<Biome> getNoiseBiome(int quartX, int quartY, int quartZ) {
			x = quartX;
			y = quartY;
			z = quartZ;
			return inner.getNoiseBiome(quartX, quartY, quartZ);
		}
	}

	/**
	 * Step C2: the base temperature of the vanilla biome behind a biome the zoom returned at the quart {@code q} picked: a
	 * biome that stays has its own; a habitat biome has the one shared by every vanilla forest it replaces
	 * ({@link VanillaForestsBiomeSource#replacedBase}), or, when they differ (the montane spruce forest: the old growth
	 * spruce taiga 0.25 and the snowy taiga -0.5), the base temperature of the unswapped biome of the source at that quart.
	 */
	private float vanillaBase(Holder<Biome> biome, LastQuart q, Binding b) {
		// Step DR4R, stage 2: a site forest takes the base temperature of the vanilla biome below it, at that quart.
		float shared = isSite(biome) ? Float.NaN : source.replacedBase(biome);
		if (!Float.isNaN(shared)) {
			return shared;
		}
		// The zoom picks among a few dozen quarts per chunk: one lookup of the vanilla source per quart.
		long key = ((long) q.x & 0x1FFFFFL) << 42 | ((long) q.y & 0x1FFFFFL) << 21 | (long) q.z & 0x1FFFFFL;
		float t = q.unswapped.get(key);
		if (Float.isNaN(t)) {
			t = VanillaForestsBiomeSource.carverBiome(b.resolvers().get(), q.x, q.y, q.z).value().getBaseTemperature();
			q.unswapped.put(key, t);
		}
		return t;
	}

	/** Step C2: the vanilla biome of the source at the surface of column (x, z) before the swap (quart at Y 256). */
	public Holder<Biome> vanillaSurfaceBiome(int x, int z) {
		return VanillaForestsBiomeSource.carverBiome(binding().resolvers().get(), QuartPos.fromBlock(x),
				QuartPos.fromBlock(SURFACE_BIOME_Y), QuartPos.fromBlock(z));
	}

	/**
	 * The noise biomes for the zoom: the chunk's own quarts, and around it the biome source's (the same biomes the
	 * neighbors hold, memoized for the call).
	 */
	private static BiomeResolver resolver(ChunkAccess chunk, Binding b) {
		ChunkPos pos = chunk.getPos();
		int qx0 = QuartPos.fromBlock(pos.getMinBlockX());
		int qz0 = QuartPos.fromBlock(pos.getMinBlockZ());
		int minQy = QuartPos.fromBlock(chunk.getMinY());
		int maxQy = minQy + QuartPos.fromBlock(chunk.getHeight()) - 1;
		BiomeResolver outside = b.resolvers().get();
		Long2ObjectOpenHashMap<Holder<Biome>> memo = new Long2ObjectOpenHashMap<>();
		return (qx, qy, qz) -> {
			if (qx >= qx0 && qx < qx0 + 4 && qz >= qz0 && qz < qz0 + 4) {
				return chunk.getNoiseBiome(qx, qy, qz);
			}
			int y = Math.clamp(qy, minQy, maxQy);
			long key = ((long) qx & 0x1FFFFFL) << 42 | ((long) y & 0x1FFFFFL) << 21 | (long) qz & 0x1FFFFFL;
			Holder<Biome> h = memo.get(key);
			if (h == null) {
				h = outside.getNoiseBiome(qx, y, qz);
				memo.put(key, h);
			}
			return h;
		};
	}

	/** Step DR4R, stage 2: whether a biome is a site forest ({@link VanillaSites#FORESTS}). */
	private static boolean isSite(Holder<Biome> biome) {
		return biome.unwrapKey().filter(k -> pl.polishforests.PolishForests.MOD_ID.equals(k.identifier().getNamespace()))
				.map(k -> HabitatBiome.byId(k.identifier().getPath())).map(VanillaForests::site).orElse(false);
	}

	/**
	 * Step DR4R round 1: the habitat code of a column without the site forests: what the column of the zoomed vanilla biome
	 * {@code biome} holds in the world of 1.0 (the replacement's code, the open land's code, a foreign biome's code).
	 */
	private int plainCode(Holder<Biome> biome, int x, int z, Binding b) {
		int code = code(biome);
		VanillaForests.OpenLand land = openLand(biome);
		return land == null ? code : VanillaForests.columnCode(land,
				land == VanillaForests.OpenLand.MEADOW && VanillaForests.copse(b.copses(), x, z), code, standCode(biome));
	}

	/**
	 * Step DR4R round 1: the codes of the chunk's columns as the soil sees them: those of the columns without a site forest,
	 * and for a site column the code its host column has in the world of 1.0, so that the site forests move no soil top (the
	 * terrain of W1 stays that of 1.0; a site column has no mod soil of its own until the option W1S). Null when no column
	 * of the chunk holds a site forest ({@code h.codes()} then are the soil codes).
	 */
	private int @Nullable [] hostCodes(ChunkPos pos, ChunkHabitats h, Binding b) {
		int[] codes = h.codes();
		int[] out = null;
		BiomeManager zoom = null;
		BlockPos.MutableBlockPos at = new BlockPos.MutableBlockPos();
		for (int i = 0; i < 256; i++) {
			if (!VanillaForests.site(Habitat.biome(codes[i]))) {
				continue;
			}
			if (out == null) {
				out = codes.clone();
				zoom = new BiomeManager(b.resolvers().get(), BiomeManager.obfuscateSeed(b.seed()));
			}
			int x = pos.getMinBlockX() + (i >> 4);
			int z = pos.getMinBlockZ() + (i & 15);
			out[i] = plainCode(zoom.getBiome(at.set(x, h.top()[i], z)), x, z, b);
		}
		return out;
	}

	/** Step W1S: whether the world has the mod soils ({@link W1Options#modSoils}). */
	public boolean modSoils() {
		return source.options().modSoils();
	}

	/** Step W1S: the soil profile of a dry column of the code at (x, z) in this world (the census of the game test). */
	public int soilProfile(int code, int x, int z) {
		return binding().soil().soilProfile(code, x, z);
	}

	/**
	 * Step W1S: whether a block is vanilla loose ground the soil profile of the mod may replace: the grass block, dirt, coarse
	 * dirt, podzol, rooted dirt and mud (not sand, gravel, clay, snow, mycelium or moss, not the rock).
	 */
	public static boolean looseGround(BlockState state) {
		return state.is(Blocks.GRASS_BLOCK) || state.is(Blocks.DIRT) || state.is(Blocks.COARSE_DIRT) || state.is(Blocks.PODZOL)
				|| state.is(Blocks.ROOTED_DIRT) || state.is(Blocks.MUD);
	}

	/**
	 * Step W1S: the soil profiles of the mod in the dry columns of the chunk with a habitat code ({@link W1Soils#eligible};
	 * by the column's own code, so a site forest has its own soil) outside the structure pieces, whose top is vanilla loose
	 * ground ({@link #looseGround}): the blocks of the run of loose ground from the top, at most {@link W1Soils#MAX_DEPTH},
	 * become the blocks of {@link W1Soils#column}. Step W1S2: with the top of the soil blend ({@link #soilBlend}, rule Z10),
	 * in the same pass, so the soil of the chunk is done at the end of its TERRAIN from the seed and the columns alone.
	 */
	private void soilProfiles(ChunkAccess chunk, ChunkHabitats h, Binding b, BlockPos.MutableBlockPos at, boolean[] snowy) {
		ChunkPos pos = chunk.getPos();
		SurfaceBuilder soil = b.soil();
		int[] blend = soilBlend(pos, h, snowy, b);
		int minY = chunk.getMinY();
		long blocks = 0;
		int columns = 0;
		int blended = 0;
		for (int i = 0; i < 256; i++) {
			int code = h.codes()[i];
			if (!W1Soils.eligible(code) || snowy[i] || h.hasWater(i) || h.pieceDistance(i) <= 1) {
				continue;
			}
			int x = pos.getMinBlockX() + (i >> 4);
			int z = pos.getMinBlockZ() + (i & 15);
			int top = h.top()[i];
			int run = 0;
			while (run < W1Soils.MAX_DEPTH && top - run >= minY && looseGround(chunk.getBlockState(at.set(x, top - run, z)))) {
				run++;
			}
			if (run == 0) {
				continue;
			}
			BlockState under = top - run >= minY ? chunk.getBlockState(at.set(x, top - run, z)) : Blocks.BEDROCK.defaultBlockState();
			boolean supported = !under.isAir() && under.getFluidState().isEmpty();
			Material[] column = W1Soils.column(code, soil.soilProfile(code, x, z), run, supported);
			if (blend != null && W1Soils.blendTop(column, blend[i], run, supported)) {
				blended++;
			}
			for (int d = 0; d < run; d++) {
				if (column[d] == null) {
					continue;
				}
				BlockState state = MaterialStates.of(column[d]);
				at.set(x, top - d, z);
				if (chunk.getBlockState(at) != state) {
					chunk.setBlockState(at, state, 0);
					blocks++;
				}
			}
			columns++;
		}
		SOIL_PROFILES.add(columns);
		SOIL_PROFILE_BLOCKS.add(blocks);
		SOIL_BLENDED.add(blended);
	}

	/**
	 * Step W1S2: the soil blend of the chunk with the mod soils ({@link W1Soils#blend}; null when every column is skipped):
	 * the dry columns with a soil of the mod outside the structure pieces (and outside the snowy plains, {@code snowy}, when
	 * given), from the codes of {@link #blendCodes} in the chunk and its 8 neighbors. In W1S the blend ran before the
	 * decoration of the chunk and read the habitat codes its neighbors held; here no chunk is read, so the result is the
	 * same in any order of the chunks and in any world of the same seed. Public for the census of the game test.
	 */
	public int @Nullable [] soilBlend(ChunkPos pos, ChunkHabitats h) {
		return soilBlend(pos, h, null, binding());
	}

	private int @Nullable [] soilBlend(ChunkPos pos, ChunkHabitats h, boolean @Nullable [] snowy, Binding b) {
		boolean[] skip = new boolean[256];
		boolean any = false;
		for (int i = 0; i < 256; i++) {
			skip[i] = h.hasWater(i) || h.pieceDistance(i) <= 1 || !W1Soils.eligible(h.codes()[i]) || snowy != null && snowy[i];
			any |= !skip[i];
		}
		if (!any) {
			return null;
		}
		return W1Soils.blend(pos.x(), pos.z(), blendCodes(b), skip, localScale(), forestBlend(b.seed()), b.seed(), b.soil());
	}

	/**
	 * Step W1S2: the habitat code of a column as the soil blend sees it, computed, never read from a chunk: the code of the
	 * chunk habitats ({@link #habitats}: the biome of the zoom, the site forests, the open land, the copses) with the biome
	 * of the zoom read above the terrain ({@link #SURFACE_BIOME_Y}, where every surface biome has the same depth, as
	 * {@link #surfaceBiome}) instead of at the column's top, which only the chunk's own terrain gives. The codes differ from
	 * those of the habitats only where the vanilla biome changes with the height (the slopes and peaks); there the blend
	 * writes nothing, as it writes only where the column holds the own top of the blend. The memo of the quarts is the
	 * caller's (one chunk).
	 */
	private W1Soils.ColumnCodes blendCodes(Binding b) {
		BiomeResolver outside = b.resolvers().get();
		int qy = QuartPos.fromBlock(SURFACE_BIOME_Y);
		Long2ObjectOpenHashMap<Holder<Biome>> quarts = new Long2ObjectOpenHashMap<>();
		BiomeResolver surface = (qx, y, qz) -> {
			long key = (long) qx << 32 | qz & 0xFFFF_FFFFL;
			Holder<Biome> biome = quarts.get(key);
			if (biome == null) {
				biome = siteBiome(outside.getNoiseBiome(qx, qy, qz), qx, qz);
				quarts.put(key, biome);
			}
			return biome;
		};
		BiomeManager zoom = new BiomeManager(surface, BiomeManager.obfuscateSeed(b.seed()));
		BlockPos.MutableBlockPos at = new BlockPos.MutableBlockPos();
		return (x, z) -> {
			Holder<Biome> biome = zoom.getBiome(at.set(x, SURFACE_BIOME_Y, z));
			int code = code(biome);
			VanillaForests.OpenLand land = openLand(biome);
			return land == null ? code : VanillaForests.columnCode(land,
					land == VanillaForests.OpenLand.MEADOW && VanillaForests.copse(b.copses(), x, z), code, standCode(biome));
		};
	}

	/** The dry grass tops of the habitat biomes' columns become the top of the biome's soil. */
	private void soilTops(ChunkAccess chunk, ChunkHabitats h, SurfaceBuilder soil, BlockPos.MutableBlockPos at, Binding b) {
		ChunkPos pos = chunk.getPos();
		int[] hostCodes = hostCodes(pos, h, b);
		int[] codes = hostCodes == null ? h.codes() : hostCodes;
		for (int i = 0; i < 256; i++) {
			// Step DR4R: a site column takes the soil top of its host column (round 1: the site forests move no soil top), and
			// none where the host is no forest (a vanilla biome that keeps its top).
			if (h.blocked(i) || h.hasWater(i) || h.pieceDistance(i) <= 1 || !forest(codes[i])) {
				continue;
			}
			int x = pos.getMinBlockX() + (i >> 4);
			int z = pos.getMinBlockZ() + (i & 15);
			at.set(x, h.top()[i], z);
			if (!chunk.getBlockState(at).is(Blocks.GRASS_BLOCK)) {
				continue;
			}
			Material top = soil.soilTop(codes[i], x, z);
			if (top != Material.GRASS_BLOCK) {
				chunk.setBlockState(at, MaterialStates.of(top), 0);
				SOIL_TOPS.increment();
			}
		}
	}

	/**
	 * Soil ecotones (rule Z10) before the decoration of a chunk, as in a "Poland" world ({@link SoilBlend}): the top of
	 * each dry, unblocked column of a habitat biome within the belt of a border takes the soil of the other side, where the
	 * world still holds the top of its own soil.
	 */
	public void blendSoil(WorldGenLevel level, ChunkAccess chunk) {
		ChunkHabitats habitats = chunk.getAttached(ModFeatures.CHUNK_HABITATS);
		Binding b = binding;
		if (habitats == null || b == null) {
			return;
		}
		if (modSoils()) {
			// Step W1S2: with the mod soils the blend is part of the soil profile at the end of TERRAIN (soilProfiles).
			return;
		}
		// Step DR4R round 1: the soil sees a site column as its host column of the world of 1.0 (hostCodes), in the chunk and
		// around it, so that no soil of a site forest (it has none) is taken across a border.
		ChunkPos here = chunk.getPos();
		int[][] soilCodes = new int[9][];
		int[] ownCodes = habitats.codes();
		boolean sites = false;
		for (int dx = -1; dx <= 1; dx++) {
			for (int dz = -1; dz <= 1; dz++) {
				ChunkHabitats h = dx == 0 && dz == 0 ? habitats
						: level.getChunk(here.x() + dx, here.z() + dz).getAttached(ModFeatures.CHUNK_HABITATS);
				int[] codes = h == null ? null : hostCodes(h == habitats ? here : new ChunkPos(here.x() + dx, here.z() + dz), h, b);
				if (codes != null) {
					sites = true;
				}
				soilCodes[(dx + 1) * 3 + dz + 1] = codes != null ? codes : h == null ? null : h.codes();
			}
		}
		int[] ownSoil = soilCodes[4];
		boolean[] skip = new boolean[256];
		boolean any = false;
		for (int i = 0; i < 256; i++) {
			skip[i] = habitats.hasWater(i) || habitats.pieceDistance(i) <= 1 || habitats.blocked(i)
					|| ownSoil != ownCodes && !forest(ownSoil[i]);
			any |= !skip[i];
		}
		if (!any) {
			return;
		}
		Ecotone.Region region = sites ? Ecotone.Region.of(here.x(), here.z(), soilCodes, localScale()).withBlend(forestBlend(level.getSeed()))
				: ChunkEcotones.of(level, chunk, habitats, localScale(), forestBlend(level.getSeed())).region();
		int[] tops = SoilBlend.tops(region, level.getSeed(), b.soil(), skip);
		ChunkPos pos = chunk.getPos();
		BlockPos.MutableBlockPos at = new BlockPos.MutableBlockPos();
		Material[] materials = Material.values();
		for (int i = 0; i < 256; i++) {
			if (tops[i] == SoilBlend.KEEP) {
				continue;
			}
			at.set(pos.getMinBlockX() + (i >> 4), habitats.top()[i], pos.getMinBlockZ() + (i & 15));
			if (chunk.getBlockState(at) == MaterialStates.of(materials[tops[i] >> 8])) {
				chunk.setBlockState(at, MaterialStates.of(materials[tops[i] & 0xFF]), 0);
				SOIL_BLENDED.increment();
			}
		}
	}

	/** The vanilla biomes this world replaces, by path (for the commands). */
	public List<String> replacedPaths() {
		return List.copyOf(VanillaForests.REPLACEMENTS.keySet());
	}
}
