# Changelog

Versions are published to Modrinth and GitHub Releases by the `Release` workflow. Alpha versions can change world generation: start a new world after updating.

## [Unreleased]

## [1.1.0]

The mod's trees now grow in every biome of the *Default + Polish Forests* world, the managed forests of the *Poland* worlds have clear-cuts, rows of planted trees and thickets, two new tree species join the forests, and the animals give meat and wild boars can fight back. Changes to world generation apply only to chunks generated after the update; chunks that already exist stay as they are, so a seam can show where old and new chunks meet. For the full result, start a new world.

### Changes since 1.0.0

- **The mod's trees in every biome of the *Default + Polish Forests* world.** No biome of this world grows vanilla trees any more, not even the jungles, mangrove swamps, savannas, cherry groves, pale gardens and dappled forests. Every biome that had vanilla trees gets the mod's trees instead: lone trees and copses on plains, meadows, savannas and snowy plains, and stands of the mod's forests in the wooded biomes (for example floodplain forest in jungles, oak-hornbeam forest in cherry groves and beech forest in pale gardens). Ice spikes, rivers, oceans and cave biomes stay treeless, and the terrain, caves and structures stay those of vanilla Minecraft.
- **Ten more forests in the *Default + Polish Forests* world:** Dry Pine Forest, Moist Pine Forest, Bog Woodland, Coastal Crowberry Pine Forest, Willow-Poplar Floodplain Forest, Ash-Alder Riparian Forest, Elm-Ash Floodplain Forest, Upland Fir and Beech Forest, Gray Alder Forest and Dwarf Pine Scrub. With them all 18 forest types of the mod occur in this world (eight in 1.0). They appear on the sites that suit them (along rivers, on the coast, in patches on plains and hills, dwarf pine on snowy slopes) and are found with `/polishforests find biome <id>` (see Known issues).
- **Aspen and sessile oak.** Two new tree species: aspen, which grows in small clonal groups in mixed pine, mixed and oak-hornbeam forests, and sessile oak, which takes the place of part of the oaks in mixed pine, mixed, oak-hornbeam and beech forests. Each has its own trunk, root flare, leaves and sapling blocks; aspen gives vanilla poplar wood and sessile oak vanilla oak wood. In autumn aspen turns golden and then reddish orange.
- **Clear-cuts, planted rows and thickets in managed forests** (the *Poland* worlds). About one in eight managed stands is now in a young stage: a clear-cut with stumps in the spacing of the felled trees, piles of branches and a group or two of old trees left standing; a plantation of young trees 1 to 3 blocks tall in straight rows, one species per row, with furrows of litter or needles between them; or a thicket, a dense stand of young trees 3 to 8 blocks tall. Beech and fir stands get nests of young trees instead of clear-cuts. `/polishforests find stand clearcut`, `plantation` and `thicket` lead to them, and `/polishforests here` shows the stage. Natural forests and the *Default + Polish Forests* world have none of these stages.
- **Meat.** Six new foods: Raw and Cooked Boar Meat, Raw and Cooked Venison and Raw and Cooked Squirrel. Grown wild boars drop 1 to 3 pieces, grown roe deer 1 to 2 pieces of venison and sometimes leather, and squirrels up to 1 piece; the young drop nothing. Looting adds more, and an animal killed by fire or with Fire Aspect drops cooked meat. Cook it in a furnace, smoker or on a campfire. All of it counts as meat for wolves.
- **Wild boars defend themselves.** A grown boar now strikes back once or twice at a player who hit it, and grown sows also defend the other animals of their sounder (at most three boars per hit, with the player within 20 blocks; in defence of a piglet each of them strikes only once); then they flee with the sounder as before. A sow with piglets still warns with a mock charge first; a player who then comes closer than 2.5 blocks gets a real charge with knockback. A lone male attacks only when hit itself, piglets never attack, and boars never attack other animals. The damage is 1.5 hearts on Normal and scales with the difficulty; on Peaceful boars never attack. The new game rule `polishforests:boar_aggression` (on by default) turns the attacks off: boars then behave as in 1.0.
- **Trunks, branches and roots join like fences.** Thin trunks, branches, roots and root flares now meet their neighbors at the face of the block, as fences do. The textures no longer lie inside each other at elbows, forks and root flares, and the outline you aim at and the collision are exactly what you see. Two trunks placed side by side join too when both are at least 6 pixels thick; thinner twigs join only along their own branch. The end of a beam reaches a wall in front of it, and the top of a post reaches the torch or lantern on it. Blocks and saved worlds do not change.
- **Thin lying trunks.** A thin trunk or branch lying on the ground (fallen logs, windthrows, the shoots of dwarf mountain pine, a rail placed against a post that stands on the ground) no longer floats in the middle of the block: it rests on the ground, and its outline and collision follow.
- **Serene Seasons and Snow Under Trees.** The modpack and the tested versions move to Serene Seasons 26.1.2.0.12 and Snow Under Trees 1.7.1. Snow Under Trees 1.7.1 needs Serene Seasons 26.1.2.0.11 or newer; with an older Serene Seasons keep Snow Under Trees 1.7.
- **Option *Mod Soils* in the *Default + Polish Forests* world.** A switch on the Customize screen of this world type, on by default for new worlds, lays the full soils of the mod under its forests and on the open land (sands under pine forests, loams and brown soils under oak-hornbeam and beech forests, peat and muck in alder carrs and bog woodlands, alluvial soils in floodplain forests) instead of only the top soil block. The shape of the terrain, caves, structures, deserts, snow, seas and mountain rock stay vanilla. With the switch off, and in worlds made before 1.1, only the top soil block changes, as in 1.0. On a dedicated server the option is always on.
- **Squirrels keep off drops.** A squirrel no longer climbs down or lets go of a trunk that stands over a drop (a canyon, a cave shaft, a cliff): it takes another side of the trunk, jumps to another tree or stays in the tree.
- **Less work per tree.** Planning the trees of a new chunk (stand, crowns, roots and tree shapes) takes about 40% less time, so new forest chunks load slightly faster. The trees and the worlds stay exactly the same.

