#!/usr/bin/env python3
"""Chooses the tests a change needs from the files it touches (the test map, docs/mapa-testow.md).

Usage: python tools/dev/test_plan.py [base] [--end] [--list]
  base    commit to compare with (default HEAD: only the uncommitted changes); the working tree and untracked files
          always count, so 'test_plan.py <commit before the step>' covers the whole step so far
  --end   the plan for the end of a step (full 'test' once instead of 'fastTest', the mod-pack determinism run)
  --list  print the map itself and exit

The map is coarse on purpose: a file matches every rule whose prefix it starts with, and an unknown file under src/
selects everything (safe side). Indirect effects (a shared salt or random source, registry order, a mixin touching
generation) are what the full 'test' and the determinism run at the end of the step are for.
"""
import subprocess
import sys

# (path prefix, areas). Areas are keys of TESTS.
MAP = [
    ('docs/', []),
    ('tools/art/', ['art']),
    ('tools/fauna/', ['art', 'fauna']),
    ('tools/sound/', ['sound']),
    ('tools/', []),
    # Batch RC2 of the 1.1 plan: the modpack file itself, started as a launcher does it.
    ('tools/build_mrpack.py', ['pack']),
    ('tools/modpack/', ['pack']),
    ('tools/dev/pack_instance.py', ['pack']),
    ('.dev-handoff/', []),
    ('src/main/java/pl/polishforests/worldgen/landscape/', ['unit', 'terrain', 'tatra', 'generation']),
    ('src/main/java/pl/polishforests/worldgen/chunk/', ['unit', 'terrain', 'tatra', 'generation', 'vanilla_world']),
    ('src/main/java/pl/polishforests/worldgen/surface/', ['unit', 'terrain', 'tatra', 'generation']),
    ('src/main/java/pl/polishforests/worldgen/cave/', ['unit', 'terrain', 'tatra', 'generation', 'caves']),
    ('src/main/java/pl/polishforests/climate/', ['unit', 'terrain', 'generation', 'seasons', 'vanilla_world']),
    ('src/main/resources/data/polishforests/worldgen/', ['unit', 'terrain', 'tatra', 'generation']),
    ('src/main/resources/data/polishforests/dimension_type/', ['unit', 'terrain', 'generation']),
    ('src/main/java/pl/polishforests/worldgen/feature/', ['unit', 'generation', 'norms', 'vanilla_world', 'stand']),
    # Step TT6: the Tatra details (waterfalls, springs, cave mouths, huts, boulders) work only in the Tatras of the Poland worlds.
    ('src/main/java/pl/polishforests/worldgen/feature/tatra/', ['unit', 'generation', 'tatra']),
    ('src/main/java/pl/polishforests/worldgen/feature/TatraDetailsFeature', ['unit', 'generation', 'tatra']),
    ('src/main/java/pl/polishforests/worldgen/vanilla/', ['unit', 'generation', 'vanilla_world']),
    ('src/main/java/pl/polishforests/worldgen/tree/', ['unit', 'generation', 'norms', 'stand']),
    ('src/main/java/pl/polishforests/worldgen/habitat/', ['unit', 'generation', 'norms']),
    ('src/main/java/pl/polishforests/worldgen/norms/', ['unit', 'norms']),
    ('src/main/java/pl/polishforests/worldgen/', ['unit', 'terrain', 'generation', 'norms']),
    ('src/main/generated/data/polishforests/worldgen/', ['unit', 'generation', 'norms']),
    ('src/main/java/pl/polishforests/block/', ['unit', 'blocks']),
    ('src/main/java/pl/polishforests/entity/', ['unit', 'blocks', 'fauna']),
    ('src/main/generated/', ['unit', 'blocks', 'datagen']),
    ('src/main/java/pl/polishforests/season/', ['unit', 'seasons']),
    ('src/main/java/pl/polishforests/command/', ['unit', 'ui']),
    ('src/main/java/pl/polishforests/mixin/', ['unit', 'mixins', 'generation', 'vanilla_world']),
    ('src/main/java/pl/polishforests/compat/', ['unit', 'mixins']),
    # Batch P6 of the 1.0 plan: the creative tab (F1), Snow Under Trees (F3), dead wood resting on the ground (F2).
    ('src/main/java/pl/polishforests/item/', ['unit', 'blocks', 'ui']),
    ('src/main/java/pl/polishforests/compat/SnowUnderTrees', ['unit', 'mixins', 'snow_under_trees']),
    ('src/main/java/pl/polishforests/worldgen/tree/Deadwood', ['unit', 'generation', 'norms', 'stand', 'deadwood']),
    ('src/main/java/pl/polishforests/worldgen/feature/DeadwoodFeature', ['unit', 'generation', 'norms', 'stand', 'deadwood']),
    ('src/main/resources/assets/', ['render']),
    ('src/client/', ['unit', 'render']),
    # Step FA1: the fauna (animal base, spawners, renderers, the fauna game test and tools/fauna).
    ('src/client/java/pl/polishforests/client/entity/', ['unit', 'render', 'fauna']),
    # Step FA4: the forest ambience, the sounds of tools/sound and the common frog.
    ('src/main/java/pl/polishforests/sound/', ['unit', 'sound', 'fauna']),
    ('src/main/resources/assets/polishforests/sounds', ['sound']),
    ('src/main/resources/data/polishforests/frog_variant/', ['unit', 'sound']),
    ('src/main/java/pl/polishforests/entity/spawn/FrogSpawner', ['unit', 'fauna', 'sound']),
    ('src/main/java/pl/polishforests/mixin/FrogSoundMixin', ['unit', 'mixins', 'sound']),
    ('src/main/java/pl/polishforests/mixin/MobPersistenceMixin', ['unit', 'mixins', 'sound']),
    ('src/gametest/java/pl/polishforests/gametest/FaunaSound', ['gametest_code', 'sound']),
    ('src/gametest/', ['gametest_code']),
    ('src/gametest/java/pl/polishforests/gametest/TatraClientGameTest', ['gametest_code', 'tatra']),
    ('src/gametest/java/pl/polishforests/gametest/Fauna', ['gametest_code', 'fauna']),
    # Step FA6: the trials of the animals in their own classes (BoarTrials, SquirrelTrials, JayTrials) belong to the fauna test.
    ('src/gametest/java/pl/polishforests/gametest/BoarTrials', ['gametest_code', 'fauna']),
    ('src/gametest/java/pl/polishforests/gametest/SquirrelTrials', ['gametest_code', 'fauna']),
    ('src/gametest/java/pl/polishforests/gametest/JayTrials', ['gametest_code', 'fauna']),
    ('src/gametest/java/pl/polishforests/gametest/TatraDetailsCheck', ['gametest_code', 'tatra']),
    ('src/gametest/java/pl/polishforests/gametest/SnowUnderTreesSamples', ['gametest_code', 'snow_under_trees']),
    ('src/gametest/java/pl/polishforests/gametest/DeadwoodSamples', ['gametest_code', 'deadwood']),
    ('src/test/', ['unit']),
    # Step DR0 (docs/05-m3-drzewa.md): the card by verdicts, the tests of the tree stand and the areas of the determinism test.
    ('src/test/resources/stand_census_verdicts', ['unit', 'stand']),
    ('src/test/resources/slice_plots', ['unit', 'norms']),
    ('src/test/java/pl/polishforests/worldgen/feature/plan/', ['unit', 'stand']),
    ('src/test/java/pl/polishforests/gametest/DeterminismWindowsTest', ['unit', 'generation']),
    ('src/gametest/java/pl/polishforests/gametest/TerrainBlocks', ['gametest_code', 'generation']),
    # Step DR4a (1.0, DP-208): the W1 windows of the determinism test.
    ('src/gametest/java/pl/polishforests/gametest/W1Windows', ['gametest_code', 'vanilla_world']),
    ('src/test/java/pl/polishforests/gametest/W1WindowsTest', ['vanilla_world']),
    # Step DR4L (1.0, DR4-lite): the open-land palette test of the W1 plains, meadows and groves.
    ('src/test/java/pl/polishforests/worldgen/feature/plan/W1OpenLandPaletteTest', ['unit', 'stand', 'vanilla_world']),
    # Step HG2 (1.0): frogs out of the save on chunk unload (S-1), the language parity test (R-10).
    ('src/main/java/pl/polishforests/mixin/PersistentEntitySectionManagerMixin', ['unit', 'mixins', 'fauna', 'sound']),
    ('src/main/generated/assets/polishforests/lang/', ['unit', 'blocks', 'datagen', 'lang']),
    ('src/client/java/pl/polishforests/client/datagen/ModLanguageProvider', ['unit', 'datagen', 'lang']),
    ('src/test/java/pl/polishforests/LanguageParityTest', ['unit', 'lang']),
    ('tools/norms/', ['norms_tools']),
    # Step TT1: the Tatra tests and the golden Tatra file.
    ('src/test/java/pl/polishforests/worldgen/landscape/GoldenTatra', ['unit', 'tatra']),
    ('src/test/java/pl/polishforests/worldgen/landscape/Tatra', ['unit', 'tatra']),
    ('src/test/java/pl/polishforests/worldgen/feature/tatra/', ['unit', 'tatra']),
    ('src/test/java/pl/polishforests/worldgen/landscape/DetailPlans', ['unit', 'tatra']),
    ('src/test/resources/golden_terrain_tatra', ['unit', 'tatra']),
    ('src/main/resources/', ['unit', 'mixins']),
    # Batch Q3 of the 1.1 plan: the census of the young stages (DR3). Batch Q4: the W1 options screen and soil census back
    # with step W1S2 (docs/00 I.35); the game test watchdog (step H2) is part of every client game test.
    ('src/client/java/pl/polishforests/client/screen/W1', ['unit', 'vanilla_world', 'ui']),
    ('src/gametest/java/pl/polishforests/gametest/W1SoilCensus', ['gametest_code', 'vanilla_world']),
    ('src/gametest/java/pl/polishforests/gametest/YoungStandCensus', ['gametest_code', 'stand', 'norms']),
    # Batch RC2 of the 1.1 plan (R-13): worlds of an older version; everything whose names or fields the saves hold.
    ('src/gametest/java/pl/polishforests/gametest/OldWorld', ['gametest_code', 'old_world']),
    ('src/test/java/pl/polishforests/gametest/OldWorld', ['old_world']),
    ('tools/dev/old_world.init.gradle', ['old_world']),
    ('src/test/resources/registry_snapshot', ['unit', 'blocks', 'old_world']),
    ('src/main/java/pl/polishforests/worldgen/vanilla/W1Options', ['unit', 'generation', 'vanilla_world', 'old_world']),
    ('src/main/java/pl/polishforests/worldgen/chunk/PolandSettings', ['unit', 'terrain', 'tatra', 'generation', 'vanilla_world', 'old_world']),
    # DP-225: the habitats saved with a chunk of terrain only, and the world that computes those of an older version again.
    ('src/main/java/pl/polishforests/worldgen/chunk/ChunkHabitats', ['unit', 'terrain', 'tatra', 'generation', 'vanilla_world', 'old_world']),
    ('src/main/java/pl/polishforests/worldgen/vanilla/VanillaForestWorld', ['unit', 'generation', 'vanilla_world', 'old_world']),
    ('src/main/java/pl/polishforests/mixin/ChunkGeneratorVanillaForestsMixin', ['unit', 'generation', 'vanilla_world', 'mixins', 'old_world']),
    ('build.gradle', ['unit', 'mixins']),
    ('settings.gradle', ['unit', 'mixins']),
    ('gradle', ['unit', 'mixins']),
]

