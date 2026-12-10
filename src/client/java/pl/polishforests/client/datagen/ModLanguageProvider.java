package pl.polishforests.client.datagen;

import java.util.Arrays;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.concurrent.CompletableFuture;
import java.util.stream.Stream;
import net.fabricmc.fabric.api.datagen.v1.FabricPackOutput;
import net.fabricmc.fabric.api.datagen.v1.provider.FabricLanguageProvider;
import net.minecraft.world.level.block.Block;
import net.minecraft.core.HolderLookup;
import pl.polishforests.block.ModBlocks;
import pl.polishforests.block.TreeFoliage;
import pl.polishforests.block.TreeTrunk;
import pl.polishforests.command.PolishForestsCommands;
import pl.polishforests.entity.ModEntities;
import pl.polishforests.worldgen.habitat.AltitudinalBelts;
import pl.polishforests.worldgen.habitat.Association;
import pl.polishforests.worldgen.habitat.HabitatBiome;
import pl.polishforests.worldgen.habitat.Soil;
import pl.polishforests.worldgen.habitat.Species;
import pl.polishforests.worldgen.habitat.Zone;

/**
 * Language files {@code en_us} and {@code pl_pl} (datagen, step S5): the biome names from {@link HabitatBiome} (Z8), the
 * names of the {@code /polishforests find} targets (every {@link PolishForestsCommands.Target} must have one; the
 * montane belts show the boundary {@link AltitudinalBelts#UPPER_MONTANE}) and the texts of the options screen and the
 * commands, and from step V8 the names of the animals and their spawn eggs. The game shows English with a Polish
 * translation.
 */
abstract class ModLanguageProvider extends FabricLanguageProvider {
	/** Display names of the {@code find} targets other than the montane belts: English and Polish. */
	private static final Map<String, String[]> TARGETS = new LinkedHashMap<>();

	static {
		TARGETS.put("beach", new String[] {"beach", "plaża"});
		TARGETS.put("beskids", new String[] {"Beskids", "Beskidy"});
		TARGETS.put("cliff", new String[] {"sea cliff", "klif"});
		TARGETS.put("coastal_dunes", new String[] {"coastal dunes", "wydmy nadmorskie"});
		TARGETS.put("coastland", new String[] {"coastal lowland", "pobrzeże"});
		TARGETS.put("end_moraine", new String[] {"end moraine ridge", "wał moreny czołowej"});
		TARGETS.put("foothills", new String[] {"foothills", "pogórze"});
		TARGETS.put("headwaters", new String[] {"headwaters", "źródło cieku"});
		TARGETS.put("inland_dunes", new String[] {"inland dunes", "wydmy"});
		TARGETS.put("kettle_pond", new String[] {"kettle pond", "oczko wodne"});
		TARGETS.put("lagoon", new String[] {"coastal lagoon", "zalew przymorski"});
		TARGETS.put("lake", new String[] {"lake", "jezioro"});
		TARGETS.put("moraine_plateau", new String[] {"moraine plateau", "wysoczyzna morenowa"});
		TARGETS.put("mountain_pass", new String[] {"mountain pass", "przełęcz"});
		TARGETS.put("mountain_valley", new String[] {"mountain valley", "dolina górska"});
		// Step TT1: the Tatra complexes.
		TARGETS.put("tatra", new String[] {"Tatra Mountains", "Tatry"});
		TARGETS.put("high_tatra", new String[] {"High Tatras", "Tatry Wysokie"});
		TARGETS.put("western_tatra", new String[] {"Western Tatras", "Tatry Zachodnie"});
		TARGETS.put("podhale", new String[] {"Podhale basin", "Kotlina Podhalańska"});
		TARGETS.put("cirque", new String[] {"glacial cirque", "kocioł polodowcowy"});
		TARGETS.put("u_valley", new String[] {"U-shaped glacial valley", "dolina polodowcowa (U)"});
		// Step TT2: the tarns and the fine relief of the Tatras.
		TARGETS.put("tarn", new String[] {"tarn (mountain lake)", "staw tatrzański"});
		TARGETS.put("pinnacle", new String[] {"rock pinnacle", "turnia"});
		TARGETS.put("gully", new String[] {"gully", "żleb"});
		TARGETS.put("scree", new String[] {"scree cone", "stożek piargowy"});
		// Step TT6: the details of the Tatras.
		TARGETS.put("karst_spring", new String[] {"karst spring", "wywierzysko krasowe"});
		TARGETS.put("cave_mouth", new String[] {"cave mouth", "otwór jaskini"});
		TARGETS.put("waterfall", new String[] {"waterfall", "wodospad"});
		TARGETS.put("shepherd_hut", new String[] {"shepherd's hut", "szałas pasterski"});
		// Step TT7: the foreland north of the Podhale and the river gorges through it.
		TARGETS.put("tatra_foreland", new String[] {"foreland north of the Podhale (Gorce type)", "przedgórze za Podhalem (typu Gorców)"});
		TARGETS.put("foreland_gorge", new String[] {"river gorge through the foreland", "przełom rzeki przez przedgórze"});
		// Step FA8: the mound of the red wood ant.
		TARGETS.put("anthill", new String[] {"anthill of the red wood ant", "mrowisko mrówki rudnicy"});

		TARGETS.put("moraine", new String[] {"moraine", "morena"});
		TARGETS.put("snow_patch", new String[] {"perennial snow patch", "płat wieloletniego śniegu"});
		TARGETS.put("old_glacial_plain", new String[] {"old glacial plain", "równina staroglacjalna"});
		TARGETS.put("outwash_plain", new String[] {"outwash plain", "sandr"});
		TARGETS.put("oxbow_lake", new String[] {"oxbow lake", "starorzecze"});
		TARGETS.put("peatland", new String[] {"peatland (raised bog or fen)", "torfowisko (wysokie, niskie lub przejściowe)"});
		TARGETS.put("ridge", new String[] {"mountain ridge", "grzbiet górski"});
		TARGETS.put("river", new String[] {"river", "rzeka"});
		TARGETS.put("river_mouth", new String[] {"river mouth", "ujście rzeki do morza"});
		TARGETS.put("river_valley", new String[] {"river valley", "dolina rzeki"});
		TARGETS.put("sea", new String[] {"sea", "morze"});
		TARGETS.put("stream", new String[] {"stream", "potok"});
		TARGETS.put("summit", new String[] {"summit", "szczyt"});
		TARGETS.put("tunnel_valley", new String[] {"glacial tunnel valley", "rynna polodowcowa"});
		TARGETS.put("tunnel_valley_lake", new String[] {"tunnel valley lake", "jezioro rynnowe"});
		TARGETS.put("valley_slope", new String[] {"river valley slope", "zbocze doliny rzecznej"});
	}

	/** Step S9: names of the zones ({@code find zone}, {@code here}): English and Polish. */
	private static final Map<String, String[]> ZONES = new LinkedHashMap<>();
	/** Step S9: names of the associations and forms ({@code here}). */
	private static final Map<String, String[]> ASSOCIATIONS = new LinkedHashMap<>();
	/** Step S9: names of the soils ({@code here}). */
	private static final Map<String, String[]> SOILS = new LinkedHashMap<>();
	/** Step S9: names of the tree and shrub species ({@code here}). */
	private static final Map<String, String[]> SPECIES = new LinkedHashMap<>();