### Known issues

- Where a new forest of the *Default + Polish Forests* world replaces a non-forest biome, that biome's creatures and ores are missing on the patch: no mountain goats or emeralds on the patches of dwarf pine scrub on snowy slopes, no llamas where upland fir forest covers windswept hills, and no horses or donkeys on the patches of pine forest on plains.
- The ten new forests of the *Default + Polish Forests* world cannot be found with `/locate biome`; use `/polishforests find biome <id>`.
- In a *Default + Polish Forests* world made before 1.1, `/polishforests find biome` searches by the forests of this version. In chunks that already existed it can lead to a place that still has another forest or none; `/polishforests here` shows what really grows there.
- New chunks still load more slowly than in the 0.2.0 alphas, only slightly faster than in 1.0.0. The dense broadleaved forests (lowland beech and oak-hornbeam) take the longest. Pre-generating the world (for example with Chunky) avoids this.
- With *Mod Soils* on, sand can show in the steep walls of savanna plateaus and windswept savannas, where vanilla has dirt.
- In a managed stand in a young stage, `/polishforests here` names the stage also where old trees still stand: between the nests of young beeches and firs, in the groups of trees left on a clear-cut and along water.
- A charging boar may fail to hit a player who stands one block higher. A hit on a grown boar of a sounder can bring up to three boars at once with one or two strikes each, which hurts on Hard. A boar rushing at close range does not check the ground, so it can run into a hole or a fire. Armor with Thorns that hurts a charging sow can make up to two more sows attack.
- A thin trunk placed sideways on a lying trunk, with no ground below it, stays in the middle of its block and joins the lying one with a step.
- The known issues of 1.0.0 that are not mentioned above still apply, for example the lower frame rate without Sodium and the freeze of a faraway `/locate structure`.

## [1.0.0]

First stable release. The world, the forests, the wood, the animals and the seasons are complete enough to play. Existing identifiers of blocks, items, entities, biomes and world settings are frozen for the whole 1.x line: later versions only add new ones.

**Older worlds.** Terrain never changes in an existing world, and chunks that were already generated stay as they are. New chunks of an older world get the forests of this version, so you can see a seam in the stands (tree species, layers, ground flora) along the border between old and new chunks. Caves, the thin loose cover and the Tatras exist only in worlds created with this version. For the full result, start a new world.

