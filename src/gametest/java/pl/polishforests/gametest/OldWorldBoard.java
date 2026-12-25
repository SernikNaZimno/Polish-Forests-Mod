package pl.polishforests.gametest;

import java.util.ArrayList;
import java.util.Comparator;
import java.util.List;
import java.util.Locale;
import java.util.TreeMap;
import java.util.Map;
import net.minecraft.core.BlockPos;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.network.chat.Component;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.world.Container;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.EntitySpawnReason;
import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.Mob;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.level.ChunkPos;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.Blocks;
import net.minecraft.world.level.block.entity.BlockEntity;
import net.minecraft.world.level.block.entity.SignBlockEntity;
import net.minecraft.world.level.block.entity.SignTextSlot;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.block.state.properties.BlockStateProperties;
import net.minecraft.world.level.block.state.properties.Property;
import net.minecraft.world.level.levelgen.Heightmap;
import pl.polishforests.PolishForests;

/**
 * What {@link OldWorldClientGameTest} puts into a world of the older version, in three layers high above the trees of the
 * area: every block of the mod in its default state and in one other state (the one that differs in the most properties),
 * without block updates, so nothing falls, breaks or connects; chests with every item of the mod; and one entity of every
 * type of the mod, the animals without AI and persistent. Signs carry a text, shelves and chest boats hold items.
 */
final class OldWorldBoard {
	/** Into the world and to the client, but no neighbor or shape updates, no drops and no reaction of the block itself. */
	private static final int QUIET = Block.UPDATE_CLIENTS | Block.UPDATE_KNOWN_SHAPE | Block.UPDATE_SUPPRESS_DROPS
			| Block.UPDATE_SKIP_BLOCK_ENTITY_SIDEEFFECTS | Block.UPDATE_SKIP_ON_PLACE;
	private static final int CHEST_SLOTS = 27;
	private static final int LAYER = 6;

	/** The lowest layer, the place of the player above the board and every block placed. */
	final int bottom;
	private final Map<BlockPos, BlockState> placed = new TreeMap<>();
	private final StringBuilder text = new StringBuilder();
	private final int x0;
	private final int z0;

	private OldWorldBoard(ServerLevel level, ChunkPos center) {
		this.x0 = center.getMinBlockX() - OldWorldManifest.RADIUS * 16 + 2;
		this.z0 = center.getMinBlockZ() - OldWorldManifest.RADIUS * 16 + 2;
		int top = level.getMinY();
		for (int x = 0; x < width(); x++) {
			for (int z = 0; z < width(); z++) {
				top = Math.max(top, level.getHeight(Heightmap.Types.WORLD_SURFACE, x0 + x, z0 + z));
			}
		}
		this.bottom = top + LAYER;
		if (viewY() + 2 > level.getMaxY()) {
			throw new AssertionError("No room for the board above " + top);
		}
	}

	private static int width() {
		return (2 * OldWorldManifest.RADIUS + 1) * 16 - 4;
	}

	int viewY() {
		return bottom + 4 * LAYER;
	}

	static OldWorldBoard build(ServerLevel level, ChunkPos center) {
		OldWorldBoard board = new OldWorldBoard(level, center);
		board.blocks(level);
		board.chests(level);
		board.entities(level);
		return board;
	}

	private static <T> List<Map.Entry<String, T>> ofTheMod(net.minecraft.core.Registry<T> registry) {
		return registry.entrySet().stream().filter(e -> e.getKey().identifier().getNamespace().equals(PolishForests.MOD_ID))
				.map(e -> Map.entry(e.getKey().identifier().toString(), e.getValue()))
				.sorted(Comparator.comparing(Map.Entry<String, T>::getKey)).toList();
	}

	/** The n-th cell of a layer, {@code step} blocks apart. */
	private BlockPos cell(int n, int layer, int step) {
		int row = width() / step;
		if (n >= row * row) {
			throw new AssertionError("The board is too small for " + (n + 1) + " cells");
		}
		return new BlockPos(x0 + n % row * step, bottom + layer * LAYER, z0 + n / row * step);
	}

	private void set(ServerLevel level, BlockPos pos, BlockState state) {
		level.setBlock(pos, state, QUIET);
		if (level.getBlockState(pos) != state) {
			throw new AssertionError("Cannot place " + state + " at " + pos.toShortString() + ", there is " + level.getBlockState(pos));
		}
		placed.put(pos, state);
	}

	private void blocks(ServerLevel level) {
		List<Map.Entry<String, Block>> blocks = ofTheMod(BuiltInRegistries.BLOCK);
		List<Item> items = items();
		int n = 0;
		int others = 0;
		int holders = 0;
		for (Map.Entry<String, Block> e : blocks) {
			BlockState first = e.getValue().defaultBlockState();
			BlockState second = other(e.getValue());
			others += second != first ? 1 : 0;
			for (BlockState state : second == first ? List.of(first) : List.of(first, second)) {
				BlockPos pos = cell(n++, 0, 2);
				set(level, pos, state);
				holders += fill(level.getBlockEntity(pos), e.getKey(), items, n) ? 1 : 0;
			}
		}
		text.append(String.format(Locale.ROOT, "board: %d blocks of the mod, %d also in another state, %d signs and shelves filled", blocks.size(),
				others, holders));
	}

