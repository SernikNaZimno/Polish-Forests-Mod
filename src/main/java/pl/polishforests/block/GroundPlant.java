package pl.polishforests.block;

import java.util.Locale;

/**
 * The herb layer and litter blocks of the vertical slice (step V12 of docs/04-pionowy-wycinek.md, decision PW-6 (a): the
 * own blocks of the herb layer before M4). Each is an entry of a block family, so a new species is a new constant and a
 * texture of {@code tools/art}: {@link BerryShrubBlock} (a dwarf shrub with fruit, {@code berries} as the server state
 * of PW-8 and the mossy underside of PW-7), {@link SeasonalPlantBlock} (a spring geophyte in beds of 1–4 like vanilla
 * wildflowers: the stem under the grass tint, the flower without it; the phases of the year are drawn by the client,
 * PW-8 (a), step V13), {@link GroundCoverBlock} (a litter of 1–4 segments like vanilla leaf litter, not tinted, with the
 * mossy underside), a tall fern of two blocks (vanilla {@code DoublePlantBlock}; green, brown from mid-autumn in V13) and,
 * since step F2, a herb of one block as a cross ({@link SeasonalHerbBlock}: sedges, iris, ferns, nettle) and, since step F5,
 * a climber on a trunk or a shrub ({@link ClimberBlock}: the hop), and since step C3 a herb of two blocks
 * ({@link SeasonalTallHerbBlock}: the tall nettle and the tall yellow iris).
 * The ids go into saved worlds and are frozen (PW-11): new constants only at the end.
 */