	static {
		ZONES.put("none", new String[] {"none", "brak"});
		ZONES.put("channel", new String[] {"river or stream channel", "koryto cieku"});
		ZONES.put("submerged_plants", new String[] {"pondweed beds", "łąki podwodne rdestnic"});
		ZONES.put("floating_leaved_plants", new String[] {"water lilies", "grzybienie i grążele"});
		ZONES.put("reedbed", new String[] {"reedbed in the water", "szuwar w wodzie"});
		ZONES.put("shore_reedbed", new String[] {"sedge and reed canary grass beds on the shore", "szuwar turzycowy i mozgowy na brzegu"});
		ZONES.put("point_bar", new String[] {"point bar", "łacha na brzegu wypukłym"});
		ZONES.put("willow_scrub", new String[] {"riverside willow scrub", "wiklina nadrzeczna"});
		ZONES.put("herb_fringe", new String[] {"tall herb fringe", "okrajek ziołoroślowy"});
		ZONES.put("tall_herbs", new String[] {"riverside tall herbs", "ziołorośla nadrzeczne"});
		ZONES.put("riverside_willows", new String[] {"riverside white and crack willows", "wierzby nadrzeczne (biała i krucha)"});
		ZONES.put("willow_carr", new String[] {"willow carr", "łozowisko"});
		ZONES.put("gravel_bar", new String[] {"gravel bar", "kamieniec"});
		ZONES.put("montane_tall_herbs", new String[] {"montane streamside tall herbs", "ziołorośla górskie nad potokiem"});
		ZONES.put("spring_area", new String[] {"spring area", "źródlisko"});
		ZONES.put("floating_mat", new String[] {"floating mat", "pło"});
		ZONES.put("shore_alders", new String[] {"belt of alders or birches on the shore", "pas olszy lub brzozy przy brzegu"});
		ZONES.put("strandline", new String[] {"strandline", "pas kidziny"});
		ZONES.put("embryo_dune", new String[] {"embryo dune", "wydma inicjalna"});
		ZONES.put("cliff_face", new String[] {"cliff face", "ściana klifu"});
		ZONES.put("cliff_top", new String[] {"cliff top scrub", "zarośla na krawędzi klifu"});
		ZONES.put("timberline", new String[] {"timberline", "górna granica lasu"});
		ZONES.put("tree_row", new String[] {"row of alders along a stream", "szpaler olszy nad ciekiem"});
		// Step TT2: the surface of the Tatras.
		ZONES.put("bare_rock", new String[] {"bare rock", "naga skała"});
		ZONES.put("scree", new String[] {"scree", "piarg"});
		ZONES.put("snow_patch", new String[] {"perennial snow patch", "płat wieloletniego śniegu"});

		ASSOCIATIONS.put("typical", new String[] {"typical", "postać typowa"});
		ASSOCIATIONS.put("salicetum_albae", new String[] {"white willow forest (Salicetum albae)", "łęg wierzbowy (Salicetum albae)"});
		ASSOCIATIONS.put("populetum_albae", new String[] {"white poplar forest (Populetum albae)", "łęg topolowy (Populetum albae)"});
		ASSOCIATIONS.put("carici_remotae_fraxinetum", new String[] {"submontane ash riparian forest (Carici remotae-Fraxinetum)",
				"podgórski łęg jesionowy (Carici remotae-Fraxinetum)"});
		ASSOCIATIONS.put("spring_fed", new String[] {"spring-fed form", "postać źródliskowa"});
		ASSOCIATIONS.put("spring_fen", new String[] {"swamp alder wood (Caltho laetae-Alnetum)", "bagienna olszyna górska (Caltho laetae-Alnetum)"});
		ASSOCIATIONS.put("sycamore_ravine_forest", new String[] {"sycamore ravine forest (Lunario-Aceretum)", "jaworzyna z miesiącznicą (Lunario-Aceretum)"});
		ASSOCIATIONS.put("gully_tall_herbs", new String[] {"tall herbs of gullies", "ziołorośla żlebowe"});
		ASSOCIATIONS.put("abieti_piceetum", new String[] {"fir-spruce forest (Abieti-Piceetum)", "dolnoreglowy bór jodłowo-świerkowy (Abieti-Piceetum)"});
		ASSOCIATIONS.put("acidophilous", new String[] {"acidophilous form", "postać kwaśna"});
		ASSOCIATIONS.put("stunted", new String[] {"stunted form", "postać karłowata"});
		ASSOCIATIONS.put("shingle", new String[] {"shingle beach", "plaża kamienista"});
		ASSOCIATIONS.put("windswept", new String[] {"windswept form", "postać wiatrowa"});
		ASSOCIATIONS.put("slope", new String[] {"slope form", "postać zboczowa"});
		ASSOCIATIONS.put("oxbow_lake", new String[] {"by an oxbow lake", "przy starorzeczu"});
		ASSOCIATIONS.put("spit", new String[] {"on a spit", "na mierzei"});
		ASSOCIATIONS.put("lobelia_lake", new String[] {"lobelia lake", "jezioro lobeliowe"});
		ASSOCIATIONS.put("backswamp", new String[] {"backswamp", "zastoisko w dnie doliny"});
		ASSOCIATIONS.put("alpine_silicate", new String[] {"granite alpine grassland (three-leaved rush, Oreochloa)", "murawa granitowa (sit skucina, boimka)"});
		ASSOCIATIONS.put("alpine_calcareous", new String[] {"limestone alpine grassland (Tatra moor grass, variegated fescue)", "murawa wapienna (sesleria, kostrzewa pstra)"});
		ASSOCIATIONS.put("snowbed", new String[] {"snowbed", "wyleżysko śnieżne"});
		ASSOCIATIONS.put("rock_grassland", new String[] {"rock grassland", "murawa naskalna"});
		ASSOCIATIONS.put("polysticho_piceetum", new String[] {"spruce forest on limestone (Polysticho-Piceetum)", "świerczyna nawapienna (Polysticho-Piceetum)"});
		ASSOCIATIONS.put("pino_cembrae_piceetum", new String[] {"spruce-stone pine forest (Pino cembrae-Piceetum)", "limbowa świerczyna (Pino cembrae-Piceetum)"});
		ASSOCIATIONS.put("larch_slope", new String[] {"sunny slope with larch", "słoneczny stok z modrzewiem"});

		SOILS.put("initial_podzol", new String[] {"initial podzol", "gleba bielicowa inicjalna"});
		SOILS.put("podzol", new String[] {"podzol", "gleba bielicowa"});
		SOILS.put("rusty_soil", new String[] {"rusty soil", "gleba rdzawa"});
		SOILS.put("sandy_gleysol", new String[] {"sandy gley soil", "gleba glejowa piaszczysta"});
		SOILS.put("bog_peat", new String[] {"bog peat", "torf wysoki"});
		SOILS.put("fen_peat", new String[] {"fen peat", "torf niski"});
		SOILS.put("acid_brown_soil", new String[] {"acid brown soil", "gleba brunatna kwaśna"});
		SOILS.put("brown_soil", new String[] {"brown soil", "gleba brunatna"});
		SOILS.put("beech_brown_soil", new String[] {"brown soil of beech forests", "gleba brunatna buczyny"});
		SOILS.put("muck", new String[] {"muck soil", "gleba murszowa"});
		SOILS.put("light_alluvial_soil", new String[] {"light alluvial soil", "mada lekka"});
		SOILS.put("heavy_alluvial_soil", new String[] {"heavy alluvial soil", "mada ciężka"});
		SOILS.put("gravelly_alluvial_soil", new String[] {"gravelly alluvial soil", "mada żwirowa"});
		SOILS.put("mountain_brown_soil", new String[] {"mountain brown soil", "gleba brunatna górska"});
		SOILS.put("mountain_podzol", new String[] {"mountain podzol", "gleba bielicowa górska"});
		SOILS.put("ranker", new String[] {"ranker", "ranker"});
		SOILS.put("dune_sand", new String[] {"dune sand", "piasek wydmowy"});
		SOILS.put("beach_sand", new String[] {"beach sand", "piasek plażowy"});
		SOILS.put("till", new String[] {"bare till", "odsłonięta glina zwałowa"});
		SOILS.put("channel_bed", new String[] {"river bed", "dno koryta rzeki"});
		SOILS.put("stream_bed", new String[] {"stream bed", "dno potoku"});
		SOILS.put("lake_bed", new String[] {"lake bed", "dno jeziora"});
		SOILS.put("dystrophic_lake_bed", new String[] {"dystrophic lake bed", "dno jeziora dystroficznego"});
		SOILS.put("sea_bed", new String[] {"sea bed", "dno morza"});
		SOILS.put("lagoon_bed", new String[] {"lagoon bed", "dno zalewu"});
		// Step TT2: the soils and the loose cover of the Tatras.
		SOILS.put("rendzina", new String[] {"rendzina", "rędzina"});
		SOILS.put("granite_scree", new String[] {"granite scree", "rumosz granitowy"});
		SOILS.put("limestone_scree", new String[] {"limestone scree", "rumosz wapienny"});
		SOILS.put("snow", new String[] {"perennial snow", "wieloletni śnieg"});

		SPECIES.put("scots_pine", new String[] {"Scots pine", "sosna zwyczajna"});
		SPECIES.put("spruce", new String[] {"Norway spruce", "świerk pospolity"});
		SPECIES.put("fir", new String[] {"silver fir", "jodła pospolita"});
		SPECIES.put("birch", new String[] {"birch", "brzoza"});
		SPECIES.put("oak", new String[] {"pedunculate oak", "dąb szypułkowy"});
		SPECIES.put("beech", new String[] {"European beech", "buk zwyczajny"});
		SPECIES.put("hornbeam", new String[] {"hornbeam", "grab zwyczajny"});
		SPECIES.put("linden", new String[] {"small-leaved linden", "lipa drobnolistna"});
		SPECIES.put("ash", new String[] {"European ash", "jesion wyniosły"});
		SPECIES.put("elm", new String[] {"elm", "wiąz"});
		SPECIES.put("norway_maple", new String[] {"Norway maple", "klon zwyczajny"});
		SPECIES.put("sycamore_maple", new String[] {"sycamore maple", "jawor"});
		SPECIES.put("black_alder", new String[] {"black alder", "olsza czarna"});
		SPECIES.put("gray_alder", new String[] {"gray alder", "olsza szara"});
		SPECIES.put("white_willow", new String[] {"white willow", "wierzba biała"});
		SPECIES.put("poplar", new String[] {"poplar", "topola"});
		SPECIES.put("rowan", new String[] {"rowan", "jarząb pospolity"});
		SPECIES.put("sessile_oak", new String[] {"sessile oak", "dąb bezszypułkowy"});
		SPECIES.put("larch", new String[] {"European larch", "modrzew europejski"});
		SPECIES.put("yew", new String[] {"yew", "cis pospolity"});
		SPECIES.put("dwarf_mountain_pine", new String[] {"dwarf mountain pine", "kosodrzewina"});
		SPECIES.put("osier", new String[] {"osier", "wierzba wiciowa"});
		SPECIES.put("hazel", new String[] {"hazel", "leszczyna"});
		SPECIES.put("juniper", new String[] {"juniper", "jałowiec"});
		SPECIES.put("ivy", new String[] {"ivy", "bluszcz"});
		SPECIES.put("alder_buckthorn", new String[] {"alder buckthorn", "kruszyna pospolita"});
		SPECIES.put("bird_cherry", new String[] {"bird cherry", "czeremcha zwyczajna"});
		SPECIES.put("stone_pine", new String[] {"Swiss stone pine", "limba"});
	}