	/** Another state than the default, different in as many properties as it can; never waterlogged (no flowing water). */
	private static BlockState other(Block block) {
		BlockState first = block.defaultBlockState();
		BlockState best = first;
		int most = 0;
		for (BlockState s : block.getStateDefinition().getPossibleStates()) {
			if (s.hasProperty(BlockStateProperties.WATERLOGGED) && s.getValue(BlockStateProperties.WATERLOGGED)) {
				continue;
			}
			int n = 0;
			for (Property<?> p : s.getProperties()) {
				n += s.getValue(p).equals(first.getValue(p)) ? 0 : 1;
			}
			if (n > most) {
				best = s;
				most = n;
			}
		}
		return best;
	}

	private static boolean fill(BlockEntity entity, String name, List<Item> items, int n) {
		if (entity instanceof SignBlockEntity sign) {
			sign.setText(sign.getText(SignTextSlot.FRONT).asMutable().setLine(0, Component.literal("R-13"))
					.setLine(1, Component.literal(name.substring(name.indexOf(':') + 1))).asImmutable(), SignTextSlot.FRONT);
			sign.setChanged();
			return true;
		}
		if (entity instanceof Container container) {
			for (int slot = 0; slot < container.getContainerSize(); slot++) {
				container.setItem(slot, new ItemStack(items.get((n + slot) % items.size())));
			}
			entity.setChanged();
			return true;
		}
		return false;
	}

	private static List<Item> items() {
		return ofTheMod(BuiltInRegistries.ITEM).stream().map(Map.Entry::getValue).toList();
	}

	private void chests(ServerLevel level) {
		List<Item> items = items();
		int chests = 0;
		for (int from = 0; from < items.size(); from += CHEST_SLOTS) {
			BlockPos pos = cell(chests++, 1, 2);
			set(level, pos, Blocks.CHEST.defaultBlockState());
			Container chest = (Container) level.getBlockEntity(pos);
			for (int slot = 0; slot < CHEST_SLOTS && from + slot < items.size(); slot++) {
				Item item = items.get(from + slot);
				chest.setItem(slot, new ItemStack(item, 1 + (from + slot) % item.getDefaultMaxStackSize()));
			}
			chest.setChanged();
		}
		text.append(String.format(Locale.ROOT, "; %d chests with %d items of the mod", chests, items.size()));
	}

	private void entities(ServerLevel level) {
		List<Map.Entry<String, EntityType<?>>> types = ofTheMod(BuiltInRegistries.ENTITY_TYPE);
		List<Item> items = items();
		int n = 0;
		int animals = 0;
		for (Map.Entry<String, EntityType<?>> e : types) {
			BlockPos floor = platform(level, n++);
			Entity entity = e.getValue().create(level, EntitySpawnReason.COMMAND);
			if (entity == null) {
				throw new AssertionError("Cannot create " + e.getKey());
			}
			entity.snapTo(floor.getX() + 0.5, floor.getY() + 1, floor.getZ() + 0.5, 90, 0);
			if (entity instanceof Mob mob) {
				mob.finalizeSpawn(level, level.getCurrentDifficultyAt(floor), EntitySpawnReason.COMMAND, null);
				mob.setNoAi(true);
				mob.setPersistenceRequired();
				mob.setCustomName(Component.literal("R-13 " + e.getKey()));
				animals++;
			} else {
				entity.setNoGravity(true);
			}
			if (entity instanceof Container container) {
				container.setItem(0, new ItemStack(items.get(n % items.size()), 3));
			}
			if (!level.addFreshEntity(entity)) {
				throw new AssertionError("Cannot add " + e.getKey());
			}
		}
		// The frog variant of the mod is an entry of a data pack registry, saved with the vanilla frog.
		BlockPos floor = platform(level, n);
		level.getServer().getCommands().performPrefixedCommand(level.getServer().createCommandSourceStack().withSuppressedOutput(),
				String.format(Locale.ROOT, "summon minecraft:frog %d.5 %d %d.5 {NoAI:1b,PersistenceRequired:1b,variant:\"polishforests:common_frog\"}",
						floor.getX(), floor.getY() + 1, floor.getZ()));
		text.append(String.format(Locale.ROOT, "; %d entity types of the mod (%d animals) and a common frog", types.size(), animals));
	}

	private BlockPos platform(ServerLevel level, int n) {
		BlockPos corner = cell(n, 2, 6);
		for (BlockPos p : BlockPos.betweenClosed(corner, corner.offset(2, 0, 2))) {
			set(level, p.immutable(), Blocks.SMOOTH_STONE.defaultBlockState());
		}
		return corner.offset(1, 0, 1);
	}

	/** Every block of the board that is no longer as placed. */
	List<String> changed(ServerLevel level) {
		List<String> out = new ArrayList<>();
		placed.forEach((pos, state) -> {
			BlockState now = level.getBlockState(pos);
			if (now != state) {
				out.add(pos.toShortString() + ": " + state + " -> " + now);
			}
		});
		return out;
	}

	@Override
	public String toString() {
		return text + ", layers from Y " + bottom + ", " + placed.size() + " blocks in all";
	}
}
