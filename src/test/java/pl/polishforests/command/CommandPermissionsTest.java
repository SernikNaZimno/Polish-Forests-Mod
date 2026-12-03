package pl.polishforests.command;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertNotNull;

import com.mojang.brigadier.CommandDispatcher;
import com.mojang.brigadier.tree.CommandNode;
import java.util.Map;
import java.util.TreeMap;
import net.minecraft.commands.CommandSourceStack;
import net.minecraft.commands.Commands;
import net.minecraft.server.permissions.LevelBasedPermissionSet;
import net.minecraft.server.permissions.PermissionSet;
import org.junit.jupiter.api.BeforeAll;
import org.junit.jupiter.api.Test;
import pl.polishforests.block.GameRegistries;

/**
 * Step HG1 of docs/06-wersja-1-0.md (U-3, V1-d4): which subcommands of {@code /polishforests} a player without
 * operator rights may use. {@code list} and {@code here} are open to everyone; {@code find}, {@code elevation},
 * {@code highest} and {@code fauna} (a count of the entities within 256 blocks) need the game master level.
 */
class CommandPermissionsTest {
	@BeforeAll
	static void bootstrap() {
		GameRegistries.bootstrap();
	}

	@Test
	void onlyListAndHereAreOpenToEveryPlayer() {
		CommandDispatcher<CommandSourceStack> dispatcher = new CommandDispatcher<>();
		PolishForestsCommands.register(dispatcher);
		CommandNode<CommandSourceStack> root = dispatcher.getRoot().getChild("polishforests");
		assertNotNull(root);
		Map<String, Boolean> player = usable(root, PermissionSet.NO_PERMISSIONS);
		Map<String, Boolean> expected = new TreeMap<>(Map.of("list", true, "here", true, "find", false, "elevation", false,
				"highest", false, "fauna", false));
		assertEquals(expected, player, "subcommands usable without operator rights");
		Map<String, Boolean> gameMaster = usable(root, LevelBasedPermissionSet.GAMEMASTER);
		expected.replaceAll((k, v) -> true);
		assertEquals(expected, gameMaster, "subcommands usable by a game master");
	}

	private static Map<String, Boolean> usable(CommandNode<CommandSourceStack> root, PermissionSet permissions) {
		CommandSourceStack source = Commands.createCompilationContext(permissions);
		Map<String, Boolean> result = new TreeMap<>();
		for (CommandNode<CommandSourceStack> child : root.getChildren()) {
			result.put(child.getName(), child.canUse(source));
		}
		return result;
	}
}
