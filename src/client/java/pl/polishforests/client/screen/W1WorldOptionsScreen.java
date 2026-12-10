package pl.polishforests.client.screen;

import java.util.function.Consumer;
import net.minecraft.client.gui.components.Button;
import net.minecraft.client.gui.components.CycleButton;
import net.minecraft.client.gui.components.Tooltip;
import net.minecraft.client.gui.layouts.HeaderAndFooterLayout;
import net.minecraft.client.gui.layouts.LinearLayout;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.network.chat.CommonComponents;
import net.minecraft.network.chat.Component;
import pl.polishforests.worldgen.vanilla.W1Options;

/**
 * World generation options screen of the world type "Default + Polish Forests" (step W1S): one switch, the mod soils
 * ({@link W1Options#modSoils}); the explanation lives in its tooltip, as on the options screen of "Poland".
 */
public final class W1WorldOptionsScreen extends Screen {
	private static final int WIDGET_WIDTH = 310;

	private final Screen parent;
	private final Consumer<W1Options> apply;
	private final HeaderAndFooterLayout layout = new HeaderAndFooterLayout(this);
	private W1Options options;

	public W1WorldOptionsScreen(Screen parent, W1Options current, Consumer<W1Options> apply) {
		super(Component.translatable("polishforests.w1_options.title"));
		this.parent = parent;
		this.apply = apply;
		this.options = current;
	}

	@Override
	protected void init() {
		layout.addTitleHeader(getTitle(), font);
		LinearLayout column = layout.addToContents(LinearLayout.vertical().spacing(4));
		column.defaultCellSetting().alignHorizontallyCenter();
		column.addChild(CycleButton.onOffBuilder(options.modSoils())
				.withTooltip(v -> Tooltip.create(Component.translatable(v ? "polishforests.w1_options.mod_soils.on.tooltip"
						: "polishforests.w1_options.mod_soils.off.tooltip")))
				.create(0, 0, WIDGET_WIDTH, 20, Component.translatable("polishforests.w1_options.mod_soils"),
						(button, value) -> options = options.withModSoils(value)));
		LinearLayout footer = layout.addToFooter(LinearLayout.horizontal().spacing(8));
		footer.addChild(Button.builder(CommonComponents.GUI_DONE, b -> {
			apply.accept(options);
			onClose();
		}).build());
		footer.addChild(Button.builder(CommonComponents.GUI_CANCEL, b -> onClose()).build());
		layout.visitWidgets(this::addRenderableWidget);
		repositionElements();
	}

	@Override
	protected void repositionElements() {
		layout.arrangeElements();
	}

	/** The options the screen holds now (the UI game test reads them). */
	public W1Options options() {
		return options;
	}

	@Override
	public void onClose() {
		minecraft.gui.setScreen(parent);
	}
}