# area -> (during a step, at the end of the step). Commands are run from the repository root.
TESTS = {
    'unit': (['tools/dev/run-tests --reuse fastTest'], ['tools/dev/run-tests test   # full set, once']),
    'terrain': (["./gradlew test --tests '*GoldenTerrainTest*'   # terrain unchanged unless the step says so"], []),
    'tatra': (["./gradlew test --tests '*GoldenTatraTest*' --tests '*TatraIsolationTest*' --tests '*TatraReliefTest*' --tests '*TatraRiverTest*'   # Tatra golden file, KT-1 isolation, relief and rivers (step TT1)"],
              ['./gradlew runClientGameTest -Pgametest=tatra   # build/tatra/report.txt']),
    'generation': (['./gradlew runClientGameTest -Pgametest=determinism   # same seed = same blocks, any chunk order (DR0: 17 areas per scale, DeterminismWindowsTest; a step of the tree stand of M3 adds -PdeterminismStepZones -PdeterminismStepStands -PdeterminismReference=<before>/plain.txt, zone S since DR1; the young stages of DR3 -PdeterminismStepYoung, zone Y)',
                    './gradlew runClientGameTest -Pgametest=determinism -Pscales=<scale> -Psites=<areas> [-Pmodes=natural|present_day] -PdeterminismReference=<full plain.txt>   # narrow run of a step that must not change the world (step DR-R): 0 differences; W1 windows take no neighbors along (DP-284)'],
                   ['./gradlew runClientGameTest -Pgametest=determinism -Poptimization -PdeterminismReference=<copy>/plain.txt   # C2ME, see BRIEF']),
    'norms': (['./gradlew runClientGameTest -Pgametest=slice -Psites=none   # norms card, about 25 min (DR1: 11134 rows, 245 out; plots in a stand of a composition type go to the column of the type)',
               './gradlew runClientGameTest -Pgametest=slice -Psites=none -PnormsForests=<biome id>[,transect]   # card of one forest, about 5 min (step DR0)',
               'python tools/norms/table.py build/norms/karta-norm.csv --compare docs/wycinek/dr1/karta-norm-dr1.csv --fail-on-new [--allow-forests <prefix>[,transect]]   # by verdicts (DP-118, DP-207), new and vanished out by forest (base since DR1, DP-216)'],
              []),
    'stand': (["./gradlew test --tests '*StandPlanHashTest*' --tests '*ChanceCeilingTest*' --tests '*StandStructureCensusTest*' --tests '*ForestCompletenessTest*' --tests '*SpeciesCompletenessTest*' --tests '*StandCompositionDr1Test*' --tests '*SpeciesRangeRampFeasibilityTest*' --tests '*StandDr2Test*' --tests '*SpeciesTraitsTest*' --tests '*YoungStandPlanTest*' --tests '*PlantationPlanTest*' --tests '*YoungStandTargetsTest*' --tests '*TreeShapePlanDrrTest*' --tests '*CrownTerritoriesDrrTest*' --tests '*RootPlanDrrTest*' --tests '*EcotoneProvableDrrTest*' --tests '*StandMapCacheTest*'   # plan hash, chance ceilings (M3-20), structure census, completeness (step DR0); composition types, larch admixture and its range ramp (step DR1); aspen clonal groups, oak split and the sessile oak range field, species traits table and the ZM-8 guard (step DR2, 1.1; StandDr2Test reads src/main/generated); clearcuts, plantations in rows, thickets, isolation on the map and the find targets of the young stages (step DR3, 1.1); the tree planner, territories, roots, tree codes and stand map against the code before step DR-R",
               './gradlew runClientGameTest -Pgametest=slice -Psites=young -Pmodes=natural,present_day   # census of the young stages (step DR3): sapling blocks 0, trees per chunk, heights, closure, clearcut stumps; about 2 min, line "[young] census of the young stages: 0 problems"',
               "./gradlew test --tests '*ForestIsolationTest*' --tests '*StandCensusVerdictTest*'   # slow: a forest or composition type switched off changes nothing outside its belt (about 2 min since DR1); the simulated card by verdicts (4 min; -PwriteStandCensus writes it)"],
              ['./gradlew costTest -PstandCostSet=all   # cost gate of M3 (docs/05 section 5.3) on a quiet machine, against the baseline of DR0 (since DR3 every set plans with the young stages; <set>-noyoung without them)',
               './gradlew costTest -PstandCostSet=young   # one clearcut, plantation and thicket site per scale (step DR3, budgets of docs/05 section 5.3), slot quiet',
               './gradlew costTest -PstandCostSet=norm   # the four sites of the DR-R rule of A/B no. 1 (step DR-R), slot quiet']),
    'norms_tools': (['python tools/norms/table.py docs/wycinek/dr1/karta-norm-dr1.csv --compare docs/wycinek/dr1/karta-norm-dr1.csv --fail-on-new   # the compare itself: 0 new, 0 vanished'], []),
    'caves': (['./gradlew runClientGameTest -Pgametest=caves'], ['./gradlew runClientGameTest -Pgametest=cave_biomes']),
    'vanilla_world': (["./gradlew test --tests '*VanillaForestsTest*' --tests '*VanillaClimateTest*' --tests '*BorderFreezeTest*' --tests '*W1WindowsTest*' --tests '*W1OpenLandPaletteTest*' --tests '*ChunkHabitatsTest*' --tests '*ColumnClimateSyncTest*' --tests '*VanillaTreeFeaturesTest*' --tests '*VanillaSitesTest*' --tests '*VanillaFeatureOrderTest*' --tests '*W1SoilsTest*' --tests '*W1OptionsTest*' --tests '*W1SoilBlendTest*' --tests '*StableClimateTiesTest*' --tests '*DefaultPolishForestsPresetTest*'   # W1 tables, column climate and border freeze (step C2), W1 windows (step DR4a), open-land palette and mask (step DR4L; the palette test reads src/main/generated), column climate sync only for sent chunks (step F1, DP-220); census of the vanilla tree features of the game jar = filter, the site forests and the feature order (step DR4R, 1.1); the mod soils option, its save field, the soil profile of a column, the soil blend in any chunk order and the stable climate ties of the forests' own biome lookups (steps W1S and W1S2, 1.1); the W1 preset",
                       './gradlew runClientGameTest -Pgametest=vanilla_forests   # world type Default + Polish Forests (since step H2 the watchdog waits 120 s while the world closes, -PgametestStall=120 is optional, DP-212)',
                       './gradlew runClientGameTest -Pgametest=vanilla_forests -Psites=soils   # W1S soil census: the world with the mod soils against the world without them (same terrain, only loose vanilla ground replaced, exact profile per column) and the habitats computed again as for a save of an older version (DP-225), about 3-6 min',
                       './gradlew runClientGameTest -Pgametest=ui -Psites=w1   # the Customize screen of the W1 world type (step W1S)',
                       './gradlew runClientGameTest -Pgametest=determinism -Pscales=w1 -PgametestStall=120 -PdeterminismReference=<W1 reference of P1>/plain.txt   # only the W1 windows (step DR4a); a change of the W1 decoration adds -PdeterminismStepW1 (DR4-lite); a change of the site forests or of the forests of DR4a -PdeterminismStepZones (step DR4R: 9 windows, a site forest column is zone W); the W1 worlds have the mod soils on by default since W1S2 (batch Q4): -Pmodes=w1_soils_off against a reference made with the soils off (0 differences); without -Pmodes world 1 = world 2 in the set order and terrain 0 (a reference with the soils on: batch Q4 or later)',
                       './gradlew runClientGameTest -Pgametest=determinism -Pscales=w1 -Poptimization -PgametestStall=120 -PdeterminismReference=<copy>/plain.txt   # W1 windows with C2ME (step DR4R, DP-233: C2ME overwrites BiomeManager.getBiome, BiomeManagerMixin wraps it)'],
                      ['./gradlew runClientGameTest -Pgametest=performance -Psites=w1 -PtimingsReportOnly   # W1 control run (step DR4L, M3-19, report only), about 10 min, slot quiet, only on a quiet machine']),
    'blocks': (["./gradlew checkDatagen", "./gradlew test --tests '*RegistrySnapshotTest*' --tests '*ModCreativeTabTest*' --tests '*AspenStepDr2Test*' --tests '*SessileOakStepDr2Test*' --tests '*TrunkJointsTest*' --tests '*LyingTrunkShapeTest*' --tests '*TrunkOutlineTest*' --tests '*SquirrelTrunkClearanceTest*' --tests '*SpeciesCompletenessTest*' --tests '*MeatTest*'   # the creative tab lists every item of the mod once (step F1); aspen and sessile oak blocks (step DR2); how thin trunks, roots and flares join, their boxes and faces (I.50, rc.2 of 1.1) and thin lying trunks on the block bottom (step H1); meat items, loot, recipes and tags (step FA-M; reads src/main/generated)",
                './gradlew runClientGameTest -Pgametest=slice -Psites=samples   # only for the trunks: what the client draws = the outline of every trunk of the board, also under the cracks (I.50)',
                '# plus one game test of the changed mechanic only'], []),
    'datagen': (['./gradlew checkDatagen'], []),
    'lang': (["./gradlew test --tests '*LanguageParityTest*'   # en_us/pl_pl: same keys (one allowed exception), non-empty texts, same format arguments (R-10, step HG2)"], []),
    'seasons': (["./gradlew test --tests '*season*'"], ['./gradlew runClientGameTest -Pgametest=slice -Psites=seasons   # only if the step changes seasons']),
    'ui': (['./gradlew runClientGameTest -Pgametest=ui'], []),
    'mixins': (["./gradlew test --tests '*MixinTargetsTest*'"], ['./gradlew runClientGameTest -Pgametest=probes   # only for render mixins']),
    'render': (['# screenshots of the affected board only, once per round that changes rendering; never to check repeatability'], []),
    'art': (['./gradlew checkArt', 'python tools/art/lint.py'], []),
    'fauna': (["./gradlew test --tests '*FaunaModelTest*' --tests '*FaunaProfileTest*' --tests '*BoarAggressionTest*' --tests '*SquirrelGeometryTest*' --tests '*RefusedTrunksTest*' --tests '*SquirrelFootingTest*'   # V8 model files, FA1 profiles and spawn arithmetic; boar aggression rules (step FA-A, 1.1) and the strike reach with a height difference (step H2); trunks, sides and falls of the squirrel (step H3), the trunks it leaves out, the place it runs to and the steps it takes (DP-290, DP-292, DP-293)",
               './gradlew checkArt   # tools/fauna assets',
               './gradlew runClientGameTest -Pgametest=fauna -Psites=model   # V8 model calibration, only after a change of the model or renderer',
               './gradlew runClientGameTest -Pgametest=fauna -Psites=census,part3   # control run: GAMEPLAY N with its trials (about 62 min in batch Q4, limit 80; step H2, DP-245)',
               './gradlew runClientGameTest -Pgametest=fauna -Psites=census,part<1-5>   # the full census in five parts of one world each (batch Q4: 45, 45, 62, 46, 67 min, together about 4.4 h; part5 = default_polish_forests and KFA-4); without partN the full census in one run (about 4.6 h, only at night): build/fauna/census.txt',
               './gradlew runClientGameTest -Pgametest=fauna -PfaunaOnly=squirrel_board   # DR2 board, the trunk at a rim, the trunks on a step of the ground, the hollow with a mossy edge, the thin trunk among stumps and the squirrels of a loaded world (saved and opened again), about 7 min (step H3, DP-238, DP-290 ... DP-293)',
               './gradlew runClientGameTest -Pgametest=fauna -PfaunaOnly=squirrel   # all squirrel trials, only on request: over 35 min (batch Q4), limit 45 min',
               './gradlew runClientGameTest -Pgametest=fauna -Psites=aggression   # boar aggression trials (steps FA-A, H2): on a flat trial plot of 45 x 45 columns: warning without damage, provocation, sounder defence (one strike each for a piglet, none after thorns), a provocation cut off, a trench, magma and low leaves in front of the player (DP-264 ... DP-267, DP-294), Peaceful 0, rule off 0, real charge; about 4 min, build/fauna/aggression.txt'],
              ['./gradlew runClientGameTest -Pgametest=fauna -Psites=habitats   # FA9 census by habitat (KFA-5), when densities or habitats change: build/fauna/habitats.txt',
               './gradlew runClientGameTest -Pgametest=determinism -PdeterminismSpawnMobs -PdeterminismReference=<copy>/plain.txt   # DP-178: spawn at generation (FaunaSpawner), same animals in both fixed-order worlds, blocks as the reference']),
    'sound': (['./gradlew checkSound   # tools/sound files against the generator (decoded samples), manifest, sounds.json',
               "./gradlew test --tests '*ForestAmbienceTest*' --tests '*ModSoundsTest*' --tests '*CommonFrogTest*'   # FA4 rules",
               './gradlew runClientGameTest -Pgametest=fauna -Psites=sound   # FA4 ambience counts, jay alarm, frog census: build/fauna/sound.txt'], []),
    'snow_under_trees': (["./gradlew test --tests '*SnowUnderTreesCompatTest*' --tests '*MixinTargetsTest*'   # the blocks the hook spares, the target and signature of the hook (step F3)"],
                         ['./gradlew runClientGameTest -Pgametest=slice -Psites=snow_under_trees -Poptimization -PtreeFelling=fallingtree -PfullPack   # Snow Under Trees in winter: snow under the crowns, no mod block turned to snow (step F3, batch P6), about 10 min']),
    'deadwood': (["./gradlew test --tests '*DeadwoodPlanTest*'   # every lying block rests on the ground in the plan (step F2)"],
                 ['./gradlew runClientGameTest -Pgametest=slice -Psites=deadwood   # resting blocks in the world, unsupported 0 (step F2), about 6-10 min']),
    'old_world': (["./gradlew test --tests '*gametest.OldWorld*'   # what the comparison and the log check of the old worlds call a loss (R-13)",
                   './gradlew runClientGameTest -Pgametest=old_world -PoldWorldOpen=<folder of the worlds made with 1.0.0> -PoldWorldBase=<report folder of the same worlds opened by 1.0.0 itself> -PgametestStall=180   # R-13: every screen on the way, 0 lost blocks, biomes, items, entities and settings, twice, and trees at the border of the explored land (DP-225): build/old_world/report.txt; the worlds come from -PoldWorldMake in a worktree of v1.0.0 with tools/dev/old_world.init.gradle (docs/mapa-testow.md pt 12h)'],
                  ['./gradlew runClientGameTest -Pgametest=old_world -PoldWorldOpen=<folder of the worlds made with 1.0.0 and the pack> -PoldWorldBase=<their report folder of 1.0.0 with the pack> -Poptimization -PtreeFelling=fallingtree -PfullPack -PgametestStall=180   # the same with the whole mod pack, as the players have it']),
    'pack': ([], ['python tools/dev/pack_instance.py build/distributions/<pack>.mrpack run/pack && ./gradlew runClientGameTestPack -Pgametest=ui -PgametestStall=180   # the finished pack starts and plays: its own jars and configuration, no classes of the checkout (docs/mapa-testow.md pt 12i); before a release also -Pgametest=old_world -PoldWorldOpen=<folder of the worlds made in the finished pack of the older version> -PoldWorldBase=build/old_world_base, pt 12i too']),
    'gametest_code': (['./gradlew compileGametestJava   # plus the changed game test itself',
                       "./gradlew test --tests '*PerformanceThresholdsTest*'   # CP-D.5 thresholds on the F7 numbers (step C2)"], []),
}
ORDER = list(TESTS)


