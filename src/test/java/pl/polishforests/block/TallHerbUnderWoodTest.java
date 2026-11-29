package pl.polishforests.block;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertSame;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.lang.reflect.Field;
import java.lang.reflect.Proxy;
import java.util.HashMap;
import java.util.HashSet;
import java.util.Map;
import java.util.Set;
import net.minecraft.core.BlockPos;
import net.minecraft.core.Direction;
import net.minecraft.core.Holder;
import net.minecraft.tags.BlockTags;
import net.minecraft.tags.TagKey;
import net.minecraft.util.RandomSource;
import net.minecraft.world.level.LevelReader;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.Blocks;
import net.minecraft.world.level.block.DoublePlantBlock;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.block.state.properties.DoubleBlockHalf;
import org.junit.jupiter.api.AfterAll;
import org.junit.jupiter.api.BeforeAll;
import org.junit.jupiter.api.Test;

/**
 * Step PD1 (B3-5 (b), docs/00 G.79; C3-c): a tall nettle or iris of step C3 under leaves or a log is one block. The
 * lower half turns into the one-block form when wood takes the place of its upper half ({@code updateShape}); the other
 * shape updates stay those of vanilla's double plant. Unit tests run without data packs, so the three tags the turn reads
 * (leaves, logs, the ground of vegetation) are bound here to one vanilla block each for the test and unbound after it.
 */
class TallHerbUnderWoodTest {
	private static final Map<Holder.Reference<Block>, Set<TagKey<Block>>> SAVED = new HashMap<>();
	private static final BlockPos POS = new BlockPos(0, 64, 0);

	@BeforeAll
	static void registries() throws ReflectiveOperationException {
		GameRegistries.bootstrap();
		bind(Blocks.OAK_LEAVES, BlockTags.LEAVES);
		bind(Blocks.OAK_LOG, BlockTags.LOGS);
		bind(Blocks.GRASS_BLOCK, BlockTags.SUPPORTS_VEGETATION);
	}

	@AfterAll
	static void unbind() throws ReflectiveOperationException {
		for (Map.Entry<Holder.Reference<Block>, Set<TagKey<Block>>> e : SAVED.entrySet()) {
			tags().set(e.getKey(), e.getValue());
		}
		SAVED.clear();
	}

	private static Field tags() throws NoSuchFieldException {
		Field f = Holder.Reference.class.getDeclaredField("tags");
		f.setAccessible(true);
		return f;
	}

	@SuppressWarnings("unchecked")
	private static void bind(Block block, TagKey<Block> tag) throws ReflectiveOperationException {
		Holder.Reference<Block> holder = block.builtInRegistryHolder();
		Set<TagKey<Block>> old = (Set<TagKey<Block>>) tags().get(holder);
		SAVED.putIfAbsent(holder, old);
		Set<TagKey<Block>> now = new HashSet<>(old == null ? Set.of() : old);
		now.add(tag);
		tags().set(holder, Set.copyOf(now));
	}

	/** A level of air with {@code ground} under {@link #POS} (only {@code getBlockState} is answered). */
	private static LevelReader level(BlockState ground) {
		return (LevelReader) Proxy.newProxyInstance(LevelReader.class.getClassLoader(), new Class<?>[] {LevelReader.class},
				(proxy, method, args) -> {
					if (method.getName().equals("getBlockState") && args.length == 1 && args[0] instanceof BlockPos p) {
						return p.equals(POS.below()) ? ground : Blocks.AIR.defaultBlockState();
					}
					throw new UnsupportedOperationException(method.getName());
				});
	}

	private static BlockState update(BlockState state, LevelReader level, Direction direction, BlockState neighbor) {
		return state.updateShape(level, null, POS, direction, POS.relative(direction), neighbor, RandomSource.create(1));
	}

	@Test
	void theTallHerbsHaveTheirOneBlockForms() {
		assertEquals(GroundPlant.NETTLE, GroundPlant.TALL_NETTLE.oneBlockForm());
		assertEquals(GroundPlant.YELLOW_IRIS, GroundPlant.TALL_YELLOW_IRIS.oneBlockForm());
		for (GroundPlant g : GroundPlant.values()) {
			if (g.kind() == GroundPlant.Kind.TALL_HERB) {
				assertEquals(GroundPlant.Kind.HERB, g.oneBlockForm().kind(), g.name());
				assertEquals(g.phases(), g.oneBlockForm(), g.name());
			} else {
				assertSame(g, g.oneBlockForm(), g.name());
			}
		}
		SeasonalTallHerbBlock nettle = (SeasonalTallHerbBlock) ModBlocks.ground(GroundPlant.TALL_NETTLE);
		assertSame(ModBlocks.ground(GroundPlant.NETTLE).defaultBlockState(), nettle.oneBlock());
	}

	@Test
	void woodIsLeavesOrALog() {
		assertTrue(SeasonalTallHerbBlock.woodOver(Blocks.OAK_LEAVES.defaultBlockState()));
		assertTrue(SeasonalTallHerbBlock.woodOver(Blocks.OAK_LOG.defaultBlockState()));
		assertFalse(SeasonalTallHerbBlock.woodOver(Blocks.AIR.defaultBlockState()));
		assertFalse(SeasonalTallHerbBlock.woodOver(Blocks.STONE.defaultBlockState()));
		assertFalse(SeasonalTallHerbBlock.woodOver(Blocks.VINE.defaultBlockState()));
	}

	@Test
	void theLowerHalfTurnsIntoTheOneBlockFormUnderWood() {
		LevelReader grass = level(Blocks.GRASS_BLOCK.defaultBlockState());
		for (GroundPlant g : new GroundPlant[] {GroundPlant.TALL_NETTLE, GroundPlant.TALL_YELLOW_IRIS}) {
			SeasonalTallHerbBlock block = (SeasonalTallHerbBlock) ModBlocks.ground(g);
			BlockState lower = block.defaultBlockState().setValue(DoublePlantBlock.HALF, DoubleBlockHalf.LOWER);
			BlockState upper = lower.setValue(DoublePlantBlock.HALF, DoubleBlockHalf.UPPER);
			BlockState one = ModBlocks.ground(g.oneBlockForm()).defaultBlockState();
			// Leaves of a crown or a log in the place of the upper half: the one-block form, no half left alone.
			assertSame(one, update(lower, grass, Direction.UP, Blocks.OAK_LEAVES.defaultBlockState()), g.name());
			assertSame(one, update(lower, grass, Direction.UP, Blocks.OAK_LOG.defaultBlockState()), g.name());
			// The one-block form stands where the tall one stood.
			assertTrue(one.canSurvive(grass, POS), g.name());
			// With its upper half the herb stays; air (the upper half broken) removes it as in vanilla.
			assertSame(lower, update(lower, grass, Direction.UP, upper), g.name());
			assertTrue(update(lower, grass, Direction.UP, Blocks.AIR.defaultBlockState()).isAir(), g.name());
			// Anything else in the place of the upper half (stone) is not wood: as in vanilla, the lower half goes.
			assertTrue(update(lower, grass, Direction.UP, Blocks.STONE.defaultBlockState()).isAir(), g.name());
			// Wood beside it changes nothing.
			assertSame(lower, update(lower, grass, Direction.NORTH, Blocks.OAK_LEAVES.defaultBlockState()), g.name());
			// Where the one-block form cannot stand either (no ground of vegetation below), wood leaves air.
			LevelReader stone = level(Blocks.STONE.defaultBlockState());
			assertTrue(update(lower, stone, Direction.UP, Blocks.OAK_LEAVES.defaultBlockState()).isAir(), g.name());
		}
	}
}
