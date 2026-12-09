# Tor W1, krok DR4R (plan 1.1): drzewa moda we wszystkich biomach W1 i brakujące lasy

Propozycja toru dla INT (plan `docs/07` §2.1, V11-2 b, V11-3 a; `docs/05` §3 DR4). Baza kroku: `d5861b8` (po `git merge origin/main`). Gałąź `v11/w1`, worktree `pl-v1-w1`.

## Stan po DR4R, etap 1 (2026-12-09)

**Co zrobiono (spis i filtr, V11-2 b):**

- **Spis cech drzew wanilii 26.3** z danych gry (biomy, umieszczone cechy, skonfigurowane cechy przez wszystkie selektory: `random_selector`, `simple_random_selector`, `random_boolean_selector`, nowy `weighted_random_selector` 26.3, `sequence`, `root_system`, `vegetation_patch`). Wynik w tabeli niżej; ten sam spis liczy JUnit `VanillaTreeFeaturesTest` z jara gry przy każdym przebiegu (filtr jest dokładnie równy spisowi, każdy biom wanilii z drzewami ma decyzję). Grzyby olbrzymie nie są drzewami (`mushroom_fields` bez cech drzew).
- **Filtr:** `VanillaForests.REPLACED_TREE_FEATURES` obejmuje wszystkie 27 cech drzew wanilii (17 w biomach, które zostają, i 10 zamienionych lasów, które w W1 nigdy nie biegną). `ChunkGeneratorVanillaTreesMixin` bez zmian w mechanice (pominięcie cechy nie losuje liczb, ziarno na cechę), ale bez wyjątku dębu z ulem łąki (DR4L-n wycofany, V11-2 b: „żadnego drzewa wanilii”). Struktury i wsie zostają wanilijne (szablony struktur to nie cechy).
- **Drzewa planera w biomach bez drzew wanilii** (biom zostaje, teren i powierzchnia bez zmian; maska `open_trees`): nowe rodzaje `VanillaForests.OpenLand` dopisane na końcu (`HEATH`, `STAND`), mapowanie biomów w `openLand(path)` i `STANDS`:
  - `MEADOW` (samotne drzewa łąki świeżej F7 + kępy): jak dotąd `plains`, `sunflower_plains`, `meadow`; nowe `sparse_jungle`, `windswept_hills`, `windswept_gravelly_hills`;
  - `GROVE`: `grove` jak dotąd;
  - `HEATH` (nowy kod `HEATH_CODE`: reguła wrzosowiska i murawy napiaskowej F7, samotne sosny 60% i brzozy 40%, 0,5 na chunk): `savanna`, `savanna_plateau`, `windswept_savanna`, `snowy_plains`;
  - `STAND` (drzewostan planowany lasu moda, tylko drzewa): `jungle`, `bamboo_jungle` → łęg wiązowo-jesionowy; `mangrove_swamp` → ols; `cherry_grove` → grąd; `pale_garden` → buczyna niżowa; `dappled_forest` → łęg wierzbowo-topolowy (topola); `wooded_badlands` → bór suchy;
  - bez drzew planera (`TREELESS`): `ice_spikes`, rzeki i oceany (`trees_water`: dęby na suchych kolumnach), `deep_dark`, `dripstone_caves`, `lush_caves` (o drzewach decyduje biom powierzchni nad nimi).