### What is in this version

- **Three world types:** Poland (1:1 Scale), Poland (Gameplay Scale) and *Default + Polish Forests*, which keeps the terrain, caves, structures and biomes of vanilla Minecraft and replaces the vanilla forests with forests of the mod. Plains and meadows get lone trees and small copses of the mod's species, and groves get the mod's spruces; the large meadow oaks with bee nests stay.
- **38 habitat biomes**, among them **18 forest types**, each forest with its own stand: a canopy, a lower tree layer, young trees, shrubs, ground flora, moss, litter and dead wood. Natural stands mix ages and have gaps; managed stands are even-aged.
- **The Tatras** in both scales: a high rocky range with valleys, cirques, tarns, pinnacles, gullies, scree, waterfalls and karst springs, altitudinal belts with stone pine and larch, the Podhale basin and a Gorce-like foothill ridge. In the 1:1 world the peaks reach about 2,500 m (build height up to Y 2031). Option *Tatras* on the Customize screen (on by default).
- **19 tree species** of the mod, built of thin trunk blocks, with their own saplings, and **15 new kinds of wood** (oak, birch and spruce keep the vanilla wood) with a full set: logs, stripped logs, wood, planks, stairs, slabs, fences, fence gates, pressure plates, buttons, doors, trapdoors, shelves, signs, hanging signs, boats and chest boats. Textures that derive from vanilla ones are computed on your computer from the game's own files; the mod does not contain vanilla textures.
- **Four new animals:** roe deer, wild boar, red squirrel and Eurasian jay, and the common frog, a new variant of the vanilla frog that the mod also spawns near water in its forests. They follow a daily rhythm, change with the seasons and react to a running player; boars root up the ground (game rule `polishforests:boar_rooting`; `mob_griefing` off stops it too); squirrels climb trunks; jays raise the alarm. Game rule `polishforests:forest_fauna` stops the spawning of the mod's animals and frogs.
- **Forest sound** by biome, season and time of day (game rule `polishforests:forest_ambience`), with sounds made for the mod.
- **Managed stand types:** managed forests now have birch stands, and in the present-day mode also pine stands on broadleaved sites and planted spruce stands outside the natural range of spruce. Larch grows as an admixture of the canopy outside the Tatras too.
- **Red wood ant mounds** in pine forests (on edges, in gaps and in light old stands) and more ground flora, among them two-block tall nettle and yellow iris.
- **Commands:** `/polishforests find <target>`, `find biome <id>`, `find zone <id>`, `find stand <type>`, `elevation`, `highest` and `fauna [radius]` (operators, permission level 2), and for everyone `list` and `here`. F3 shows the habitat.
- **Requires** Minecraft 26.3, Fabric Loader 0.19.5 or newer, Java 25, Fabric API 0.161.0 or newer, GeckoLib and SmartBrainLib. Optional: Serene Seasons, Snow Under Trees, FallingTree, Tree Harvester; recommended: Sodium, Lithium, C2ME, and Chunky for pre-generation. FallingTree stops at 100 blocks by default, which is too small for old trees: raise `maxSize` and `maxScanSize`.

### Changes since 0.2.0-alpha.2

