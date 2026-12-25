package pl.polishforests.client;

import com.mojang.serialization.Codec;
import com.mojang.serialization.MapCodec;
import com.mojang.serialization.codecs.RecordCodecBuilder;
import java.util.ArrayList;
import java.util.List;
import java.util.Objects;
import java.util.function.Predicate;
import net.fabricmc.fabric.api.client.model.loading.v1.CustomUnbakedBlockStateModel;
import net.fabricmc.fabric.api.client.renderer.v1.mesh.QuadEmitter;
import net.fabricmc.fabric.api.util.TriState;
import net.minecraft.client.Minecraft;
import net.minecraft.client.model.geom.builders.UVPair;
import net.minecraft.client.multiplayer.ClientLevel;
import net.minecraft.client.renderer.block.BlockAndTintGetter;
import net.minecraft.client.renderer.block.dispatch.BlockStateModel;
import net.minecraft.client.renderer.block.dispatch.BlockStateModelPart;
import net.minecraft.client.renderer.texture.TextureAtlasSprite;
import net.minecraft.client.resources.model.ModelBaker;
import net.minecraft.client.resources.model.SimpleModelWrapper;
import net.minecraft.client.resources.model.geometry.BakedQuad;
import net.minecraft.client.resources.model.geometry.QuadCollection;
import net.minecraft.client.resources.model.sprite.Material;
import net.minecraft.core.BlockPos;
import net.minecraft.core.Direction;
import net.minecraft.resources.Identifier;
import net.minecraft.util.RandomSource;
import net.minecraft.world.level.EmptyBlockGetter;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.state.BlockState;
import org.joml.Vector3f;
import org.jspecify.annotations.Nullable;
import pl.polishforests.PolishForests;
import pl.polishforests.block.FloorCulling;
import pl.polishforests.block.ModBlocks;
import pl.polishforests.block.TrunkBlock;
import pl.polishforests.block.TrunkJoints;
import pl.polishforests.block.TrunkMesh;

/**
 * The model of the thin trunks, the stripped ones, the underground root and the root flares (decision I.50 of docs/00): the
 * faces of {@link TrunkMesh} for the block with its neighbors ({@link TrunkJoints}), read when its section is meshed. The
 * outline and the collision are made of the same boxes, so what one sees is what the crosshair hits. Before it each state had
 * a static model that reached half a block into the parent and lay inside the parent's own.
 *
 * <p>The block state files (made by the data generation) name this model by its type {@link #TYPE} for all states of a block:
 * {@code bark}, the variants of the bark (one is drawn by the position, as vanilla draws the variants of a model),
 * {@code thick_bark}, those from {@link #THICK_FROM} px of radius if they differ, and {@code end}, the rings.
 *
 * <p>No ambient occlusion (a trunk is no full block, its corners would take the shade of blocks it does not touch), as in
 * the static models before. An underground root no camera can see draws nothing (step O2, {@link FloorCulling#hiddenRoot}).
 */
public final class TrunkModel implements BlockStateModel {
	/** The type of this model in the block state files. */
	public static final Identifier TYPE = PolishForests.id("trunk");
	/** Radius (px) or stage from which a trunk with thick barks wears them (step DR2, the aspen). */
	public static final int THICK_FROM = 4;

	/** Entries of the mesh table (a power of 2). */
	private static final int CACHE_SIZE = 1 << 12;
	private static final Mesh[] CACHE = new Mesh[CACHE_SIZE];

	/** The faces of a key of {@link TrunkJoints}. */
	private record Mesh(long key, List<TrunkMesh.Quad> quads) {
	}

	private final BlockState state;
	private final List<Material.Baked> bark;
	private final List<Material.Baked> thickBark;
	private final Material.Baked end;
	private final boolean root;
	private final @BakedQuad.MaterialFlags int flags;
	/** The parts without neighbors by the variant of the bark, built when a renderer without the Fabric API asks for them. */
	private final BlockStateModelPart[] parts;

	private TrunkModel(BlockState state, List<Material.Baked> bark, List<Material.Baked> thickBark, Material.Baked end) {
		this.state = state;
		this.bark = bark;
		this.thickBark = thickBark;
		this.end = end;
		this.root = state.getBlock() == ModBlocks.treeRoot();
		int f = flags(end);
		for (Material.Baked m : bark) {
			f |= flags(m);
		}
		for (Material.Baked m : thickBark) {
			f |= flags(m);
		}
		this.flags = f;
		this.parts = new BlockStateModelPart[Math.max(bark.size(), thickBark.size())];
	}