	private final boolean polish;

	ModLanguageProvider(FabricPackOutput output, String code, CompletableFuture<HolderLookup.Provider> registries) {
		super(output, code, registries);
		this.polish = code.equals("pl_pl");
	}

	@Override
	public void generateTranslations(HolderLookup.Provider registries, TranslationBuilder builder) {
		for (HabitatBiome b : HabitatBiome.values()) {
			builder.add("biome.polishforests." + b.id(), polish ? b.polishName() : b.englishName());
		}
		String boundary = String.format(Locale.ROOT, "%.0f m", AltitudinalBelts.UPPER_MONTANE);
		for (PolishForestsCommands.Target t : PolishForestsCommands.Target.values()) {
			String name = switch (t) {
				case LOWER_MONTANE -> polish ? "regiel dolny (poniżej " + boundary + ")" : "lower montane belt (below " + boundary + ")";
				case UPPER_MONTANE -> polish ? "regiel górny (od " + boundary + ")" : "upper montane belt (from " + boundary + ")";
				default -> {
					String[] names = TARGETS.get(t.id());
					if (names == null) {
						throw new IllegalStateException("No display name for the target " + t.id());
					}
					yield names[polish ? 1 : 0];
				}
			};
			builder.add("polishforests.target." + t.id(), name);
		}
		names(builder, "polishforests.zone.", ZONES, Arrays.stream(Zone.values()).map(Zone::id));
		names(builder, "polishforests.soil.", SOILS, Arrays.stream(Soil.values()).map(x -> x.name().toLowerCase(Locale.ROOT)));
		names(builder, "polishforests.species.", SPECIES, Arrays.stream(Species.values()).map(Species::id));
		for (TreeTrunk t : TreeTrunk.values()) {
			builder.add(ModBlocks.trunk(t), polish ? t.polishName() : t.englishName());
		}
		// Step V7: leaves, saplings, potted saplings and the LITE Scots pine wood set.
		for (TreeFoliage f : TreeFoliage.values()) {
			builder.add(ModBlocks.leaves(f), polish ? (f.conifer() ? "Igły " : "Liście ") + f.polishGenitive() : f.englishName()
					+ (f.conifer() ? " Needles" : " Leaves"));
			builder.add(ModBlocks.sapling(f), polish ? "Sadzonka " + f.polishGenitive() : f.englishName() + " Sapling");
			builder.add(ModBlocks.potted(f), polish ? "Sadzonka " + f.polishGenitive() + " w doniczce" : "Potted " + f.englishName()
					+ " Sapling");
		}
		// Step P2: the wood sets (the pine's LITE blocks of V7 kept their names): the Polish adjective after the noun, as the
		// pine's ("Kłoda sosnowa", "Deski grabowe", "Płot klonowy").
		for (pl.polishforests.block.WoodSet set : pl.polishforests.block.WoodSet.values()) {
			pl.polishforests.block.WoodBlocks w = ModBlocks.wood(set);
			String en = set.englishName();
			String m = set.polishStem() + "y";
			String f = set.polishStem() + "a";
			String n = set.polishStem() + "e";
			builder.add(w.log(), polish ? "Kłoda " + f : en + " Log");
			builder.add(w.wood(), polish ? "Drewno " + n : en + " Wood");
			builder.add(w.strippedLog(), polish ? "Okorowana kłoda " + f : "Stripped " + en + " Log");
			builder.add(w.strippedWood(), polish ? "Okorowane drewno " + n : "Stripped " + en + " Wood");
			builder.add(w.planks(), polish ? "Deski " + n : en + " Planks");
			builder.add(w.stairs(), polish ? "Schody " + n : en + " Stairs");
			builder.add(w.slab(), polish ? "Płyta " + f : en + " Slab");
			builder.add(w.fence(), polish ? "Płot " + m : en + " Fence");
			builder.add(w.fenceGate(), polish ? "Furtka " + f : en + " Fence Gate");
			builder.add(w.pressurePlate(), polish ? "Płyta naciskowa " + f : en + " Pressure Plate");
			builder.add(w.button(), polish ? "Przycisk " + m : en + " Button");
			// Step FA7: the door, trapdoor, signs and shelf (the wall forms share the names of the standing forms).
			pl.polishforests.block.WoodParts parts = ModBlocks.woodParts(set);
			builder.add(parts.door(), polish ? "Drzwi " + n : en + " Door");
			builder.add(parts.trapdoor(), polish ? "Klapa " + f : en + " Trapdoor");
			builder.add(parts.sign(), polish ? "Tabliczka " + f : en + " Sign");
			builder.add(parts.hangingSign(), polish ? "Tabliczka wisząca " + f : en + " Hanging Sign");
			builder.add(parts.shelf(), polish ? "Półka " + f : en + " Shelf");
			// Step FA8: the boats and chest boats, items and entities (as vanilla's: "Łódź dębowa", "Łódź dębowa ze skrzynią").
			pl.polishforests.entity.WoodBoats.Set boats = pl.polishforests.entity.WoodBoats.of(set);
			String boat = polish ? "Łódź " + f : en + " Boat";
			String chestBoat = polish ? "Łódź " + f + " ze skrzynią" : en + " Boat with Chest";
			builder.add(boats.boatItem(), boat);
			builder.add(boats.chestBoatItem(), chestBoat);
			builder.add(boats.boat(), boat);
			builder.add(boats.chestBoat(), chestBoat);
			if (set != pl.polishforests.block.WoodSet.SCOTS_PINE) {
				builder.add(tagKey(ModBlockTagProvider.fullLogs(set).location().getPath()), polish ? "Kłody " + n : en + " Logs");
			}
		}

		// Step I1: root flares and the underground root.
		for (pl.polishforests.block.RootFlare f : pl.polishforests.block.RootFlare.values()) {
			builder.add(ModBlocks.flare(f), polish ? f.polishName() : f.englishName());
		}
		builder.add(ModBlocks.treeRoot(), polish ? "Korzeń drzewa" : "Tree Root");
		// Step P1: the stripped trunks.
		for (pl.polishforests.block.StrippedTrunk t : pl.polishforests.block.StrippedTrunk.values()) {
			builder.add(ModBlocks.stripped(t), polish ? t.polishName() : t.englishName());
		}
		// Step V12: the herb layer, the litter and the bilberry fruit.
		for (pl.polishforests.block.GroundPlant g : pl.polishforests.block.GroundPlant.values()) {
			builder.add(ModBlocks.ground(g), switch (g) {
				case BILBERRY -> polish ? "Borówka czarna" : "Bilberry";
				case WOOD_ANEMONE -> polish ? "Zawilec gajowy" : "Wood Anemone";
				case HEPATICA -> polish ? "Przylaszczka pospolita" : "Liverleaf";
				case NEEDLE_LITTER -> polish ? "Igliwie sosnowe" : "Pine Needle Litter";
				case BRACKEN -> polish ? "Orlica pospolita" : "Bracken";
				case SWEET_WOODRUFF -> polish ? "Marzanka wonna" : "Sweet Woodruff";
				case HAIRY_WOOD_RUSH -> polish ? "Kosmatka owłosiona" : "Hairy Wood-rush";
				case WOOD_SORREL -> polish ? "Szczawik zajęczy" : "Wood Sorrel";
				case CORALROOT -> polish ? "Żywiec cebulkowy" : "Coralroot";
				case MARSH_MARIGOLD -> polish ? "Knieć błotna" : "Marsh Marigold";
				case YELLOW_IRIS -> polish ? "Kosaciec żółty" : "Yellow Iris";
				case TUSSOCK_SEDGE -> polish ? "Turzyca kępowa" : "Tussock Sedge";
				case MARSH_FERN -> polish ? "Zachylnik błotny" : "Marsh Fern";
				case NETTLE -> polish ? "Pokrzywa zwyczajna" : "Stinging Nettle";
				case GLANDULAR_TOOTHWORT -> polish ? "Żywiec gruczołowaty" : "Glandular Toothwort";
				case WHITE_WOOD_RUSH -> polish ? "Kosmatka gajowa" : "White Wood-rush";
				case PERENNIAL_HONESTY -> polish ? "Miesiącznica trwała" : "Perennial Honesty";
				case REINDEER_LICHEN -> polish ? "Chrobotek reniferowy" : "Reindeer Lichen";
				case HEATHER -> polish ? "Wrzos zwyczajny" : "Heather";
				case CROWBERRY -> polish ? "Bażyna czarna" : "Crowberry";
				case BOG_BILBERRY -> polish ? "Borówka bagienna" : "Bog Bilberry";
				case LABRADOR_TEA -> polish ? "Bagno zwyczajne" : "Labrador Tea";
				case PURPLE_MOOR_GRASS -> polish ? "Trzęślica modra" : "Purple Moor-grass";
				case REED_CANARY_GRASS -> polish ? "Mozga trzcinowata" : "Reed Canary-grass";
				case LESSER_CELANDINE -> polish ? "Ziarnopłon wiosenny" : "Lesser Celandine";
				case WILD_GARLIC -> polish ? "Czosnek niedźwiedzi" : "Wild Garlic";
				case HOP -> polish ? "Chmiel zwyczajny" : "Common Hop";
				case ALPINE_COLTSFOOT -> polish ? "Podbiałek alpejski" : "Alpine Coltsfoot";
				case HAIRY_SMALL_REED -> polish ? "Trzcinnik owłosiony" : "Hairy Small-reed";
				case ALPINE_LADY_FERN -> polish ? "Wietlica alpejska" : "Alpine Lady Fern";
				case BUTTERBUR -> polish ? "Lepiężnik różowy" : "Butterbur";
				case THREE_LEAVED_RUSH -> polish ? "Sit skucina" : "Three-leaved Rush";
				case TWO_ROWED_OREOCHLOA -> polish ? "Boimka dwurzędowa" : "Two-rowed Oreochloa";
				case TATRA_MOOR_GRASS -> polish ? "Sesleria tatrzańska" : "Tatra Moor Grass";
				case VARIEGATED_FESCUE -> polish ? "Kostrzewa pstra" : "Variegated Fescue";
				case EDELWEISS -> polish ? "Szarotka alpejska" : "Edelweiss";
				case CLUSIUS_GENTIAN -> polish ? "Goryczka Clusiusa" : "Clusius's Gentian";
				case LEAST_WILLOW -> polish ? "Wierzba zielna" : "Least Willow";
				case ROCK_LICHEN -> polish ? "Porosty naskalne" : "Rock Lichens";
				case TALL_NETTLE -> polish ? "Wysoka pokrzywa zwyczajna" : "Tall Stinging Nettle";
				case TALL_YELLOW_IRIS -> polish ? "Wysoki kosaciec żółty" : "Tall Yellow Iris";
			});
		}
		builder.add(ModBlocks.bilberries(), polish ? "Czarne jagody" : "Bilberries");
		builder.add(ModBlocks.forestMossCarpet(), polish ? "Dywan mchu leśnego" : "Forest Moss Carpet");
		builder.add(ModBlocks.mossyPodzol(), polish ? "Omszona bielica" : "Mossy Podzol");
		// Step FA8: the mound of the red wood ant.
		builder.add(ModBlocks.anthill(), polish ? "Mrowisko" : "Anthill");

		builder.add(ModBlocks.sphagnumCarpet(), polish ? "Dywan torfowców" : "Sphagnum Carpet");
		builder.add(ModBlocks.sphagnumBlock(), polish ? "Torfowiec" : "Sphagnum Block");
		// Step TT1: the Tatra rocks.
		List<Block> rocks = ModBlocks.tatraRocks();
		builder.add(rocks.get(0), polish ? "Granit tatrzański" : "Tatra Granite");
		builder.add(rocks.get(1), polish ? "Gnejs" : "Gneiss");
		builder.add(rocks.get(2), polish ? "Wapień" : "Limestone");
		builder.add(rocks.get(3), polish ? "Dolomit" : "Dolomite");
		// Step TT2: the Tatra surface.
		List<Block> surface = ModBlocks.tatraSurface();
		builder.add(surface.get(0), polish ? "Rumosz granitowy" : "Granite Scree");
		builder.add(surface.get(1), polish ? "Rumosz wapienny" : "Limestone Scree");
		builder.add(surface.get(2), polish ? "Rędzina" : "Rendzina");
		builder.add(tagKey(ModBlockTagProvider.PINE_FULL_LOGS.location().getPath()), polish ? "Kłody sosnowe" : "Scots Pine Logs");
		// Item tags (recipe viewers show their names): a species tag is named after the first trunk of the species.
		Map<Species, TreeTrunk> first = new LinkedHashMap<>();
		for (TreeTrunk t : TreeTrunk.values()) {
			first.putIfAbsent(t.species(), t);
		}
		ModBlockTagProvider.speciesTags().forEach((s, tag) -> builder.add(tagKey(tag.location().getPath()),
				polish ? first.get(s).polishName().replaceFirst("^Pień ", "Pnie ") : first.get(s).englishName() + "s"));
		builder.add(tagKey(ModBlockTagProvider.TRUNKS.location().getPath()), polish ? "Cienkie pnie" : "Thin Trunks");
		// Step V8: the roe deer (vanilla Polish names spawn eggs "Jajo przyzywające <biernik>").
		builder.add(ModEntities.roeDeer(), polish ? "Sarna" : "Roe Deer");
		builder.add(ModEntities.roeDeerSpawnEgg(), polish ? "Jajo przyzywające sarnę" : "Roe Deer Spawn Egg");
		// Step FA3: the wild boar.
		builder.add(ModEntities.wildBoar(), polish ? "Dzik" : "Wild Boar");
		builder.add(ModEntities.wildBoarSpawnEgg(), polish ? "Jajo przyzywające dzika" : "Wild Boar Spawn Egg");
		// Step FA5: the red squirrel.
		builder.add(ModEntities.redSquirrel(), polish ? "Wiewiórka" : "Red Squirrel");
		builder.add(ModEntities.redSquirrelSpawnEgg(), polish ? "Jajo przyzywające wiewiórkę" : "Red Squirrel Spawn Egg");
		// Step FA6: the Eurasian jay.
		builder.add(ModEntities.eurasianJay(), polish ? "Sójka" : "Eurasian Jay");
		builder.add(ModEntities.eurasianJaySpawnEgg(), polish ? "Jajo przyzywające sójkę" : "Eurasian Jay Spawn Egg");
		// Step F1 of the 1.0 plan (CP1-c): the title of the creative tab with the mod's items.
		builder.add(pl.polishforests.item.ModCreativeTab.TITLE, "Polish Forests"); // the mod's name, as in its Polish game rule names
		// Track W1, step DR4-lite: the associations of the open land of the world type "Default + Polish Forests" ({@code here});
		// DP-227 (step H1 of 1.1): in the track's block at the end of the method, not in a static block of the class.
		ASSOCIATIONS.putIfAbsent("field_copse", new String[] {"copse on the open land", "kępa drzew na otwartym terenie"});
		ASSOCIATIONS.putIfAbsent("grove_spruces", new String[] {"spruces of the snowy grove", "świerki ośnieżonego gaju"});
		// The associations are named after the blocks of the tracks, which may add their own (the file is sorted by key).
		names(builder, "polishforests.association.", ASSOCIATIONS,
				Arrays.stream(Association.values()).map(a -> a.name().toLowerCase(Locale.ROOT)));
		// Track HG, step FA-M of 1.1: the meat of the game animals (vanilla's pattern "Raw Rabbit" / "Surowa baranina").
		builder.add(pl.polishforests.item.ModFoods.raw(pl.polishforests.item.ModFoods.Meat.BOAR), polish ? "Surowe mięso z dzika" : "Raw Boar Meat");
		builder.add(pl.polishforests.item.ModFoods.cooked(pl.polishforests.item.ModFoods.Meat.BOAR), polish ? "Pieczone mięso z dzika" : "Cooked Boar Meat");
		builder.add(pl.polishforests.item.ModFoods.raw(pl.polishforests.item.ModFoods.Meat.VENISON), polish ? "Surowa sarnina" : "Raw Venison");
		builder.add(pl.polishforests.item.ModFoods.cooked(pl.polishforests.item.ModFoods.Meat.VENISON), polish ? "Pieczona sarnina" : "Cooked Venison");
		builder.add(pl.polishforests.item.ModFoods.raw(pl.polishforests.item.ModFoods.Meat.SQUIRREL), polish ? "Surowe mięso wiewiórki" : "Raw Squirrel");
		builder.add(pl.polishforests.item.ModFoods.cooked(pl.polishforests.item.ModFoods.Meat.SQUIRREL), polish ? "Pieczone mięso wiewiórki" : "Cooked Squirrel");
		// Track HG, step FA-A of 1.1: the game rule of the moderate aggression of the wild boar (as boar_rooting).
		builder.add("gamerule.polishforests.boar_aggression", polish ? "Sprowokowane dziki Polish Forests atakują"
				: "Wild boars of Polish Forests attack when provoked");
		if (polish) {
			polish(builder);
		} else {
			english(builder);
		}
		w1Options(builder, polish);
	}