- **Caves.** New worlds have the caves of vanilla Minecraft under the whole land: cheese caves, spaghetti and noodle caves, pillars, cave entrances in the forest, caves and ravines of the vanilla carvers, underground lakes and lava deep down, at about the same depths below the surface as under vanilla plains. Rivers, lakes and the sea keep a rock floor above the caves, so they never drain into them. The *Caves* option on the Customize screen turns them off; worlds created before this version stay without caves, also in newly generated chunks, so there is no seam.
- **New worlds start in late spring** (May), with the forest in full leaf: the built-in calendar starts there, and the modpack sets Serene Seasons to the same start (`starting_sub_season = 3`, 12 days per sub-season). Without the modpack, set these two values in `config/sereneseasons/seasons.toml`. Worlds of earlier versions without Serene Seasons move two sub-seasons forward once.
- **Wider forest transitions.** Fresh pine, mixed pine, mixed and oak-hornbeam forests now blend their tree species, lower layers and ground flora over about 50 blocks in the 1:1 world and 25 blocks in the gameplay world, following the shape of the border.
- **Stone closer to the surface in the lowlands.** New worlds have a thin loose cover: under the soil only a few blocks of sand, clay, alluvium or mud (4–10 blocks in all, varying smoothly), then stone with its ores. River banks, dunes and cliffs never show stone in their sides; foothills and mountains are unchanged. The *Loose Cover* option on the Customize screen switches back to the realistic cover (sand and clay tens of blocks deep). Worlds created before this version keep the realistic cover, also in newly generated chunks, so there is no seam.
- **No band of vanilla stand-in trees by the new forests.** Narrow strips and patches of other lowland forests inside the oak-hornbeam, pine and mixed forests (for example the ash-alder belt of a stream) now grow the trees of the surrounding forest, and canopy stand-ins of the nine species with own models nearby grow as the mod's own trees. Larger alder carrs and floodplain forests keep their own trees beyond a mixed edge.
- **Tree roots.** Old oaks, beeches and lindens of the new forests grow root flares at the trunk base: buttresses that climb the foot of the trunk and slope down into the ground (fewer on maples and ashes, long flat surface roots on spruces, a small widening on old pines); mature trees have one or two. They belong to the tree. Under every tree of the new forests a root system grows in the soil, two to six blocks deep, with rooted dirt around it, which you find when digging and see in steep banks; under an open space it ends in hanging roots. The roots of windthrows stand up with their root plates. New blocks: a root flare for each of the nine species and the tree root.
- **Axe work on thin trunks.** Right click with an axe strips a trunk or branch of the mod's trees, keeping its thickness and direction; there is a stripped trunk for each of the nine species. Right click while sneaking makes a trunk 1 pixel thinner, down to the thinnest, with the stripping sound and 1 point of axe durability. The crosshair outline and the collision of trunks now follow what is drawn: no outlines reaching into the air at branch tips and elbows, and the thinnest lying twigs no longer stop you. FallingTree and Tree Harvester fell stripped trees too.
- **The Customize screen fits a small window again.** The explanations below the buttons moved into tooltips, so the Scale button no longer slides off the top of the screen at the default window size.

### Compatibility

The recommended modpack (Sodium, Lithium, C2ME, Serene Seasons, FallingTree, Mod Menu, Dynamic FPS, Nvidium and the rest of its mods) ran with the mod in automated tests in all three world types, without crashes or errors from the mod. FallingTree and Tree Harvester fell the mod's trees whole.