public enum GroundPlant {
	/** Bilberry (Vaccinium myrtillus): no thorns and no slowing down (decision M2-13), fruit to pick. */
	BILBERRY(Kind.BERRY_SHRUB),
	/** Wood anemone (Anemone nemorosa): carpets of the oak-hornbeam forest in spring. */
	WOOD_ANEMONE(Kind.SEASONAL),
	/** Liverleaf (Hepatica nobilis): tufts in the oak-hornbeam forest in early spring. */
	HEPATICA(Kind.SEASONAL),
	/** Scots pine needle litter: a rust-brown mat of 1–4 segments. */
	NEEDLE_LITTER(Kind.COVER),
	/** Bracken (Pteridium aquilinum): two blocks, the indicator of the mixed coniferous forest. */
	BRACKEN(Kind.TALL),
	/** Sweet woodruff (Galium odoratum): star-like leaf whorls of the fertile beech forest, white in May (step F1). */
	SWEET_WOODRUFF(Kind.SEASONAL),
	/** Hairy wood-rush (Luzula pilosa): evergreen tufts of the acid beech forest, flowering in April and May (step F1). */
	HAIRY_WOOD_RUSH(Kind.SEASONAL),
	/** Wood sorrel (Oxalis acetosella): trefoils of the beech and spruce forests, white flowers in April and May (step F1). */
	WOOD_SORREL(Kind.SEASONAL),
	/** Coralroot (Cardamine bulbifera): a spring geophyte of the fertile beech forest, lilac in May (step F1). */
	CORALROOT(Kind.SEASONAL),
	/** Marsh marigold (Caltha palustris): rosettes of round glossy leaves in the hollows of the alder forests, yellow in April and May (step F2). */
	MARSH_MARIGOLD(Kind.SEASONAL),
	/** Yellow iris (Iris pseudacorus): sword leaves by the water of the alder carr, yellow flowers in June (step F2). */
	YELLOW_IRIS(Kind.HERB),
	/** Tussock sedge (Carex elata, C. elongata, C. remota): the tussocks of the alder forests, spikes in May and June (step F2). */
	TUSSOCK_SEDGE(Kind.HERB),
	/** Marsh fern (Thelypteris palustris): the fern of the alder carr, fronds from May to October (step F2). */
	MARSH_FERN(Kind.HERB),
	/** Stinging nettle (Urtica dioica): the nitrophilous herb of the ash-alder and alder forests, flowering in summer (step F2). */
	NETTLE(Kind.HERB),
	/**
	 * Glandular toothwort (Dentaria glandulosa = Cardamine glanduligera): the spring geophyte of the Carpathian beech forest
	 * (Dentario glandulosae-Fagetum), nodding purple flowers in April and May, gone from June (step F3).
	 */
	GLANDULAR_TOOTHWORT(Kind.SEASONAL),
	/**
	 * White wood-rush (Luzula luzuloides): evergreen tufts of the acid Carpathian beech forest (Luzulo luzuloidis-Fagetum) and
	 * the fir forests, whitish flowers in June and July (step F3).
	 */
	WHITE_WOOD_RUSH(Kind.SEASONAL),
	/** Perennial honesty (Lunaria rediviva): the tall herb of the sycamore ravines (Lunario-Aceretum), lilac in May and June (step F3). */
	PERENNIAL_HONESTY(Kind.HERB),
	/**
	 * Reindeer lichen (Cladonia rangiferina, C. arbuscula, C. mitis): the gray-white cushions of the dry pine forest
	 * (Cladonio-Pinetum, 60–90% of the floor) and the heath, a litter of 1–4 segments (step F4; the {@code pale_moss_carpet}
	 * of M2).
	 */
	REINDEER_LICHEN(Kind.COVER),
	/** Heather (Calluna vulgaris): the evergreen dwarf shrub of the heath and the dry pine forest, purple in August and September (step F4; the {@code pink_petals} of M2). */
	HEATHER(Kind.SEASONAL),
	/** Crowberry (Empetrum nigrum): the evergreen mats of the coastal pine forest (Empetro nigri-Pinetum) and the raised bog, black berries from July (step F4). */
	CROWBERRY(Kind.SEASONAL),
	/** Bog bilberry (Vaccinium uliginosum): the blue-green dwarf shrub of the bog woodland, a dwarf shrub of the bilberry's family (step F4). */
	BOG_BILBERRY(Kind.BERRY_SHRUB),
	/** Labrador tea (Rhododendron tomentosum = Ledum palustre): the aromatic shrub of the bog woodland, white umbels in May and June (step F4). */
	LABRADOR_TEA(Kind.HERB),
	/** Purple moor-grass (Molinia caerulea): the tussocks of the moist pine forest (Molinio-Pinetum), the purple panicles from July (step F4). */
	PURPLE_MOOR_GRASS(Kind.HERB),
	/**
	 * Reed canary grass (Phalaris arundinacea): the tall grass of the willow floodplain forests, the osier scrub and the
	 * banks (Phalaridetum), the pale panicles in June and July, straw from late autumn (step F5).
	 */
	REED_CANARY_GRASS(Kind.HERB),
	/**
	 * Lesser celandine (Ficaria verna): the spring carpets of the elm-ash floodplain forest (Ficario-Ulmetum), glossy
	 * yellow stars in March and April, gone in June (step F5).
	 */
	LESSER_CELANDINE(Kind.SEASONAL),
	/**
	 * Wild garlic (Allium ursinum): the dense spring carpets of the fertile floodplain and beech forests, white umbels in
	 * late April and May, gone in June (step F5).
	 */
	WILD_GARLIC(Kind.SEASONAL),
	/**
	 * Hop (Humulus lupulus): the climber of the floodplain forests and the osier scrub on trunks and shrubs, a bine with
	 * three-lobed leaves from April, the pale green cones in August and September, dying back to its rootstock in November
	 * (step F5; {@link Kind#CLIMBER}).
	 */
	HOP(Kind.CLIMBER),
	/**
	 * Alpine coltsfoot (Homogyne alpina): the evergreen rosettes of small round leathery leaves of the montane spruce forest
	 * (Plagiothecio-Piceetum) and the dwarf pine scrub, purple flower heads in June and July (step F6).
	 */
	ALPINE_COLTSFOOT(Kind.SEASONAL),
	/**
	 * Hairy small-reed (Calamagrostis villosa): the loose, soft grass of the montane spruce forest and its gaps, often in
	 * large patches, pale panicles in July and August, straw until it lies under the snow (step F6).
	 */
	HAIRY_SMALL_REED(Kind.HERB),
	/**
	 * Alpine lady fern (Athyrium distentifolium): the fern of the gullies and the moist slopes of the upper montane belt
	 * (the gully tall herbs, Athyrietum distentifolii), fronds from late May, brown from mid-September (step F6).
	 */
	ALPINE_LADY_FERN(Kind.HERB),
	/**
	 * Butterbur (Petasites hybridus): the carpets of huge leaves of the gray alder forest along the mountain streams
	 * (Alnetum incanae), the pink flower spikes in March and April before the leaves (step F6).
	 */
	BUTTERBUR(Kind.HERB),
	/**
	 * Three-leaved rush (Juncus trifidus, sit skucina): the wiry tufts of the alpine grassland of the Tatra granite
	 * (Oreochloo-Juncetum trifidi), brown flower clusters in summer, rusty from September ("rudzenie" of the slopes; step TT3).
	 */
	THREE_LEAVED_RUSH(Kind.HERB),
	/** Two-rowed oreochloa (Oreochloa disticha, boimka dwurzędowa): low tufts of the granite grassland, purplish two-rowed spikes in June and July (step TT3). */
	TWO_ROWED_OREOCHLOA(Kind.HERB),
	/** Tatra moor-grass (Sesleria tatrae): the blue-green tufts of the limestone grassland, bluish spikes in May and June (step TT3). */
	TATRA_MOOR_GRASS(Kind.HERB),
	/** Variegated fescue (Festuca versicolor, kostrzewa pstra): the stiff tufts of the steep limestone grassland, spikes in July and August (step TT3). */
	VARIEGATED_FESCUE(Kind.HERB),
	/** Edelweiss (Leontopodium alpinum, szarotka alpejska): woolly gray rosettes of the limestone rocks, white woolly stars in July and August (step TT3). */
	EDELWEISS(Kind.SEASONAL),
	/** Clusius's gentian (Gentiana clusii, goryczka Clusiusa): leathery rosettes of the limestone grassland, large deep blue trumpets in June (step TT3). */
	CLUSIUS_GENTIAN(Kind.SEASONAL),
	/** Least willow (Salix herbacea, wierzba zielna): a creeping dwarf willow of the snowbeds, round glossy leaves from June to September (step TT3). */
	LEAST_WILLOW(Kind.SEASONAL),
	/**
	 * Rock lichens (Rhizocarpon geographicum, Umbilicaria): the yellow-green and gray crusts on the rocks of the subnival
	 * belt and the rock grasslands, a litter of 1–4 segments (step TT3).
	 */
	ROCK_LICHEN(Kind.COVER),
	/**
	 * Stinging nettle in its tall form (step C3, CP-D.10): two blocks like vanilla's large fern, the clumps of the floodplain
	 * and alder forests and of the tall herb fringes by the water (0.5-2 m in nature); the phases of the one-block
	 * {@link #NETTLE} ({@link #phases()}).
	 */
	TALL_NETTLE(Kind.TALL_HERB),
	/**
	 * Yellow iris in its tall form (step C3, CP-D.10): two blocks, the stands of sword leaves on the banks of the alder
	 * forests and of the herb fringes; the phases of the one-block {@link #YELLOW_IRIS} ({@link #phases()}).
	 */
	TALL_YELLOW_IRIS(Kind.TALL_HERB);