	/** Translation key of an item tag of the mod. */
	private static String tagKey(String path) {
		return "tag.item.polishforests." + path;
	}

	/** Adds the name of every enum constant; a constant without a name is an error (enums are only appended to). */
	private void names(TranslationBuilder builder, String prefix, Map<String, String[]> names, Stream<String> ids) {
		ids.forEach(id -> {
			String[] n = names.get(id);
			if (n == null) {
				throw new IllegalStateException("No display name for " + prefix + id);
			}
			builder.add(prefix + id, n[polish ? 1 : 0]);
		});
	}

	private static void english(TranslationBuilder b) {
		b.add("generator.polishforests.poland", "Poland (1:1 Scale)");
		b.add("generator.polishforests.poland_gameplay", "Poland (Gameplay Scale)");
		// Step W1: the world type "Default + Polish Forests" and its hint under the world type button.
		b.add("generator.polishforests.default_polish_forests", "Default + Polish Forests");
		b.add("generator.polishforests.default_polish_forests.info", "The vanilla terrain, caves, structures and biomes, "
				+ "but the vanilla forests, taigas and swamps are replaced by the forests of Polish Forests: oak-hornbeam, "
				+ "beech, mixed and pine forests, montane spruce and beech forests, alder carrs.");
		b.add("polishforests.options.title", "Poland World Customization");
		b.add("polishforests.options.scale", "Scale");
		b.add("polishforests.options.scale.realistic", "Real (1:1)");
		b.add("polishforests.options.scale.gameplay", "Gameplay-Friendly");
		b.add("polishforests.options.region_scale", "Region Size: %s%% (about %s km)");
		b.add("polishforests.options.landscape", "Landscape");
		b.add("polishforests.options.landscape.today", "Present-Day Poland");
		b.add("polishforests.options.landscape.natural", "Natural Vegetation");
		b.add("polishforests.options.managed_share", "Managed Forests: %s%%");
		b.add("polishforests.options.alien_species", "Alien & Invasive Species");
		b.add("polishforests.options.loose_cover", "Loose Cover");
		b.add("polishforests.options.loose_cover.thin", "Thin (Gameplay)");
		b.add("polishforests.options.loose_cover.realistic", "Realistic");
		b.add("polishforests.options.loose_cover.thin.tooltip", "In the lowlands only 4–10 blocks of soil, sand, clay or "
				+ "mud lie on the stone, so stone and ores are close to the surface. Foothills and mountains are the same in both "
				+ "settings.");
		b.add("polishforests.options.loose_cover.realistic.tooltip", "Sand and clay tens of blocks deep in the lowlands, as "
				+ "in Poland, so stone and ores lie deep. Worlds made before this option have this cover.");
		b.add("polishforests.options.scale.realistic.tooltip", "Landscapes at their true size and elevation.");
		b.add("polishforests.options.scale.gameplay.tooltip", "Landscapes about 1.4 km across, lower mountains and a "
				+ "shorter world, which is much easier on your computer.");
		b.add("polishforests.options.managed_share.tooltip", "The share of managed stands in the forests of every "
				+ "habitat; the rest grow as natural forest.");
		b.add("polishforests.options.alien_species.tooltip", "Alien and invasive species will take effect in future "
				+ "versions of the mod.");
		b.add("polishforests.options.caves", "Caves");
		b.add("polishforests.options.caves.on.tooltip", "Caves as in vanilla Minecraft under the whole land: cheese, "
				+ "spaghetti and noodle caves, ravines, underground lakes and lava deep down. Rivers, lakes and the sea keep "
				+ "a rock floor above the caves.");
		b.add("polishforests.options.caves.off.tooltip", "Solid ground without caves, as in worlds made before this "
				+ "option.");
		b.add("polishforests.options.tatra", "Tatras");
		b.add("polishforests.options.tatra.on.tooltip", "The Tatra Mountains rise here and there deep in the mountain belt: "
				+ "granite ridges up to about 2500 m, glacial valleys and cirques, limestone foothills, and the Podhale basin "
				+ "at their foot.");
		b.add("polishforests.options.tatra.off.tooltip", "Only the Beskids, as in worlds made before this option.");
		b.add("polishforests.options.landscape.natural.tooltip", "The forest that would grow without people, on almost the "
				+ "whole land.");
		b.add("polishforests.options.landscape.today.tooltip", "About 30% forest, mostly pine forests on sand, with meadows "
				+ "and fallow fields; the river banks stay overgrown.");
		b.add("polishforests.command.searching", "Searching for %s…");
		b.add("polishforests.command.found", "Found %s %s m away: %s");
		b.add("polishforests.command.found_unconfirmed", "Found %s %s m away: %s (the search stopped after %s s, so a "
				+ "nearer place may exist)");
		b.add("polishforests.command.found_planned", "Found %s %s m away: %s (the planned place: its chunk is not loaded, so "
				+ "the mound may stand a few blocks away in that chunk or be missing; run the command again there)");
		b.add("polishforests.command.not_found", "No %s found within %s km");
		b.add("polishforests.command.here", "Here: %s, ground at %s m above sea level, substrate: %s, water: %s, landforms: %s");
		b.add("polishforests.command.not_poland", "This command only works in a Poland world");
		b.add("polishforests.command.vanilla_absent", "%s does not grow in the world type Default + Polish Forests; "
				+ "its forests here: %s");
		b.add("polishforests.command.vanilla_no_zones", "Zones are only in a Poland world");
		b.add("polishforests.command.vanilla_no_target", "%s: only in a Poland world; in this world type: sea, river, beach");
		b.add("polishforests.command.vanilla_here", "Biome: %s (Default + Polish Forests)");
		b.add("polishforests.command.vanilla_here_climate", "Temperature here: %s (with the season %s): %s; base temperature %s, %s");
		b.add("polishforests.command.vanilla_climate.snow", "snow");
		b.add("polishforests.command.vanilla_climate.rain", "rain");
		b.add("polishforests.command.vanilla_climate.column", "from the vanilla biome of this column");
		b.add("polishforests.command.vanilla_climate.own", "the biome's own (chunk generated before the column climate)");
		b.add("polishforests.command.vanilla_climate.vanilla", "of the vanilla biome");
		b.add("polishforests.command.unknown_target", "Unknown target: %s. Use /polishforests list to see all targets");
		b.add("polishforests.command.elevation_range", "terrain at %s–%s m above sea level");
		b.add("polishforests.command.highest_name", "highest point within %s km");
		b.add("polishforests.command.highest_found", "highest point (%s m above sea level)");
		b.add("polishforests.kind.landscape", "Landscapes");
		b.add("polishforests.kind.belt", "Mountain belts");
		b.add("polishforests.kind.water", "Water and wetlands");
		b.add("polishforests.kind.coast", "Coast");
		b.add("polishforests.kind.landform", "Landforms");
		b.add("polishforests.kind.tatra", "Tatras");
		b.add("polishforests.kind.site", "Tatra details");
		b.add("polishforests.kind.anthill", "Forest floor");
		b.add("polishforests.command.no_tatra", "This world has no Tatras (the Tatras option was off when it was created)");
		b.add("polishforests.command.here_tatra", "Tatras: %s, rock: %s, %s m above sea level (Y %s)");
		b.add("polishforests.command.here_belt", "Belt: %s (profile: %s)");
		// Step DR1 of docs/05-m3-drzewa.md: the stand of the column and find stand.
		b.add("polishforests.command.here_stand", "Stand: %s, %s, composition: %s");
		b.add("polishforests.stand.managed", "managed");
		b.add("polishforests.stand.natural", "natural");
		b.add("polishforests.age.pole_stage", "pole stage");
		b.add("polishforests.age.mature", "mature");
		b.add("polishforests.age.old_growth", "old growth");
		b.add("polishforests.composition.basic", "of the site");
		b.add("polishforests.composition.birch", "birch stand");
		b.add("polishforests.composition.pine_planted", "pine stand on a broadleaved site");
		b.add("polishforests.composition.spruce_planted", "planted spruce stand");
		b.add("polishforests.command.unknown_stand", "Unknown stand type: %s (birch, pine_planted, spruce_planted)");
		b.add("polishforests.command.vanilla_no_stands", "In this world type find stand is not available yet");
		b.add("polishforests.command.here_detail", "Tatra detail nearby: %s, %s blocks away (%s, %s)");
		b.add("polishforests.belt.none", "none");
		b.add("polishforests.belt.foothills", "foothills");
		b.add("polishforests.belt.lower_montane", "lower montane");
		b.add("polishforests.belt.upper_montane", "upper montane");
		b.add("polishforests.belt.subalpine", "dwarf pine (subalpine)");
		b.add("polishforests.belt.alpine", "alpine");
		b.add("polishforests.belt.subnival", "subnival");
		b.add("polishforests.belt_profile.beskids", "Beskids");
		b.add("polishforests.belt_profile.tatra", "Tatras");
		b.add("polishforests.belt_profile.blend", "Tatras and Podhale");
		b.add("polishforests.tatra_rock.none", "flysch and stone");
		b.add("polishforests.tatra_rock.granite", "granite");
		b.add("polishforests.tatra_rock.crystalline", "gneiss (crystalline core)");
		b.add("polishforests.tatra_rock.limestone", "limestone");
		b.add("polishforests.tatra_rock.dolomite", "dolomite");
		b.add("polishforests.tatra_part.western_tatra", "Western Tatras");
		b.add("polishforests.tatra_part.high_tatra", "High Tatras");
		b.add("polishforests.tatra_part.belianske_tatra", "Belianske Tatras");
		b.add("polishforests.tatra_part.regle", "the regle (limestone foothills)");
		b.add("polishforests.tatra_part.subtatra_trough", "Sub-Tatra Trough");
		b.add("polishforests.tatra_part.gubalowka_foothills", "Gubałówka foothills");
		b.add("polishforests.tatra_part.podhale_basin", "Podhale basin");
		b.add("polishforests.tatra_part.south_foot", "southern foot of the Tatras");
		b.add("polishforests.tatra_part.foreland", "foreland north of the Podhale (Gorce type)");
		b.add("polishforests.kind.biome", "Biomes (find biome)");
		b.add("polishforests.kind.zone", "Zones (find zone)");
		b.add("polishforests.command.unknown_biome", "Unknown biome: %s. Use /polishforests list to see all biomes");
		b.add("polishforests.command.unknown_zone", "Unknown zone: %s. Use /polishforests list to see all zones");
		b.add("polishforests.command.not_in_mode", "Not present in the %2$s mode: %1$s");
		b.add("polishforests.command.not_in_scale", "Not present in the gameplay scale: %s");
		b.add("polishforests.command.search_failed", "The search for %s failed (details in the log)");
		b.add("polishforests.command.search_timeout", "Gave up searching for %s after %s s");
		b.add("polishforests.command.here_habitat", "Habitat: %s, site type %s, %s, zone: %s, soil: %s, groundwater "
				+ "%s m deep, O %s, P %s, %s °C, trees: %s");
		b.add("polishforests.command.here_no_trees", "none");
		b.add("polishforests.command.here_placeholder", "%s (placeholder until M3)");
		// Step FA1: the fauna game rule and /polishforests fauna.
		b.add("gamerule.polishforests.forest_fauna", "Spawn forest animals of Polish Forests");
		b.add("polishforests.command.fauna", "Animals within %s blocks: %s");
		b.add("polishforests.command.fauna_none", "No animals within %s blocks");
		b.add("polishforests.command.fauna_species", "%s: %s");
		b.add("polishforests.command.fauna_off", "New forest animals are off (game rule %s or spawn_mobs)");
		b.add("polishforests.fauna.state.fleeing", "fleeing");
		b.add("polishforests.fauna.state.moving", "walking");
		b.add("polishforests.fauna.state.grazing", "grazing");
		b.add("polishforests.fauna.state.resting", "resting");
		b.add("polishforests.fauna.state.alert", "alert");
		b.add("polishforests.fauna.state.idle", "standing");
		// Step FA2: groups and looks in /polishforests fauna.
		b.add("polishforests.command.fauna_groups", "  groups: %s (sizes %s); %s");
		b.add("polishforests.fauna.look.young", "young");
		b.add("polishforests.fauna.look.summer_coat", "summer coat");
		b.add("polishforests.fauna.look.winter_coat", "winter coat");
		b.add("polishforests.fauna.look.antlers_hard", "polished antlers");
		b.add("polishforests.fauna.look.antlers_velvet", "antlers in velvet");
		b.add("polishforests.fauna.look.antlers_cast", "antlers cast");
		b.add("polishforests.fauna.look.antlers_none", "no antlers");
		// Step FA3: the wild boar.
		b.add("gamerule.polishforests.boar_rooting", "Wild boars root up the ground of Polish Forests");
		b.add("polishforests.fauna.state.rooting", "rooting");
		b.add("polishforests.fauna.state.wallowing", "wallowing");
		b.add("polishforests.fauna.look.boar_male", "boar (male)");
		b.add("polishforests.fauna.look.sow", "sow");
		// Step FA5: the red squirrel in /polishforests fauna.
		b.add("polishforests.fauna.state.climbing", "climbing");
		b.add("polishforests.fauna.state.in_tree", "in a tree");
		b.add("polishforests.fauna.look.red_morph", "red");
		b.add("polishforests.fauna.look.dark_morph", "dark brown");
		// Step FA6: the Eurasian jay in /polishforests fauna.
		b.add("polishforests.fauna.state.flying", "flying");
		b.add("polishforests.fauna.state.perched", "perched");
		b.add("polishforests.fauna.state.caching", "caching an acorn");
		// Step FA4: the subtitles of the sounds of tools/sound and the game rule of the forest ambience.
		for (pl.polishforests.sound.ModSounds.Subtitle t : pl.polishforests.sound.ModSounds.subtitles()) {
			b.add(t.key(), t.english());
		}
		b.add("gamerule.polishforests.forest_ambience", "Forest sounds of Polish Forests (birds, owls, frogs)");
		// Lane DR, step DR3 of docs/05-m3-drzewa.md: the young stages of the managed stands (here, find stand).
		b.add("polishforests.age.clearcut", "clearcut");
		b.add("polishforests.age.plantation", "plantation");
		b.add("polishforests.age.thicket", "thicket");
	}