def changed(base):
    out = subprocess.run(['git', 'diff', '--name-only', base], capture_output=True, text=True, check=True).stdout
    untracked = subprocess.run(['git', 'ls-files', '--others', '--exclude-standard'],
                               capture_output=True, text=True, check=True).stdout
    return sorted(set(out.split()) | set(untracked.split()))


def areas_of(path):
    # The longest matching prefix wins (so worldgen/feature/ does not also pick the worldgen/ catch-all).
    hits = [(prefix, areas) for prefix, areas in MAP if path.startswith(prefix)]
    if hits:
        return set(max(hits, key=lambda hit: len(hit[0]))[1])
    return set(ORDER) - {'render', 'art', 'gametest_code'} if path.startswith('src/') else set()


def main(argv):
    if '--list' in argv:
        for prefix, areas in MAP:
            print(f'{prefix:60} {", ".join(areas) or "-"}')
        print()
        for area in ORDER:
            during, end = TESTS[area]
            print(f'[{area}]')
            for c in during:
                print(f'  during: {c}')
            for c in end:
                print(f'  end:    {c}')
        return 0
    end = '--end' in argv
    args = [a for a in argv if not a.startswith('--')]
    base = args[0] if args else 'HEAD'
    files = changed(base)
    selected = {}
    for f in files:
        for area in areas_of(f):
            selected.setdefault(area, []).append(f)
    if not selected:
        print(f'{len(files)} changed file(s) since {base}: no tests needed')
        return 0
    print(f'{len(files)} changed file(s) since {base}; areas: {", ".join(a for a in ORDER if a in selected)}')
    for area in ORDER:
        if area not in selected:
            continue
        during, at_end = TESTS[area]
        cmds = list(during)
        if end:
            if area == 'unit':
                cmds = at_end
            else:
                cmds += at_end
        print(f'\n[{area}] e.g. {selected[area][0]}' + (f' (+{len(selected[area]) - 1})' if len(selected[area]) > 1 else ''))
        for c in cmds:
            print(f'  {c}')
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
