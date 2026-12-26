package pl.polishforests.client.datagen;

import com.google.gson.JsonArray;
import com.google.gson.JsonObject;
import java.util.concurrent.CompletableFuture;
import net.fabricmc.fabric.api.datagen.v1.FabricPackOutput;
import net.minecraft.data.CachedOutput;
import net.minecraft.data.DataProvider;
import net.minecraft.data.PackOutput;
import pl.polishforests.PolishForests;
import pl.polishforests.block.TrunkBlock;
import pl.polishforests.block.TrunkMesh;

/**
 * The model template of the items of the thin trunks, the roots and the root flares (rule ZW-9 of
 * docs/04-pionowy-wycinek.md): {@code polishforests:block/template_trunk_inventory} with the texture slots {@code #bark} and
 * {@code #end}, a standing piece of trunk. {@code ModelTemplate} cannot make elements, so this provider writes it. The
 * blocks have no templates: the client draws them joined with their neighbors ({@code TrunkModel}, decision I.50 of
 * docs/00).
 */
final class TrunkTemplates implements DataProvider {
	/** Radius of the item model, px. */
	static final int ITEM_RADIUS = TrunkBlock.DEFAULT_RADIUS;
	static final String ITEM_TEMPLATE = "block/template_trunk_inventory";
	/** The sides in the order of {@link TrunkMesh#OFFSETS}. */
	private static final String[] SIDES = {"north", "west", "south", "east"};

	private final PackOutput.PathProvider models;

	TrunkTemplates(FabricPackOutput output) {
		this.models = output.createPathProvider(PackOutput.Target.RESOURCE_PACK, "models");
	}

	@Override
	public CompletableFuture<?> run(CachedOutput cache) {
		return DataProvider.saveStable(cache, item(), models.json(PolishForests.id(ITEM_TEMPLATE)));
	}

	@Override
	public String getName() {
		return "Polish Forests trunk item template";
	}

	/** The item: a standing piece of trunk of {@link #ITEM_RADIUS}, a whole block high, the end on both sides. */
	private static JsonObject item() {
		int r = ITEM_RADIUS;
		JsonObject faces = new JsonObject();
		for (int i = 0; i < SIDES.length; i++) {
			int u = TrunkMesh.OFFSETS[r - 1][i];
			faces.add(SIDES[i], face("#bark", u, 0, u + 2 * r, 16));
		}
		for (String end : new String[] {"up", "down"}) {
			faces.add(end, face("#end", 8 - r, 8 - r, 8 + r, 8 + r));
		}
		JsonObject element = new JsonObject();
		element.add("from", vector(8 - r, 0, 8 - r));
		element.add("to", vector(8 + r, 16, 8 + r));
		element.add("faces", faces);
		JsonArray elements = new JsonArray();
		elements.add(element);
		JsonObject textures = new JsonObject();
		textures.addProperty("particle", "#bark");
		JsonObject model = new JsonObject();
		model.addProperty("parent", "minecraft:block/block");
		model.add("textures", textures);
		model.add("elements", elements);
		return model;
	}

	private static JsonObject face(String texture, int u0, int v0, int u1, int v1) {
		JsonObject f = new JsonObject();
		f.add("uv", vector(u0, v0, u1, v1));
		f.addProperty("texture", texture);
		return f;
	}

	private static JsonArray vector(int... v) {
		JsonArray a = new JsonArray();
		for (int x : v) {
			a.add(x);
		}
		return a;
	}
}