- **Kod kolumny drzewostanu** `VanillaForests.standCode(las)`: kod kanoniczny lasu (typ siedliska jak `ForestBlend.SITES`, asocjacja typowa, gleba i flagi lasu), ale z pokryciem `LandCover.OPEN`. Palety drzewostanu nie sprawdzają pokrycia, więc kolumna sadzi drzewostan planowany lasu; pokrycie odróżnia ją od kolumny lasu moda (`VanillaForests.forestCode`): kolumna zostaje zablokowana (bez runa, martwego drewna, fauny i gleby moda), nie uruchamia dyspozytora (`TopOfWorldPlacement.firstForest`) i nie dostaje klimatu kolumny. Bez nowych stałych `Association`, `HabitatBiome` ani soli.
- **Sadzenie:** `TreeStandFeature` sadzi na zablokowanej kolumnie maski `open_trees`, gdy `VanillaForests.openTreeCode(własny kod, kod po ekotonach)`: kod otwartego terenu (jak dotąd, plus `HEATH_CODE`) albo, na kolumnie drzewostanu, dowolny kod lasu (własny drzewostan albo las, z którym miesza się przy lesie moda, Z10). Kod lasu, który ekoton daje kolumnie łąki, dalej niczego nie sadzi (płaszcz brzegu lasu jak w DR4-lite).
- **„Polska” bez zmian z konstrukcji:** zmienione miejsca działają tylko przy zablokowanych kolumnach i masce `open_trees` (tylko W1), `TopOfWorldPlacement` i `VanillaForestWorld` tylko w W1; `TreeStandPlan` i palety bez zmian (datagen bez zmian, `src/main/generated` nietknięte).
- **Gametesty (kod):** `vanilla_forests` — spis otwartego terenu bez wyjątku łąki (0 drewna wanilii także na łące), nowe opcjonalne spisy `savanna`, `snowy_plains`, `windswept_hills`, `jungle`, `cherry_grove` (brak biomu w promieniu 6400 to tylko linia raportu; „brak pnia planera” jest porażką dla równiny, gaju, wrzosowiska i drzewostanu). `W1Windows.CHANGED` = `VanillaForests.TREE_BIOMES` (strefa `W` okien W1: wszystkie biomy wanilii, które zostają i miały cechę drzew, także rzeki i oceany).
- **JUnit:** nowy `VanillaTreeFeaturesTest` (3: spis = filtr, każdy biom z drzewami ma decyzję, tabela drzewostanów), `VanillaForestsTest` (13: nowe `theHeathCodeIsOpenLandOfItsOwn`, `standCodesPlantTheirForestButAreNoForestColumns`; usunięty test filtra DR4-lite zastąpiony spisem), `W1OpenLandPaletteTest` (6: reguła wrzosowiska, kod drzewostanu bierze regułę planowaną swojego lasu).

**Commit etapu 1:** WIP (lista w raporcie kroku). Przebiegi w grze etapu 1: patrz „Zamówione gametesty”.

**Etap 2 (do zrobienia):** 10 brakujących lasów przez typ siedliskowy z map wanilii (V11-3 a), zasięgi Dbb i modrzewia od H (M3-11), okna W1 `determinism` i `vanilla_forests` rozszerzone o nowe biomy, KD z `docs/05` DR4.

## Spis cech drzew wanilii 26.3 w biomach świata W1 (etap 1 a)

Źródło: `data/minecraft/worldgen/{biome,placed_feature,feature}` z `minecraft-common.jar` 26.3; gęstość = średnia liczba prób cechy na chunk z umieszczenia (`count`, `rarity_filter`).