	private static int flags(Material.Baked m) {
		return (m.forceTranslucent() || m.sprite().transparency().hasTranslucent() ? BakedQuad.FLAG_TRANSLUCENT : 0)
				| (m.sprite().contents().isAnimated() ? BakedQuad.FLAG_ANIMATED : 0);
	}

	@Override
	public void emitQuads(QuadEmitter emitter, BlockAndTintGetter level, BlockPos pos, BlockState s, RandomSource random,
			Predicate<@Nullable Direction> cullTest) {
		if (root && hidden(level, pos)) {
			return;
		}
		int variant = variant(random);
		for (TrunkMesh.Quad q : quads(key(level, pos))) {
			if (q.cull() != null && cullTest.test(q.cull())) {
				continue;
			}
			Material.Baked material = material(q.bark(), variant);
			TextureAtlasSprite sprite = material.sprite();
			float[] xyz = q.xyz();
			float[] uv = q.uv();
			for (int i = 0; i < 4; i++) {
				emitter.pos(i, xyz[3 * i] / 16, xyz[3 * i + 1] / 16, xyz[3 * i + 2] / 16);
				emitter.uv(i, sprite.getU(uv[2 * i] / 16), sprite.getV(uv[2 * i + 1] / 16));
			}
			emitter.nominalFace(q.face()).cullFace(q.cull()).ambientOcclusion(TriState.FALSE).postMaterialBake(material);
			emitter.emit();
		}
	}

	/**
	 * What the block is joined with. The cracks of a block being broken are drawn without a world (Fabric's renderer passes an
	 * empty one), so that they lie on the drawn block its neighbors are then read from the client's world.
	 */
	private long key(BlockAndTintGetter level, BlockPos pos) {
		if (level == BlockAndTintGetter.EMPTY) {
			ClientLevel world = Minecraft.getInstance().level;
			return world != null && world.getBlockState(pos) == state ? TrunkJoints.key(state, world, pos) : alone();
		}
		return TrunkJoints.key(state, level, pos);
	}

	/** The key of the block without neighbors: with an end towards its parent. */
	private long alone() {
		return TrunkJoints.key(state, EmptyBlockGetter.INSTANCE, BlockPos.ZERO);
	}

	private static List<TrunkMesh.Quad> quads(long key) {
		int i = (int) (key * 0x9E3779B97F4A7C15L >>> 64 - Integer.numberOfTrailingZeros(CACHE_SIZE));
		Mesh m = CACHE[i];
		if (m == null || m.key != key) {
			// A pure function of the key, so a racing mesh thread builds the same.
			m = new Mesh(key, TrunkMesh.quads(key));
			CACHE[i] = m;
		}
		return m.quads;
	}

	/** The variant of the bark, drawn as vanilla draws the variants of a model. */
	private int variant(RandomSource random) {
		int n = barks(state.getValue(TrunkBlock.RADIUS)).size();
		return n == 1 ? 0 : random.nextInt(n);
	}

	private List<Material.Baked> barks(int radius) {
		return radius >= THICK_FROM && !thickBark.isEmpty() ? thickBark : bark;
	}

	private Material.Baked material(int radius, int variant) {
		if (radius == 0) {
			return end;
		}
		List<Material.Baked> barks = barks(radius);
		return barks.get(variant % barks.size());
	}

	/** The geometry depends on the neighbors, so a renderer must not keep it by the state. */
	@Override
	public @Nullable Object createGeometryKey(BlockAndTintGetter level, BlockPos pos, BlockState s, RandomSource random) {
		return null;
	}

	/** The block without neighbors, for renderers that ask for the parts of the state alone. */
	@Override
	public void collectParts(RandomSource random, List<BlockStateModelPart> output) {
		int variant = variant(random);
		BlockStateModelPart part = parts[variant];
		if (part == null) {
			QuadCollection.Builder quads = new QuadCollection.Builder();
			for (TrunkMesh.Quad q : TrunkMesh.quads(alone())) {
				BakedQuad baked = baked(q, material(q.bark(), variant));
				if (q.cull() == null) {
					quads.addUnculledFace(baked);
				} else {
					quads.addCulledFace(q.cull(), baked);
				}
			}
			part = new SimpleModelWrapper(quads.build(), false, particleMaterial());
			parts[variant] = part;
		}
		output.add(part);
	}