	private static void polish(TranslationBuilder b) {
		b.add("generator.polishforests.poland", "Polska (skala 1:1)");
		b.add("generator.polishforests.poland_gameplay", "Polska (skala rozgrywki)");
		b.add("generator.polishforests.default_polish_forests", "Domyślny + polskie lasy");
		b.add("generator.polishforests.default_polish_forests.info", "Teren, jaskinie, budowle i biomy jak w zwykłym "
				+ "Minecrafcie, ale zwykłe lasy, tajgi i bagna zastępują lasy Polish Forests: grądy, buczyny, lasy "
				+ "mieszane i bory, górskie świerczyny i buczyny, olsy.");
		b.add("polishforests.options.title", "Opcje generowania: Polska");
		b.add("polishforests.options.scale", "Skala");
		b.add("polishforests.options.scale.realistic", "Rzeczywista (1:1)");
		b.add("polishforests.options.scale.gameplay", "Przyjazna rozgrywce");
		b.add("polishforests.options.region_scale", "Rozmiar regionów: %s%% (ok. %s km)");
		b.add("polishforests.options.landscape", "Krajobraz");
		b.add("polishforests.options.landscape.today", "Dzisiejsza Polska");
		b.add("polishforests.options.landscape.natural", "Roślinność naturalna");
		b.add("polishforests.options.managed_share", "Lasy gospodarcze: %s%%");
		b.add("polishforests.options.alien_species", "Gatunki obce i inwazyjne");
		b.add("polishforests.options.loose_cover", "Pokrywa osadów");
		b.add("polishforests.options.loose_cover.thin", "Cienka (rozgrywka)");
		b.add("polishforests.options.loose_cover.realistic", "Realistyczna");
		b.add("polishforests.options.loose_cover.thin.tooltip", "Na nizinach na skale leży tylko 4–10 bloków gleby, piasku, "
				+ "gliny albo mułu, więc kamień i rudy są blisko powierzchni. Pogórza i góry są takie same w obu ustawieniach.");
		b.add("polishforests.options.loose_cover.realistic.tooltip", "Piasek i glina na nizinach na dziesiątki bloków w głąb, "
				+ "jak w Polsce, więc kamień i rudy leżą głęboko. Taką pokrywę mają światy utworzone przed tą opcją.");
		b.add("polishforests.options.scale.realistic.tooltip", "Krajobrazy w prawdziwych rozmiarach i wysokościach.");
		b.add("polishforests.options.scale.gameplay.tooltip", "Krajobrazy ok. 1,4 km, niższe góry i niższy świat, co "
				+ "wyraźnie odciąża komputer.");
		b.add("polishforests.options.managed_share.tooltip", "Udział drzewostanów gospodarczych w lasach wszystkich "
				+ "siedlisk; pozostałe rosną jak las naturalny.");
		b.add("polishforests.options.alien_species.tooltip", "Gatunki obce i inwazyjne zaczną działać w kolejnych "
				+ "wersjach moda.");
		b.add("polishforests.options.caves", "Jaskinie");
		b.add("polishforests.options.caves.on.tooltip", "Jaskinie jak w zwykłym Minecrafcie pod całym lądem: jaskinie "
				+ "serowe, spaghetti i makaronowe, wąwozy, podziemne jeziora i lawa w głębi. Pod rzekami, jeziorami i morzem "
				+ "zostaje skalne dno.");
		b.add("polishforests.options.caves.off.tooltip", "Lity grunt bez jaskiń, jak w światach utworzonych przed tą "
				+ "opcją.");
		b.add("polishforests.options.tatra", "Tatry");
		b.add("polishforests.options.tatra.on.tooltip", "Tu i ówdzie w głębi pasa gór wznoszą się Tatry: granitowe granie "
				+ "do ok. 2500 m, doliny polodowcowe i kotły, wapienne regle, a u ich stóp Kotlina Podhalańska.");
		b.add("polishforests.options.tatra.off.tooltip", "Tylko Beskidy, jak w światach utworzonych przed tą opcją.");
		b.add("polishforests.options.landscape.natural.tooltip", "Las, który rósłby bez ludzi, prawie na całym lądzie.");
		b.add("polishforests.options.landscape.today.tooltip", "Ok. 30% lasów, głównie bory na piaskach, łąki i pola "
				+ "odłogowane; brzegi rzek zostają zarośnięte.");
		b.add("polishforests.command.searching", "Szukam: %s…");
		b.add("polishforests.command.found", "Znaleziono: %s, odległość %s m: %s");
		b.add("polishforests.command.found_unconfirmed", "Znaleziono: %s, odległość %s m: %s (szukanie przerwane po %s s, "
				+ "więc może być bliższe miejsce)");
		b.add("polishforests.command.found_planned", "Znaleziono: %s, odległość %s m: %s (miejsce z planu: jego chunk nie jest "
				+ "wczytany, więc kopiec może stać kilka bloków dalej w tym chunku albo go nie być; powtórz polecenie na miejscu)");
		b.add("polishforests.command.not_found", "Nie znaleziono: %s w promieniu %s km");
		b.add("polishforests.command.here", "Tutaj: %s, grunt %s m n.p.m., podłoże %s, wody: %s, formy: %s");
		b.add("polishforests.command.not_poland", "Ta komenda działa tylko w świecie typu Polska");
		b.add("polishforests.command.vanilla_absent", "%s nie rośnie w świecie typu Domyślny + polskie lasy; "
				+ "lasy moda w nim: %s");
		b.add("polishforests.command.vanilla_no_zones", "Strefy są tylko w świecie typu Polska");
		b.add("polishforests.command.vanilla_no_target", "%s: tylko w świecie typu Polska; w tym typie świata: sea, river, beach");
		b.add("polishforests.command.vanilla_here", "Biom: %s (Domyślny + polskie lasy)");
		b.add("polishforests.command.vanilla_here_climate", "Temperatura tutaj: %s (z porą roku %s): %s; temperatura bazowa %s, %s");
		b.add("polishforests.command.vanilla_climate.snow", "śnieg");
		b.add("polishforests.command.vanilla_climate.rain", "deszcz");
		b.add("polishforests.command.vanilla_climate.column", "z biomu wanilii tej kolumny");
		b.add("polishforests.command.vanilla_climate.own", "własna biomu (chunk sprzed klimatu kolumn)");
		b.add("polishforests.command.vanilla_climate.vanilla", "biomu wanilii");
		b.add("polishforests.command.unknown_target", "Nieznany cel: %s. Lista celów: /polishforests list");
		b.add("polishforests.command.elevation_range", "teren %s–%s m n.p.m.");
		b.add("polishforests.command.highest_name", "najwyższy punkt w promieniu %s km");
		b.add("polishforests.command.highest_found", "najwyższy punkt (%s m n.p.m.)");
		b.add("polishforests.kind.landscape", "Krajobrazy");
		b.add("polishforests.kind.belt", "Piętra górskie");
		b.add("polishforests.kind.water", "Wody i mokradła");
		b.add("polishforests.kind.coast", "Wybrzeże morskie");
		b.add("polishforests.kind.landform", "Formy terenu");
		b.add("polishforests.kind.tatra", "Tatry");
		b.add("polishforests.kind.site", "Szczegóły Tatr");
		b.add("polishforests.kind.anthill", "Dno lasu");
		b.add("polishforests.command.no_tatra", "Ten świat nie ma Tatr (opcja Tatry była wyłączona przy jego tworzeniu)");
		b.add("polishforests.command.here_tatra", "Tatry: %s, skała: %s, %s m n.p.m. (Y %s)");
		b.add("polishforests.command.here_belt", "Piętro: %s (profil: %s)");
		b.add("polishforests.command.here_stand", "Drzewostan: %s, %s, skład: %s");
		b.add("polishforests.stand.managed", "gospodarczy");
		b.add("polishforests.stand.natural", "naturalny");
		b.add("polishforests.age.pole_stage", "drągowina");
		b.add("polishforests.age.mature", "dojrzały");
		b.add("polishforests.age.old_growth", "starodrzew");
		b.add("polishforests.composition.basic", "zgodny z siedliskiem");
		b.add("polishforests.composition.birch", "brzezina");
		b.add("polishforests.composition.pine_planted", "sośnina na siedlisku lasowym");
		b.add("polishforests.composition.spruce_planted", "świerczyna sadzona");
		b.add("polishforests.command.unknown_stand", "Nieznany typ drzewostanu: %s (birch, pine_planted, spruce_planted)");
		b.add("polishforests.command.vanilla_no_stands", "W tym typie świata find stand nie jest jeszcze dostępne");
		b.add("polishforests.command.here_detail", "Szczegół Tatr w pobliżu: %s, %s bloków stąd (%s, %s)");
		b.add("polishforests.belt.none", "brak");
		b.add("polishforests.belt.foothills", "pogórze");
		b.add("polishforests.belt.lower_montane", "regiel dolny");
		b.add("polishforests.belt.upper_montane", "regiel górny");
		b.add("polishforests.belt.subalpine", "piętro kosodrzewiny");
		b.add("polishforests.belt.alpine", "piętro halne");
		b.add("polishforests.belt.subnival", "piętro turni");
		b.add("polishforests.belt_profile.beskids", "Beskidy");
		b.add("polishforests.belt_profile.tatra", "Tatry");
		b.add("polishforests.belt_profile.blend", "Tatry i Podhale");
		b.add("polishforests.tatra_rock.none", "flisz i kamień");
		b.add("polishforests.tatra_rock.granite", "granit");
		b.add("polishforests.tatra_rock.crystalline", "gnejs (trzon krystaliczny)");
		b.add("polishforests.tatra_rock.limestone", "wapień");
		b.add("polishforests.tatra_rock.dolomite", "dolomit");
		b.add("polishforests.tatra_part.western_tatra", "Tatry Zachodnie");
		b.add("polishforests.tatra_part.high_tatra", "Tatry Wysokie");
		b.add("polishforests.tatra_part.belianske_tatra", "Tatry Bielskie");
		b.add("polishforests.tatra_part.regle", "regle (wapienne pogórze Tatr)");
		b.add("polishforests.tatra_part.subtatra_trough", "Rów Podtatrzański");
		b.add("polishforests.tatra_part.gubalowka_foothills", "Pogórze Gubałowskie");
		b.add("polishforests.tatra_part.podhale_basin", "Kotlina Podhalańska");
		b.add("polishforests.tatra_part.south_foot", "południowe podnóże Tatr");
		b.add("polishforests.tatra_part.foreland", "przedgórze za Podhalem (typu Gorców)");
		b.add("polishforests.kind.biome", "Biomy (find biome)");
		b.add("polishforests.kind.zone", "Strefy (find zone)");
		b.add("polishforests.command.unknown_biome", "Nieznany biom: %s. Lista biomów: /polishforests list");
		b.add("polishforests.command.unknown_zone", "Nieznana strefa: %s. Lista stref: /polishforests list");
		b.add("polishforests.command.not_in_mode", "Nie występuje w trybie „%2$s”: %1$s");
		b.add("polishforests.command.not_in_scale", "Nie występuje w skali rozgrywki: %s");
		b.add("polishforests.command.search_failed", "Szukanie nie powiodło się: %s (szczegóły w logu)");
		b.add("polishforests.command.search_timeout", "Przerwano szukanie: %s po %s s");
		b.add("polishforests.command.here_habitat", "Siedlisko: %s, STL %s, %s, strefa: %s, gleba: %s, DGW %s m, "
				+ "O %s, P %s, %s °C, drzewa: %s");
		b.add("polishforests.command.here_no_trees", "brak");
		b.add("polishforests.command.here_placeholder", "%s (zastępstwo do M3)");
		b.add("gamerule.polishforests.forest_fauna", "Pojawianie się leśnych zwierząt Polish Forests");
		b.add("polishforests.command.fauna", "Zwierzęta w promieniu %s bloków: %s");
		b.add("polishforests.command.fauna_none", "Brak zwierząt w promieniu %s bloków");
		b.add("polishforests.command.fauna_species", "%s: %s");
		b.add("polishforests.command.fauna_off", "Nowe leśne zwierzęta są wyłączone (reguła gry %s albo spawn_mobs)");
		b.add("polishforests.fauna.state.fleeing", "ucieka");
		b.add("polishforests.fauna.state.moving", "idzie");
		b.add("polishforests.fauna.state.grazing", "żeruje");
		b.add("polishforests.fauna.state.resting", "odpoczywa");
		b.add("polishforests.fauna.state.alert", "czuwa");
		b.add("polishforests.fauna.state.idle", "stoi");
		b.add("polishforests.command.fauna_groups", "  grupy: %s (wielkości %s); %s");
		b.add("polishforests.fauna.look.young", "młode");
		b.add("polishforests.fauna.look.summer_coat", "futro letnie");
		b.add("polishforests.fauna.look.winter_coat", "futro zimowe");
		b.add("polishforests.fauna.look.antlers_hard", "parostki wytarte");
		b.add("polishforests.fauna.look.antlers_velvet", "parostki w scypule");
		b.add("polishforests.fauna.look.antlers_cast", "parostki zrzucone");
		b.add("polishforests.fauna.look.antlers_none", "bez parostków");
		b.add("gamerule.polishforests.boar_rooting", "Dziki ryją ziemię Polish Forests");
		b.add("polishforests.fauna.state.rooting", "ryje");
		b.add("polishforests.fauna.state.wallowing", "tarza się w błocie");
		b.add("polishforests.fauna.look.boar_male", "odyniec");
		b.add("polishforests.fauna.look.sow", "locha");
		b.add("polishforests.fauna.state.climbing", "wspina się");
		b.add("polishforests.fauna.state.in_tree", "na drzewie");
		b.add("polishforests.fauna.look.red_morph", "ruda");
		b.add("polishforests.fauna.look.dark_morph", "ciemnobrązowa");
		b.add("polishforests.fauna.state.flying", "leci");
		b.add("polishforests.fauna.state.perched", "siedzi w koronie");
		b.add("polishforests.fauna.state.caching", "chowa żołądź");
		for (pl.polishforests.sound.ModSounds.Subtitle t : pl.polishforests.sound.ModSounds.subtitles()) {
			b.add(t.key(), t.polish());
		}
		b.add("gamerule.polishforests.forest_ambience", "Odgłosy lasu Polish Forests (ptaki, sowy, żaby)");
		b.add("modmenu.descriptionTranslation.polishforests", "Proceduralne krajobrazy Polski w skali 1:1 z przyrodniczo "
				+ "wiernymi lasami, florą i fauną oraz integracją z porami roku Serene Seasons.");
		// Lane DR, step DR3 of docs/05-m3-drzewa.md: the young stages of the managed stands (here, find stand).
		b.add("polishforests.age.clearcut", "zrąb");
		b.add("polishforests.age.plantation", "uprawa");
		b.add("polishforests.age.thicket", "młodnik");
	}