| Biom wanilii | Cecha drzew (krok 9) | Drewno (pnie; leżące) | Prób na chunk | W W1 przed DR4R | W W1 po etapie 1 (drobny wybór) |
|---|---|---|---|---|---|
| `forest`, `flower_forest` | `trees_birch_and_oak_leaf_litter`, `trees_flower_forest` | dąb, brzoza; dąb, brzoza | — | zamienione: grąd | bez zmian (biom moda) |
| `birch_forest`, `old_growth_birch_forest` | `trees_birch`, `birch_tall` | brzoza | — | zamienione: las mieszany | bez zmian |
| `dark_forest` | `dark_forest_vegetation` (z grzybami olbrzymimi) | ciemny dąb, dąb, brzoza | — | zamieniony: buczyna niżowa | bez zmian |
| `taiga`, `snowy_taiga` | `trees_taiga` | świerk | — | bór mieszany; świerczyna | bez zmian |
| `old_growth_pine_taiga`, `old_growth_spruce_taiga` | `trees_old_growth_*_taiga` | świerk | — | bór świeży; świerczyna | bez zmian |
| `windswept_forest` | `trees_windswept_forest` | dąb, świerk | — | buczyna karpacka | bez zmian |
| `swamp` | `trees_swamp` | dąb (z pnączami) | — | ols | bez zmian |
| `plains`, `sunflower_plains` | `trees_plains` | dąb; dąb | 0,05 | planer (DR4-lite) | `MEADOW` jak dotąd |
| `meadow` | `trees_meadow` (dąb i brzoza z ulem) | dąb, brzoza | 1/100 | planer + dąb z ulem wanilii (DR4L-n) | `MEADOW`, **bez dębu z ulem** (DR4R-a) |
| `grove` | `trees_grove` | świerk | 10,1 | planer (DR4-lite) | `GROVE` jak dotąd |
| `snowy_plains` | `trees_snowy` | świerk; świerk | 0,1 | wanilia | `HEATH`: samotne sosny i brzozy (DR4R-c) |
| `ice_spikes` | `trees_snowy` | świerk; świerk | 0,1 | wanilia | bez drzew (DR4R-b) |
| `windswept_hills`, `windswept_gravelly_hills` | `trees_windswept_hills` | dąb, świerk; dąb, świerk | 0,1 | wanilia | `MEADOW`: samotne drzewa i kępy (DR4R-c) |
| `savanna`, `savanna_plateau` | `trees_savanna` | akacja, dąb; dąb | 1,1 | wanilia | `HEATH` (DR4R-c) |
| `windswept_savanna` | `trees_windswept_savanna` | akacja, dąb; dąb | 2,1 | wanilia | `HEATH` (DR4R-c) |
| `wooded_badlands` | `trees_badlands` | dąb; dąb | 5,1 | wanilia | `STAND`: bór suchy (DR4R-c) |
| `jungle` | `trees_jungle` | dżungla, dąb; dżungla | 50,1 | wanilia | `STAND`: łęg wiązowo-jesionowy (DR4R-c) |
| `bamboo_jungle` | `bamboo_vegetation` (bambus osobno, zostaje) | dżungla, dąb | 30,1 | wanilia | `STAND`: łęg wiązowo-jesionowy (DR4R-c) |
| `sparse_jungle` | `trees_sparse_jungle` | dżungla, dąb; dżungla | 2,1 | wanilia | `MEADOW` (DR4R-c) |
| `mangrove_swamp` | `trees_mangrove` | namorzyn | 25 | wanilia | `STAND`: ols (DR4R-c) |
| `cherry_grove` | `trees_cherry` (z ulami) | wiśnia | 10,1 | wanilia | `STAND`: grąd (czereśnia po DR5) (DR4R-c) |
| `pale_garden` | `pale_garden_vegetation` (10% z sercem skrzypienia) | blady dąb | 16 | wanilia | `STAND`: buczyna niżowa (DR4R-c, DR4R-d) |
| `dappled_forest` | `trees_dappled_forest` (`weighted_random_selector`: topole z liśćmi na ziemi, świerk) | topola, świerk; topola | 6 | wanilia | `STAND`: łęg wierzbowo-topolowy (DR4R-c) |
| rzeki (`river`, `frozen_river`) i 10 oceanów | `trees_water` (tylko suche kolumny) | dąb | 0,1 | wanilia | bez drzew (DR4R-b) |
| `deep_dark`, `dripstone_caves` | `trees_plains` (gdzie biom sięga powierzchni) | dąb | 0,05 | pominięte (DR4-lite) | bez drzew (DR4R-b) |
| `lush_caves` | `rooted_azalea_tree` (`root_system`: azalia nad jaskinią) | dąb (liście azalii) | 1–2 | wanilia | bez drzew (DR4R-b) |
| `badlands`, `eroded_badlands`, `desert`, `beach`, `snowy_beach`, `stony_shore`, `snowy_slopes`, `stony_peaks`, `jagged_peaks`, `frozen_peaks`, `mushroom_fields`, `sulfur_caves` | — (grzyby olbrzymie to nie drzewa) | — | — | — | — |

## Drobne wybory (do `docs/00` H, nowa podsekcja DR4R, termin CP-M3-1)

| # | Sprawa | Wybór domyślny |
|---|---|---|
| DR4R-a | Dąb z ulem łąki wanilii (DR4L-n) | Wycofany (V11-2 b: żadnego drzewa wanilii). Skutek: W1 nie ma naturalnych gniazd pszczół (planer ich nie stawia; z wiśniami gaju wiśniowego znikają też ich ule). Pytanie do CP-M3-1: gniazda pszczół na samotnych dębach i lipach planera jako osobny drobny krok |
| DR4R-b | Biomy z drzewami wanilii bez drzew planera | `ice_spikes` (lód i śnieg), rzeki i oceany (dęby `trees_water` na kilku suchych kolumnach; wierzby i olsze brzegów przyjdą z łęgami etapu 2), `deep_dark`, `dripstone_caves`, `lush_caves` (azalia nad bujną jaskinią znika razem z korzeniami; jaskinia zostaje: mech, opadające liście, jagody) |
| DR4R-c | Drzewostan moda biomów bez odpowiednika | sawanny i `snowy_plains` → wrzosowisko (samotne sosny i brzozy, 0,5 na chunk; zamiast sugestii „dęby i sosny jak łąka świeża”: murawa napiaskowa jest polskim odpowiednikiem suchej trawy sawanny, a sosna i brzoza pasują do śniegu); `windswept_hills`, `windswept_gravelly_hills`, `sparse_jungle` → łąka świeża (samotne drzewa i kępy); dżungle → łęg wiązowo-jesionowy (najbogatszy wilgotny las liściasty; zamiast „łęg/grąd wilgotny”); namorzyn → ols; gaj wiśniowy → grąd (czereśnia po DR5); blady ogród → buczyna niżowa; `dappled_forest` → łęg wierzbowo-topolowy (topola); `wooded_badlands` → bór suchy |
| DR4R-d | Blady ogród | Bez bladego dębu znikają serca skrzypienia (10% drzew wanilii), więc w W1 nie ma skrzypienia. Mech blady i kwiaty zostają |
| DR4R-e | Rodzaj kolumny drzewostanu | Biom wanilii zostaje (teren, powierzchnia, trawa, kwiaty, moby), sadzą się tylko drzewa planowanego drzewostanu lasu (kod z pokryciem `OPEN`), bez runa, martwego drewna, fauny i gleby moda — jak w gaju DR4-lite. Pełny las moda w tych biomach wymagałby zamiany biomu (zmiana powierzchni, czyli terenu okna) |
| DR4R-f | Strefa `W` okien W1 | Wszystkie biomy wanilii z cechą drzew (`TREE_BIOMES`, 34 biomy, także rzeki i oceany), bo ich dekoracja się zmienia; `-PdeterminismStepW1` dopuszcza różnice dekoracji tylko tam (i w `E`, `f`) |

