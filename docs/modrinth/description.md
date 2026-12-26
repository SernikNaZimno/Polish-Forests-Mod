![Polish Forests](https://raw.githubusercontent.com/SernikNaZimno/Polish-Forests-Mod/main/docs/logo/logo_horizontal.png)

**Polish Forests** turns Minecraft into an endless, procedural Poland: outwash plains and moraine uplands, meandering rivers with oxbow lakes, the Baltic coast with dunes and lagoons, the Beskids and the Tatras. Every column of the world gets a habitat from Polish phytosociology, and the habitat decides the biome, the soil and the plants. The forests are built tree by tree: trunks of varying thickness, a canopy and lower layers, young trees, shrubs, ground flora, moss, deadwood and roots, with the seasons changing the leaves.

> **Start a new world after updating.** Worlds made with an earlier version keep their terrain, but the forests of newly generated chunks differ from the old ones, so a seam can show where the two meet (see Known issues).

## Features

- **Three world types.** *Poland (1:1 Scale)* with real distances and heights, *Poland (Gameplay Scale)* with smaller landscapes and lower mountains for normal play, and *Default + Polish Forests*: the vanilla terrain, caves and structures, with the mod's forests in place of the vanilla ones. No biome there plants vanilla trees any more: every biome that had trees gets the mod's trees instead, from lone trees and copses on plains, meadows, savannas and groves to stands of the mod's forests in jungles, cherry groves and pale gardens, and all 18 forest types of the mod occur in this world (find them with `/polishforests find biome`). The option *Mod Soils* (on by default) also lays the full soils of the mod under its forests and on the open land there.
- **Landscapes of Poland.** Outwash plains with pine forests, moraine uplands with tunnel-valley lakes and kettle bogs, river valleys, foothills, the Beskids, and the Tatras with granite ridges, glacial cirques and valleys, tarns, waterfalls and the Podhale basin at their foot.
- **Rivers and the coast.** Three orders of rivers with meanders and oxbow lakes, valley floors with willow scrub, reedbeds and floodplain forests; beaches, foredunes, gray dunes with crowberry pine forest, cliffs and lagoons with river mouths.
- **38 habitat biomes.** Fresh, moist and dry pine forests, oak-hornbeam forests, lowland and montane beech forests, upland fir forest, montane spruce forest, ash-alder, elm-ash and willow-poplar floodplain forests, alder carrs, raised bogs and fens, dwarf pine scrub, alpine grassland, Tatra tarns and subnival rocks, and more.
- **18 forest types with a full forest structure.** A canopy, a lower tree layer, young trees, shrubs, ground flora, moss and leaf litter, deadwood and tree roots. Managed stands have one age class and no gaps; natural stands mix ages, with old trees, windthrows and gaps. Managed forests also have birch stands, and in the present-day mode pine stands on broadleaved sites and planted spruce stands; larch grows as an admixture of the canopy. In the *Poland* worlds about one in eight managed stands is in a young stage: a clear-cut with stumps, a plantation of saplings in rows, or a dense thicket.
- **Own trees and wood.** 21 tree species (new in 1.1: aspen in clonal groups and sessile oak beside pedunculate oak) and three shrubs with their own saplings. 15 new kinds of wood (oak, birch and spruce keep the vanilla wood) with logs, planks, stairs, slabs, fences, doors, trapdoors, shelves, signs, boats, boats with chests and more. Trunks are built of thin blocks that taper from the base to the branch tips, and old oaks, beeches and lindens grow root flares. Right click with an axe strips a trunk, and sneaking with an axe makes it thinner.
- **Smooth transitions.** Neighboring forests mix their species over tens of blocks, forest edges get a shrub mantle and a herb fringe, and the timberline thins out gradually.
- **Seasons.** The leaves of every species follow the calendar: spring flush, autumn colors, bare crowns in winter. It works with [Serene Seasons](https://modrinth.com/mod/serene-seasons) (optional) or with the mod's built-in calendar. A new world starts in late spring.
- **Animals and sound.** Four new animals live in the forests: roe deer, wild boar, red squirrel and Eurasian jay. Boars, roe deer and squirrels drop raw meat (boar meat, venison, squirrel) that you can cook; roe deer sometimes drop leather. The common frog is a new variant of the vanilla frog, which the mod also spawns by forest waters. Boars root up the ground. Boars are neutral and moderately aggressive: hit a boar and up to three grown boars of that sounder strike back once or twice (only once each in defence of a piglet) and then run off (a lone male defends only itself), and a sow with piglets charges if you come too close after her warning. The forests have birdsong (blackbird, chaffinch, robin, tits, cuckoo, goldcrest), tawny owls, woodpeckers and frogs. The sounds are synthesized for the mod. Red wood ants build mounds in pine forests, on their edges and in gaps.
- **Two vegetation modes.** *Natural vegetation* (default) or *present-day Poland* with about a third of the land forested, meadows, fallow fields and tree rows along streams.
- **Climate.** Temperature falls with altitude, so snow lies on the mountains and not on the lowlands.

## Settings, game rules and commands

**Customize screen** (*Customize* button when creating a Poland world):

| Setting | What it does |
|---|---|
| Scale | Real (1:1) or Gameplay-Friendly |
| Landscape | Natural Vegetation or Present-Day Poland |
| Managed Forests | Share of managed stands in the oak-hornbeam and pine forests (default 85%) |
| Region Size | Size of the landscape regions |
| Caves | Vanilla caves under the whole land (on by default); rivers, lakes and the sea keep a rock floor above them |
| Loose Cover | Thin (Gameplay): stone and ores 4-10 blocks under the lowland soil, the default; or Realistic: sand and clay tens of blocks deep |
| Tatras | Whether the Tatras rise in the mountain belt (on by default) |

The *Customize* screen of *Default + Polish Forests* has one setting, *Mod Soils* (on by default): the full soils of the mod under its forests and on the open land, with the vanilla shape of the terrain, or, switched off, only the top soil block in the forests. On a dedicated server it is always on.

**Game rules** (`/gamerule`):

- `polishforests:forest_fauna` (default true): whether the mod's animals and frogs spawn; animals already in the world stay.
- `polishforests:boar_aggression` (default true): whether boars strike back when hit and sows with piglets charge; off, boars behave as in 1.0 and never attack (on Peaceful they never attack either).
- `polishforests:boar_rooting` (default true): whether wild boars root up the ground (also off with `mob_griefing`).
- `polishforests:forest_ambience` (default true): forest sounds.

**Commands:**

- `/polishforests here`: the landscape, elevation, habitat, soil and stand where you stand. F3 shows the habitat too.
- `/polishforests list`: all search targets, biomes and zones.
- `/polishforests find <target>`, `find biome <id>`, `find zone <id>` and `find stand <type>` (birch, pine_planted, spruce_planted, clearcut, plantation, thicket): the nearest place of that kind (operators only). Targets include river, oxbow_lake, coastal_dunes, lagoon, peatland, tatra, cirque, tarn, waterfall, anthill and many more.
- `/polishforests elevation <from> <to>` and `/polishforests highest [km]` (operators only).
- `/polishforests fauna [radius]`: the animals around you by species and state (operators only).

## Requirements

- Minecraft 26.3, Fabric Loader 0.19.5 or newer, Java 25
- [Fabric API](https://modrinth.com/mod/fabric-api) 0.161.0 or newer, [GeckoLib](https://modrinth.com/mod/geckolib), [SmartBrainLib](https://modrinth.com/mod/smartbrainlib)
- Optional: [Serene Seasons](https://modrinth.com/mod/serene-seasons), [Snow Under Trees](https://modrinth.com/mod/snow-under-trees) (snow under tree crowns, see Compatibility). A new world starts in late spring; to match it with Serene Seasons, set `starting_sub_season = 3` and `sub_season_duration = 12` under `[time_settings]` in `config/sereneseasons/seasons.toml`.
- Recommended: [Sodium](https://modrinth.com/mod/sodium), [Lithium](https://modrinth.com/mod/lithium), [C2ME](https://modrinth.com/mod/c2me-fabric)

The mod is needed on both the server and the client.

## Recommended settings

- The 1:1 world is tall (up to Y 2031 over the Tatras), so it needs a lot of memory and lighting work. On a weaker computer use *Poland (Gameplay Scale)*.
- Install Sodium: the forests have many more blocks to draw than vanilla ones.
- Render distance 12-24 chunks; for distant views add Distant Horizons rather than raising the render distance (see Known issues).
- New chunks load more slowly than in the vanilla world. Pregenerate with [Chunky](https://modrinth.com/mod/chunky) if you want to fly over the land.

## Compatibility

- **Tree felling:** [FallingTree](https://modrinth.com/mod/fallingtree) and [Tree Harvester](https://modrinth.com/mod/tree-harvester) (both optional) fell the mod's trees whole with one cut: trunk, branches and root flares, never a neighboring tree, a shrub or the roots in the ground. Dead wood (lying logs, windthrows) is cut block by block. Cut-off leaves of the mod's trees fall within one to three seconds, while leaves a neighboring crown still holds stay. Thick wood gives logs, thin branches sticks, and young pole-stage trees only sticks, also when grown from the mod's saplings. The old trees have up to about 360 wood blocks, while FallingTree by default fells at most 100: raise `maxSize` and `maxScanSize` under `trees` in `config/fallingtree.json` (for example to 2048). Tree Harvester has no size limit; it wears the axe by 1 per wood block (`loseDurabilityModifier` in its config) and replants a sapling at the base.
- **Sodium, Lithium, C2ME, Serene Seasons, Mod Menu, Dynamic FPS, Nvidium:** tested together with the mod in all three world types, without crashes or errors from the mod. The other mods print some warnings of their own to the log.
- **Snow under trees:** [Snow Under Trees](https://modrinth.com/mod/snow-under-trees) (optional, in the modpack) lays snow under the crowns of the mod's trees while it snows, also in Serene Seasons' winter. It leaves the mod's ground flora and litter in place instead of covering them, as vanilla snowfall does in the open, so the snow lies on the bare ground, grass and moss between the plants. The modpack ships Serene Seasons 26.1.2.0.12 with Snow Under Trees 1.7.1. Snow Under Trees 1.7.1 needs Serene Seasons 26.1.2.0.11 or newer and crashes the game with older ones; with an older Serene Seasons (such as 26.1.2.0.7) use Snow Under Trees 1.7.
- **Distant Horizons 3.3.2:** in an automated test it generated its level-of-detail data for the mod's worlds without errors, but closing the world hung the test environment; leaving a world in normal play is not verified.
- **Iris and shaders:** not tested yet.

## Known issues

- `/locate structure` for a structure that is not near can freeze the server for 5-30 seconds.
- Without Sodium the frame rate in the new forests drops noticeably.
- New chunks load slower than in the 0.2.0 alphas (roughly 0.7-0.8 times the speed without caves, less with them), only slightly faster than in 1.0.0; the dense beech and oak-hornbeam forests take the longest. Pregenerating the world avoids this.
- In *Default + Polish Forests*, the ten forests new in 1.1 are not found by `/locate biome` (use `/polishforests find biome`), and where one of them replaces a non-forest biome, that biome's creatures and ores are missing on the patch (for example mountain goats and emeralds under dwarf pine scrub). With *Mod Soils* on, sand can show in the steep walls of savanna plateaus.
- In a managed stand in a young stage, `/polishforests here` names the stage also where old trees still stand.
- A charging boar may miss a player who stands one block higher, and it does not check the ground on the last blocks, so it can run into a hole or a fire. A hit on a piglet can bring up to three sows at once.
- Worlds made before 1.1: the new trees, forests and young stages appear only in newly generated chunks, so a seam can show where they meet older ones.
- Worlds made before 1.0: the terrain is the same, but where chunks generated before and after the update meet, the tree stand can change abruptly. Caves, the thin loose cover and the Tatras appear only in new worlds.
- Without the modpack config, Serene Seasons starts in another sub-season unless you set the two values above.
- Rarely, Serene Seasons can crash the client right after you leave a world (in its grass color code).
- In the first few days of a new world a few oaks, ashes, beeches and lindens still have bare or brownish crown parts; from about the fourth day all crowns are green.
- `/polishforests find waterfall`, `karst_spring` and `cave_mouth` can point to a place where the ground did not hold the detail, so there may be nothing there; try another one nearby.
- A frog that the mod spawned by forest waters disappears when you go far away and its chunk unloads, even if you fed or bred it; name it with a name tag (or leash it) to keep it.
- **High render distance:** with [Nvidium](https://modrinth.com/mod/nvidium) a render distance far above 32 chunks can leave holes in the terrain through which you see caves. Nvidium keeps the terrain within a fixed video memory budget and drops whole regions when the budget is full (its *Max gpu memory* setting); the worlds of this mod are 2 to 5 times taller than vanilla ones and fill it much sooner. The holes stay until you reload the chunks (F3+A). Very high render distances are also slow, because the server generates and ticks all those tall chunks. Keep the render distance at 12 to 24 chunks and use Distant Horizons for distant views, or turn Nvidium off when you play above 32 chunks.
- Distant Horizons: see Compatibility; Iris and shader packs have not been tested.
- Dedicated servers have not been tested yet.

## Roadmap

1.x continues with the rest of Poland: more tree species (wild pear and cherry), the north-eastern primeval forests, shrubs, fruits and mushrooms, the Sudetes, the Bieszczady and the Jura, more animals and birds, and farmland.

## License

Code: MIT. Textures, models, sounds and other assets: CC BY 4.0. The mod ships no Mojang assets; textures that derive from vanilla ones (for example planks) are computed on your computer from your own game. Source and issue tracker on [GitHub](https://github.com/SernikNaZimno/Polish-Forests-Mod).