	/**
	 * The block family of an entry (not saved: the order may change). Step F2: {@link #HERB}, a single-block cross plant
	 * of the size of vanilla's short grass with baked colors (not tinted) and the seasonal looks of {@link SeasonalHerbBlock}.
	 * Step F5: {@link #CLIMBER}, a climber on the side of a trunk, a log or leaves ({@link ClimberBlock}: a plane on one face
	 * like vanilla's vine, baked colors, the seasonal looks of the herbs).
	 * Step C3: {@link #TALL_HERB}, a herb of two blocks ({@link SeasonalTallHerbBlock}: the lower and upper half of a double
	 * plant as vanilla's large fern, baked colors, the seasonal looks of its one-block form, {@link GroundPlant#phases()}).
	 */
	public enum Kind {
		BERRY_SHRUB, SEASONAL, COVER, TALL, HERB, CLIMBER, TALL_HERB
	}

	private final Kind kind;

	GroundPlant(Kind kind) {
		this.kind = kind;
	}

	public Kind kind() {
		return kind;
	}

	/** Block and item path, e.g. {@code wood_anemone}. */
	public String id() {
		return name().toLowerCase(Locale.ROOT);
	}

	/**
	 * The plant whose phases of the year ({@code GroundPhases}) this one shows: the one-block form for the tall forms of step
	 * C3 (both halves of a tall nettle look like a nettle in the same phase), else itself.
	 */
	public GroundPlant phases() {
		return switch (this) {
			case TALL_NETTLE -> NETTLE;
			case TALL_YELLOW_IRIS -> YELLOW_IRIS;
			default -> this;
		};
	}

	/**
	 * Step PD1 (B3-5 (b), docs/00 G.79): the one-block form a tall herb of step C3 takes under leaves or a log (the nettle,
	 * the yellow iris); the plant itself for every other plant.
	 */
	public GroundPlant oneBlockForm() {
		return switch (this) {
			case TALL_NETTLE -> NETTLE;
			case TALL_YELLOW_IRIS -> YELLOW_IRIS;
			default -> this;
		};
	}

	/** Whether the block is a double plant of two halves (the bracken, the tall forms of step C3). */
	public boolean doubleHigh() {
		return kind == Kind.TALL || kind == Kind.TALL_HERB;
	}

	/** Whether the block has the mossy underside (PW-7): the dwarf shrub and the litter of the pine forests. */
	public boolean mossy() {
		return kind == Kind.BERRY_SHRUB || kind == Kind.COVER;
	}
}