	@Override
	public String getName() {
		return "Polish Forests language (" + (polish ? "pl_pl" : "en_us") + ")";
	}

	static final class English extends ModLanguageProvider {
		English(FabricPackOutput output, CompletableFuture<HolderLookup.Provider> registries) {
			super(output, "en_us", registries);
		}
	}

	static final class Polish extends ModLanguageProvider {
		Polish(FabricPackOutput output, CompletableFuture<HolderLookup.Provider> registries) {
			super(output, "pl_pl", registries);
		}
	}

	/**
	 * Track W1, step W1S: the "Customize" screen of the world type "Default + Polish Forests" with its one switch, the mod
	 * soils ({@code W1WorldOptionsScreen}).
	 */
	private static void w1Options(TranslationBuilder b, boolean polish) {
		b.add("polishforests.w1_options.title", polish ? "Dostosowanie świata „Domyślny + polskie lasy”"
				: "Default + Polish Forests Customization");
		b.add("polishforests.w1_options.mod_soils", polish ? "Gleby moda" : "Mod Soils");
		b.add("polishforests.w1_options.mod_soils.on.tooltip", polish
				? "Pełne gleby Polish Forests pod lasami moda i na otwartym terenie: piaski pod borami, gliny i gleby brunatne "
						+ "pod grądami i buczynami, torf i mursz w olsach i borach bagiennych, mady w łęgach. Kształt terenu, "
						+ "budowle, pustynie, śnieg, morza i skały gór zostają jak w zwykłym świecie."
				: "The full soils of Polish Forests under the forests of the mod and on the open land: sands under the pine "
						+ "forests, loams and brown soils under the oak-hornbeam and beech forests, peat and muck in the alder "
						+ "carrs and bog woodlands, alluvial soils in the floodplain forests. The shape of the terrain, the "
						+ "structures, deserts, snow, seas and mountain rock stay vanilla.");
		b.add("polishforests.w1_options.mod_soils.off.tooltip", polish
				? "Tylko wierzchnia warstwa gleby w lasach moda, jak w światach utworzonych przed tą opcją."
				: "Only the top soil block in the forests of the mod, as in worlds made before this option.");
	}

	// Track DR, step DR2: the name of the aspen ({@code here}); the names of its blocks come from TreeTrunk, StrippedTrunk,
	// RootFlare and TreeFoliage.
	static {
		SPECIES.put("aspen", new String[] {"aspen", "osika"});
	}
}