**Snow under trees:** [Snow Under Trees](https://modrinth.com/mod/snow-under-trees) (optional, now in the modpack) lays snow under the crowns of the mod's trees while it snows, also in Serene Seasons' winter. It leaves the mod's ground flora and litter in place instead of covering them, as vanilla snowfall does in the open, so the snow lies on the bare ground, grass and moss between the plants. With Serene Seasons 26.1.2.0.7 (the version in the modpack) use Snow Under Trees 1.7; its version 1.7.1 needs Serene Seasons 26.1.2.0.11 or newer and crashes the game with older ones.

### Known issues

- A `/locate structure` for a structure that is not near you can freeze the server for 5 to 30 seconds (vanilla search).
- Without [Sodium](https://modrinth.com/mod/sodium) the frame rate in the new forests drops noticeably. The 1:1 world reaches build height Y 2031 and needs much memory: on a weaker computer use the Gameplay Scale.
- New chunks load more slowly than in 0.2.0-alpha.2: about 0.7 to 0.8 times the speed in forests without caves, and about 0.4 to 0.6 times with caves in the 1:1 world. Pre-generating the world (for example with Chunky) avoids this.
- Without the modpack, Serene Seasons starts in another sub-season: set `starting_sub_season = 3` and `sub_season_duration = 12` in `config/sereneseasons/seasons.toml`.
- Rarely, Serene Seasons can crash the client right after you leave a world (in its grass color code).
- In the first few days of a new world a few oaks, ashes, beeches and lindens still have bare or brownish crown parts; from about the fourth day all crowns are green.
- `/polishforests find waterfall`, `karst_spring` and `cave_mouth` can point to a place where the ground did not hold the detail, so there may be nothing there; try another one nearby.
- A frog that the mod spawned by forest waters disappears when you go far away and its chunk unloads, even if you fed or bred it; name it with a name tag (or leash it) to keep it.
- With [Nvidium](https://modrinth.com/mod/nvidium) a render distance far above 32 chunks can leave holes in the terrain through which you see caves. Nvidium keeps the terrain within a fixed video memory budget and drops whole regions when the budget is full (its *Max gpu memory* setting); the worlds of this mod are 2 to 5 times taller than vanilla ones and fill it much sooner. The holes stay until you reload the chunks (F3+A). Very high render distances are also slow, because the server generates and ticks all those tall chunks. Keep the render distance at 12 to 24 chunks and use Distant Horizons for distant views, or turn Nvidium off when you play above 32 chunks.
- Distant Horizons 3.3.2 generated its level-of-detail data for the mod's worlds without errors in an automated test, but closing the world hung the test environment; how it behaves when you leave a world in normal play is not verified. Iris and shader packs have not been tested. A dedicated server has not been tested yet.

## [0.2.0-alpha.2]

The mod's own trees grow in the oak-hornbeam and pine forests. Tree generation has changed: start a new world.

- **Nine tree species** with their own trunks, bark, leaves and saplings: Scots pine, Norway spruce, birch, pedunculate oak, hornbeam, small-leaved linden, European beech, European ash and Norway maple.
- **Trunks of varying thickness.** Trees are built from thin trunk blocks that taper from the base to the tips of the branches. Each species has its own crown shape: pines with high, open crowns and an orange upper trunk, oaks with broad forked crowns, spruces with narrow cones.
- **Real forest structure** in oak-hornbeam forests, fresh and mixed pine forests and mixed forests: a canopy, a lower tree layer, young trees and shrubs (hazel, alder buckthorn, rowan). Other forests still use vanilla stand-in trees.
- **Managed and natural forests.** Managed stands have one age class and no gaps; natural stands mix ages, with old trees and gaps in the canopy. The *Managed Forests* slider (default 85%) now works.
- **Seasonal leaves** for every species, with Serene Seasons or with the built-in calendar: spring flush, autumn colors, and in winter deciduous crowns take the gray-brown color of bare twigs. Young oaks, hornbeams and beeches keep dry brown leaves through the winter.
- **Saplings** of all nine species grow into a young tree (12–17 blocks). Scots pine wood set: log, wood, stripped log and wood, planks.
- **Smoother textures** for bark and leaves.

Known issues:
- New worlds start in early spring, so deciduous forests are leafless for the first days. The next version starts in late spring.
- The new forests are heavier to draw. With [Sodium](https://modrinth.com/mod/sodium) the frame rate stays about the same as before; without it, it drops noticeably. Chunks in the new forests load about 20% slower.

## [0.2.0-alpha.1]

First public alpha. World generation of Poland is complete; the forests still use vanilla tree models until the next milestones.

- Two world types: **Poland (1:1 Scale)** (real distances and heights) and **Poland (Gameplay Scale)** (smaller landscapes, lower mountains).
- Landscapes: outwash plains, moraine uplands with tunnel-valley lakes and kettle bogs, old glacial plains, foothills and the Beskids with rare great massifs up to about 1,725 m.
- Rivers in three orders with meanders, oxbow lakes and smooth valleys; a Baltic coast with beaches, foredunes, gray dunes, cliffs and lagoons.
- 36 habitat biomes of Polish vegetation (pine forests, oak-hornbeam forests, beech forests, floodplain forests, alder carrs, bogs, montane spruce forest, dwarf pine, alpine grassland and more), with soils, bank shelves, reedbeds and willow scrub along rivers.
- Smooth transitions between biomes: mixed tree species, forest mantles and fringes, a gradual timberline.
- Two vegetation modes: natural vegetation (default) and present-day Poland (about a third forest, meadows, fallow fields, tree rows).
- Temperature falls with altitude (0.55 °C per 100 m); works with Serene Seasons (optional).
- Commands: `/polishforests find`, `find biome`, `find zone`, `here`, `elevation`, `highest`; habitat info in F3.