## Wpisy mapy testów (dla `docs/mapa-testow.md` i `tools/dev/test_plan.py`)

- Obszar `vanilla_world`: dopisać `VanillaTreeFeaturesTest` (spis cech drzew wanilii z jara gry = filtr, decyzje biomów; szybki, ok. 1 s) do listy JUnit obok `VanillaForestsTest`.
- Punkt 12a mapy: „od DR4R filtr obejmuje wszystkie cechy drzew wanilii; spis otwartego terenu w `vanilla_forests` ma opcjonalne biomy `savanna`, `snowy_plains`, `windswept_hills`, `jungle`, `cherry_grove`; strefa `W` okien W1 to `VanillaForests.TREE_BIOMES`”.

## Zamówione gametesty (polecenia w `handoff/v11/W1/DR4R/runs.md`)

1. `vanilla_forests` (ok. 6–9 min): 0 drewna wanilii na otwartym terenie wszystkich spisów, pnie planera na wrzosowisku sawanny i w drzewostanie dżungli i gaju wiśniowego.
2. `determinism -Pscales=w1 -PdeterminismStepW1 -PdeterminismReference=<referencja W1 1.0, P6-f>/plain.txt` (ok. 8–10 min): teren okien W1 0 różnic, dekoracja tylko w strefach `W`, `E`, `f`, „Polska” nie biegnie (`-Pscales=w1`).

## Linia BRIEF

- DR4R etap 1 (tor W1): żaden biom W1 nie sadzi drzew wanilii (filtr = spis 27 cech drzew 26.3, `VanillaTreeFeaturesTest`); sawanny i równiny śnieżne z samotnymi sosnami i brzozami, dżungle, namorzyn, gaj wiśniowy, blady ogród, `dappled_forest` i `wooded_badlands` z drzewostanem lasu moda; etap 2: 10 brakujących lasów.

## Do sprawdzenia w grze (nowy świat „Default + Polish Forests”)

- `/locate biome minecraft:savanna` i `/locate biome minecraft:snowy_plains`: samotne sosny i brzozy planera zamiast akacji i świerków, bez runa moda.
- `/locate biome minecraft:jungle`: łęg wiązowo-jesionowy (dęby, jesiony, wiązy planera) nad trawą i bambusem dżungli, bez drzew dżungli; `/polishforests here` pokazuje biom wanilii.
- `/locate biome minecraft:cherry_grove` i `/locate biome minecraft:pale_garden`: grąd i buczyna planera, bez wiśni i bladych dębów (bez skrzypienia).
- `/locate biome minecraft:dappled_forest`: topole i wierzby planera; `/locate biome minecraft:mangrove_swamp`: olsze na suchych kolumnach błota.
- `/locate biome minecraft:meadow`: tylko drzewa planera (bez dużego dębu z ulem); `/polishforests find biome oak_hornbeam_forest`: brzeg grądu bez drzew wanilii.

## Otwarte sprawy

- `find biome` zna w W1 tylko biomy siedlisk z tabeli zamian, więc lista używa `/locate biome` dla biomów wanilii (jak DR4-lite). `here` na kolumnie drzewostanu nie pokazuje lasu drzewostanu (drobiazg do etapu 2 albo porządkowego).
- Koszt: drzewostan planowany w dżunglach i bladym ogrodzie jest gęsty (dżungla wanilii miała ok. 50 prób na chunk), pomiar w A/B nr 1 (INT).

## Problemy blokujące

Brak.