	private static BakedQuad baked(TrunkMesh.Quad q, Material.Baked material) {
		TextureAtlasSprite sprite = material.sprite();
		Vector3f[] p = new Vector3f[4];
		long[] uv = new long[4];
		for (int i = 0; i < 4; i++) {
			p[i] = new Vector3f(q.xyz()[3 * i] / 16, q.xyz()[3 * i + 1] / 16, q.xyz()[3 * i + 2] / 16);
			uv[i] = UVPair.pack(sprite.getU(q.uv()[2 * i] / 16), sprite.getV(q.uv()[2 * i + 1] / 16));
		}
		return new BakedQuad(p[0], p[1], p[2], p[3], uv[0], uv[1], uv[2], uv[3], q.face(), BakedQuad.MaterialInfo.of(material,
				material.forceTranslucent() ? com.mojang.blaze3d.platform.Transparency.TRANSLUCENT : sprite.transparency(), -1, null, 0));
	}

	@Override
	public Material.Baked particleMaterial() {
		return barks(state.getValue(TrunkBlock.RADIUS)).get(0);
	}

	@Override
	public @BakedQuad.MaterialFlags int materialFlags() {
		return flags;
	}

	/** Whether the root block at pos is hidden from every camera ({@link FloorCulling#hiddenRoot}). */
	private static boolean hidden(BlockAndTintGetter level, BlockPos pos) {
		if (level == BlockAndTintGetter.EMPTY) {
			return false;
		}
		BlockPos.MutableBlockPos at = new BlockPos.MutableBlockPos();
		return FloorCulling.hiddenRoot((dx, dy, dz) -> {
			BlockState n = level.getBlockState(at.setWithOffset(pos, dx, dy, dz));
			if (n.getBlock() == ModBlocks.treeRoot()) {
				return FloorCulling.Neighbor.ROOT;
			}
			return n.isSolidRender() ? FloorCulling.Neighbor.SOLID : FloorCulling.Neighbor.OPEN;
		});
	}

	/** Makes the type known, before any block state file is read. */
	static void register() {
		CustomUnbakedBlockStateModel.register(TYPE, Unbaked.CODEC);
	}

	/** The model in a block state file: the textures of the bark and of the rings. */
	public record Unbaked(List<Identifier> bark, List<Identifier> thickBark, Identifier end) implements CustomUnbakedBlockStateModel {
		static final MapCodec<Unbaked> CODEC = RecordCodecBuilder.<Unbaked>mapCodec(i -> i.group(
				Identifier.CODEC.listOf().fieldOf("bark").forGetter(Unbaked::bark),
				Identifier.CODEC.listOf().optionalFieldOf("thick_bark", List.of()).forGetter(Unbaked::thickBark),
				Identifier.CODEC.fieldOf("end").forGetter(Unbaked::end)).apply(i, Unbaked::new));

		public Unbaked {
			if (bark.isEmpty()) {
				throw new IllegalArgumentException("a trunk without bark");
			}
		}

		@Override
		public MapCodec<Unbaked> codec() {
			return CODEC;
		}

		@Override
		public void resolveDependencies(Resolver resolver) {
			// Textures only, no other model.
		}

		@Override
		public BlockStateModel bake(ModelBaker baker) {
			throw new UnsupportedOperationException("a trunk model is made for a state (asRoot)");
		}

		@Override
		public BlockStateModel.UnbakedRoot asRoot() {
			return new Root(this);
		}
	}

	/** The model for the states of a block. */
	private record Root(Unbaked model) implements BlockStateModel.UnbakedRoot {
		/** The states that look alike: those of a block but for the water (a flare has the textures of its trunk, not its shape). */
		private record Look(Root root, Block block, int radius, Direction parent) {
		}

		@Override
		public void resolveDependencies(Resolver resolver) {
			model.resolveDependencies(resolver);
		}

		@Override
		public BlockStateModel bake(BlockState state, ModelBaker baker) {
			List<Material.Baked> bark = new ArrayList<>();
			for (Identifier id : model.bark) {
				bark.add(texture(baker, id));
			}
			List<Material.Baked> thick = new ArrayList<>();
			for (Identifier id : model.thickBark) {
				thick.add(texture(baker, id));
			}
			return new TrunkModel(state, List.copyOf(bark), List.copyOf(thick), texture(baker, model.end));
		}

		private static Material.Baked texture(ModelBaker baker, Identifier id) {
			return baker.materials().get(new Material(id), () -> TYPE.toString());
		}

		@Override
		public Object visualEqualityGroup(BlockState state) {
			return new Look(this, state.getBlock(), state.getValue(TrunkBlock.RADIUS), state.getValue(TrunkBlock.PARENT));
		}
	}
}
