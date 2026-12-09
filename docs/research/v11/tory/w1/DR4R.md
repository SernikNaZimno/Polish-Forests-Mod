stan: zamknięty
commit: f5d177d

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

**Etap 2:** patrz niżej.

## Stan po DR4R, etap 2 (2026-12-09)

**Co zrobiono (V11-3 a, KD z `docs/05` DR4):**

- **10 brakujących lasów z typu siedliskowego map wanilii** (`VanillaSites`, czysta Java): bór suchy, bór wilgotny, bór bagienny, bór nadmorski, łęg wierzbowo-topolowy, łęg jesionowo-olszowy, łęg wiązowo-jesionowy, jedlina wyżynna, olszyna górska (olsza szara), kosodrzewina. Reguły na wartościach próbnika klimatu wanilii kolumny ćwierćbloku (temperatura, wilgotność, kontynentalność, erozja, `weirdness`, wysokość bazowa z `depth`) plus dwa nowe szumy z solami `vanilla_forests.site_bands` (fala 160) i `vanilla_forests.site_patches` (fbm, fala 384). Lista reguł: DR4R-g. Biom gospodarza: zamienione lasy (grąd, las mieszany, buczyna → liściasty; bory → sosnowy; buczyna górska → wzgórza; świerczyna → góry) i biomy wanilii bez lasu (`plains`, `sunflower_plains`, `windswept_hills`, `windswept_gravelly_hills`, `meadow`, `grove`, `snowy_slopes`).
- **Teren bez zmian z konstrukcji:** źródło biomów (`VanillaForestsBiomeSource`) dalej daje tylko zamiany etapu DR4a; biom lasu siedliskowego trafia do sekcji chunka dopiero na początku jego własnej dekoracji (`VanillaForestWorld.writeSites`, wtedy wszyscy sąsiedzi mają gotowy teren, więc reguły powierzchni nigdy go nie widzą). W czasie dekoracji mixin `BiomeManagerMixin` (odczyt przez `WorldGenRegion`) zwraca las siedliskowy niezależnie od tego, czy sąsiad był już przepisany — wynik nie zależy od kolejności. Zbiór biomów dekoracji (`applyBiomeDecoration`) zawsze dostaje 10 uchwytów lasów siedliskowych. Kolumny lasów siedliskowych nie dostają wierzchu gleby moda przy dołączeniu (wierzch jest częścią skrótu terenu) — gleba przyjdzie z opcją W1S.
- **Kolejność cech bez zmian:** uchwyty lasów siedliskowych dopisane na końcu `possibleBiomes` mają te same listy cech co biomy siedlisk (nośniki FOREST, WETLAND, MOUNTAIN już są), więc `FeatureSorter` i ziarna cech się nie ruszają (nowy test `VanillaFeatureOrderTest.theSiteForestsMoveNoFeature`).
- **Klimat kolumny (C2):** las siedliskowy bierze temperaturę niezamienionego biomu wanilii ćwierćbloku (`vanillaBase` dla `isSite`). Kosodrzewina przyjmuje `snow_block` jako grunt (strome stoki śnieżne).
- **Skala pionowa W1 (M3-11):** `VanillaForestWorld.vertical()` = 10 m na blok nad poziomem morza Y 63 (DR4R-h); daje zasięg modrzewia od H w W1. **Dbb** (dąb bezszypułkowy) od H nie wchodzi w tym torze: gatunek `SESSILE_OAK` jest, ale sadzi go dopiero DR2 (tor DR, niescalony tutaj) — DR2 użyje tej samej skali pionowej.
- **`/polishforests find biome`** zna wszystkie 18 lasów w W1 (`VanillaForests.presentBiomes()`: zamiany, potem lasy siedliskowe); `/locate biome polishforests:<las siedliskowy>` ich nie znajduje (źródło biomów ich nie zwraca, DR4R-k). `/polishforests here` na kolumnie drzewostanu (dżungla, gaj wiśniowy itd.) pokazuje teraz siedlisko lasu drzewostanu.
- **Gametesty (kod):** `vanilla_forests` — `find biome` wszystkich 18 lasów (porażka, gdy któregoś brak), spis gęstości każdego znalezionego lasu siedliskowego (tylko raport, jak buczyna górska), licznik chunków z lasem siedliskowym. `determinism` — okna W1 `river`, `snowy_slopes`, `jungle` dopisane po czterech oknach DR4a (narożniki dawnych okien bez zmian; referencja sprzed DR4R nie ma ich wpisów, tylko ostrzeżenie); kolumna lasu siedliskowego to strefa `W`; `snowy_slopes` dopisane do `W1Windows.CHANGED`.
- **JUnit:** nowy `VanillaSitesTest` (8: 18 lasów = `ForestBlend.FORESTS`, kody kanoniczne, gospodarze, wysokość bazowa, przegląd przestrzeni klimatu daje wszystkie 10 lasów, przypadki brzegu rzeki, wybrzeża, suchej wyżyny, boru bagiennego, jedliny i stoków), `VanillaFeatureOrderTest` (+1).

**Testy kroku:** JUnit z `test_plan.py d5861b8` (21 klas, światło) zielone poza znanym `PerformanceThresholdsTest` (rzadki checkout toru); `fastTest -PtestForks=2` (ciężki, 25 min): 679 testów, 3 porażki — tylko `PerformanceThresholdsTest`.

**Wyniki w grze (etap 2, maszyna, 2026-12-09 wieczorem, użytkownik nie grał):**

- `vanilla_forests` PASS (ok. 6 min): `find biome` 18 z 18 lasów (4 s; lasy siedliskowe 1,7–3,6 tys. m od startu); 0 kłód wanilii jako pni we wszystkich spisach (głąb lasów, własne kolumny 18 lasów, 8 spisów otwartego terenu); determinizm „raster against reverse order” teren 0, dekoracja 3,92% (etap 1: 3,05%; próg 5%); biomy siedlisk w spisie 31,0% próbek (etap 1: 27,2%; grąd 13,4 → 10,5%, część brzegów rzek to teraz łęgi). Udziały lasów siedliskowych w spisie: bór nadmorski 2,2%, łęg wiązowo-jesionowy 2,3%, łęg wierzbowo-topolowy 1,8%, łęg jesionowo-olszowy 1,6%, bór wilgotny 0,8%, bór suchy 0,4%, jedlina 0,4%, olszyna górska 0,3%, kosodrzewina 0,3%, bór bagienny < 0,05% (rzadki, ale `find biome` go znajduje, 3,6 tys. m).
- Pnie planera na 1000 suchych własnych kolumn (próg lasów DR4a 30, dla lasów siedliskowych tylko raport): bór suchy 30,0, bór wilgotny 47,6, bór bagienny 33,1, bór nadmorski 48,4, łęg wierzbowo-topolowy 51,5, łęg jesionowo-olszowy 42,0, łęg wiązowo-jesionowy 48,0, jedlina 29,8, olszyna górska 35,9, kosodrzewina 6,9 (zarośla: krzewiaste pnie, mało pni na chunk — zgodnie z profilem). 8 lasów DR4a: 42,4–63,9 (≥ 30 jak w 1.0).
- `determinism -Pscales=w1 -PdeterminismStepZones` wobec 1.0 (P6-f): PASS (ok. 5,5 min) po poprawce pamięci (patrz niżej). 7 okien (`forest_edge`, `plains`, `meadow`, `grove` w narożnikach P6; nowe `river` 3136,2912, `snowy_slopes` −160,−6112, `jungle` 3808,−2176); teren przed FEATURES 0 różnic we wszystkich porównaniach i wobec 1.0 („identical” w 4 dawnych oknach); stała kolejność 0 różnic we wszystkich 7 oknach; swobodna kolejność ≤ 0,16% (`forest_edge` 27 kolumn, `river` 2, reszta 0); wobec P6-f dekoracja różni się tylko w strefach `W` i `f` (`forest_edge` 2643/12334 i 808/4045, `plains` 5510/13321 i 892/3063, `meadow` 3643/7736 i 1450/8648, `grove` 1541/10566 i 270/4885), 0 w `F`, `B` i `.` — więc przeszłoby też `-PdeterminismStepW1`. Nowe okna bez wpisów w referencji (ostrzeżenie, oczekiwane).
- **Poprawka po pierwszym przebiegu determinizmu:** okno `plains` miało 44 kolumny różnicy dekoracji między dwoma światami stałej kolejności (liście jesionu i wiązu: łęg jesionowo-olszowy albo wiązowo-jesionowy). Przyczyna: pamięć lasu siedliskowego na wątek miała klucz samej kolumny ćwierćbloku, a wynik zależy od gospodarza, który w jednej kolumnie zmienia się z wysokością (biom wanilii zależy od `depth`) — wygrywał ten, kto zapytał pierwszy. Klucz ma teraz też gospodarza; drugi przebieg 0 różnic. `vanilla_forests` powtórzony po poprawce: PASS, te same liczby co wyżej (`find biome` 18 z 18 w 6 s, 0 kłód wanilii, teren 0, dekoracja 3,92%, 1164 chunki z lasem siedliskowym) — błąd pamięci ujawniał się tylko przy wyścigu wątków w rzadkich kolumnach z dwoma gospodarzami.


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
| DR4R-g | Reguły lasów siedliskowych (`VanillaSites.site`, kolejno) | 1) stoki śnieżne → kosodrzewina na płatach (szum płatów > 0,15, ok. jedna trzecia stoków; runda 1: reszta stoków zostaje wanilii, z kozicami, szmaragdami i zainfekowanym kamieniem); 2) pas nadrzeczny za brzegiem doliny wanilii (\|weirdness\| od 0,05 do 0,05 + 0,07·(1 + 0,4·pasmo), kontynentalność od −0,19): wzgórza, góry albo wysokość bazowa od Y 110 → olszyna górska; bory → bór wilgotny; chłodno (temperatura < −0,15) albo od Y 88 → łęg jesionowo-olszowy; inaczej bliżej wody (45% szerokości) łęg wierzbowo-topolowy, dalej łęg wiązowo-jesionowy; 3) niziny (równiny, liściaste, bory) w pasie wybrzeża (kontynentalność od −0,19 do −0,11 + 0,03·pasmo) → bór nadmorski; 4) bory: płasko (erozja od 0,45) i wilgotne płaty → bór bagienny, suche płaty (< −0,3) → bór suchy, wilgotne (> 0,45) → bór wilgotny; 5) równiny: sucho (wilgotność < −0,35) od Y 76 na suchych płatach → bór suchy; chłodno, płasko, wilgotne płaty → bór bagienny; 6) wzgórza (`windswept_*`, buczyna górska) na płatach > −0,1 → jedlina wyżynna; 7) inaczej biom bez zmian. Brzeg rzeki wanilii = \|weirdness\| < 0,05 (doliny), więc łęgi stoją na brzegach, nie w korycie |
| DR4R-h | Skala pionowa W1 | 10 m na blok nad Y 63 (liniowo; szczyt Y 319 ≈ 2560 m n.p.m.), jak dla zasięgów od H w „Polsce” w przybliżeniu; potrzebna modrzewiowi (DR1) i Dbb (DR2) |
| DR4R-i | Flagi lasów siedliskowych W1 | Jedlina: jodła, buk, świerk; bór wilgotny, bór bagienny, olszyna górska, kosodrzewina: świerk (domieszka świerka jak w „Polsce” w tych siedliskach); pozostałe bez flag |
| DR4R-j | Gleba lasów siedliskowych | Las siedliskowy nie ma gleby moda do opcji W1S (I.22). Runda 1: kolumna lasu siedliskowego dostaje wierzch gleby swojej kolumny gospodarza ze świata 1.0 (`hostCodes`: kod zamienionego lasu, kod terenu otwartego), a tam, gdzie gospodarz nie jest lasem (równiny, wzgórza, łąka, gaj, stoki), wierzch wanilii; to samo w ekotonach gleby (`blendSoil` widzi kolumny lasów siedliskowych jako kolumny gospodarzy). Dzięki temu wierzch gleby jest taki jak w 1.0 także w borach i buczynach (wcześniej płaty zielonej trawy w borach) |
| DR4R-k | `/locate biome` lasów siedliskowych | Nie znajduje ich (źródło biomów zwraca tylko zamiany DR4a, by teren został); do szukania służy `/polishforests find biome` (wszystkie 18 lasów) |
| DR4R-l | Skutki podmiany biomu nieleśnego lasem siedliskowym (runda 1) | Biom kolumny zapisany przy dekoracji decyduje o liście cech i o stworzeniach: las siedliskowy ma listy cech siedlisk (bez `ore_emerald`, `ore_infested`, `spring_lava_frozen`) i stworzenia wilk, lis, królik. Tam, gdzie las siedliskowy zastępuje biom wanilii, znikają: kozice, śnieżne króliki i lisy, szmaragdy i zainfekowany kamień (stoki śnieżne, na płatach kosodrzewiny), lamy (połowa wzgórz wiatrów z jedliną wyżynną), konie i osły (płaty borów na równinach). Złagodzenie: kosodrzewina tylko na płatach stoków (DR4R-g 1), reszta stoków zachowuje kozice i rudy; nie dodajemy cech do list siedlisk (przesunęłoby kolejność cech w obu typach świata). Pytanie do CP-M3-1: czy dodać kozice do stworzeń kosodrzewiny, a jedlinie lamy; czy zmniejszyć udział jedliny na wzgórzach wiatrów (teraz ok. połowa), by zostały szmaragdy |

## Wpisy mapy testów (dla `docs/mapa-testow.md` i `tools/dev/test_plan.py`)

- Obszar `vanilla_world`: dopisać `VanillaTreeFeaturesTest` (spis cech drzew wanilii z jara gry = filtr, decyzje biomów; szybki, ok. 1 s) do listy JUnit obok `VanillaForestsTest`.
- Punkt 12a mapy: „od DR4R filtr obejmuje wszystkie cechy drzew wanilii; spis otwartego terenu w `vanilla_forests` ma opcjonalne biomy `savanna`, `snowy_plains`, `windswept_hills`, `jungle`, `cherry_grove`; strefa `W` okien W1 to `VanillaForests.TREE_BIOMES`”.

- Etap 2: obszar `vanilla_world` dopisuje `VanillaSitesTest` (reguły lasów siedliskowych, ok. 1 s) i `VanillaFeatureOrderTest` (kolejność cech po dopisaniu lasów siedliskowych); obszar `mixins` obejmuje `BiomeManagerMixin`. Polecenie `determinism -Pscales=w1` po zmianie lasów siedliskowych: `-PdeterminismStepZones` (dopuszcza zmiany w strefach `F`, `W`, `E`, `f`, `B`), bo modrzew od H zmienia też lasy DR4a (`F`); `-PdeterminismStepW1` tylko, gdy lasy DR4a się nie zmieniają.
- Punkt 12a mapy: „od DR4R etap 2 okna W1 to 7 okien (`river`, `snowy_slopes`, `jungle` dopisane), kolumna lasu siedliskowego to strefa `W`; `vanilla_forests` sprawdza `find biome` wszystkich 18 lasów”.

## Zamówione gametesty (polecenia w `handoff/v11/W1/DR4R/runs.md`)

1. `vanilla_forests` (ok. 6–9 min): 0 drewna wanilii na otwartym terenie wszystkich spisów, pnie planera na wrzosowisku sawanny i w drzewostanie dżungli i gaju wiśniowego.
2. `determinism -Pscales=w1 -PdeterminismStepW1 -PdeterminismReference=<referencja W1 1.0, P6-f>/plain.txt` (ok. 8–10 min): teren okien W1 0 różnic, dekoracja tylko w strefach `W`, `E`, `f`, „Polska” nie biegnie (`-Pscales=w1`).
3. Etap 2: `vanilla_forests` (ok. 6 min): `find biome` 18 z 18, 0 kłód wanilii, teren 0 w porównaniu kolejności.
4. Etap 2: `determinism -Pscales=w1 -PdeterminismStepZones -PdeterminismReference=<P6-f>/plain.txt` (ok. 8 min): teren dawnych okien W1 0 różnic wobec 1.0, dekoracja poza strefą `.` może się różnić, nowe okna bez wpisów w referencji (ostrzeżenie).

## Linia BRIEF

- DR4R etap 1 (tor W1): żaden biom W1 nie sadzi drzew wanilii (filtr = spis 27 cech drzew 26.3, `VanillaTreeFeaturesTest`); sawanny i równiny śnieżne z samotnymi sosnami i brzozami, dżungle, namorzyn, gaj wiśniowy, blady ogród, `dappled_forest` i `wooded_badlands` z drzewostanem lasu moda; etap 2: 10 brakujących lasów.
- DR4R etap 2 (tor W1): wszystkie 18 lasów moda w W1 — 10 brakujących z typu siedliskowego map wanilii (`VanillaSites`: brzegi rzek → łęgi i olszyna górska, wybrzeża → bór nadmorski, płaskie wilgotne niziny → bór bagienny, suche wyżyny → bór suchy, wzgórza → jedlina, stoki śnieżne → kosodrzewina), biom zmienia się dopiero w dekoracji (teren W1 bez zmian), `find biome` znajduje wszystkie 18; modrzew od H przez skalę 10 m na blok; Dbb od H czeka na DR2.

## Do sprawdzenia w grze (nowy świat „Default + Polish Forests”)

- `/locate biome minecraft:savanna` i `/locate biome minecraft:snowy_plains`: samotne sosny i brzozy planera zamiast akacji i świerków, bez runa moda.
- `/locate biome minecraft:jungle`: łęg wiązowo-jesionowy (dęby, jesiony, wiązy planera) nad trawą i bambusem dżungli, bez drzew dżungli; `/polishforests here` pokazuje biom wanilii.
- `/locate biome minecraft:cherry_grove` i `/locate biome minecraft:pale_garden`: grąd i buczyna planera, bez wiśni i bladych dębów (bez skrzypienia).
- `/locate biome minecraft:dappled_forest`: topole i wierzby planera; `/locate biome minecraft:mangrove_swamp`: olsze na suchych kolumnach błota.
- `/locate biome minecraft:meadow`: tylko drzewa planera (bez dużego dębu z ulem); `/polishforests find biome oak_hornbeam_forest`: brzeg grądu bez drzew wanilii.
- Etap 2: `/polishforests find biome willow_poplar_forest` i `/polishforests find biome elm_ash_forest`: łęgi na brzegu rzeki wanilii (teren i koryto wanilii, drzewa planera, wierzby i topole bliżej wody, wiązy i jesiony dalej); `/polishforests here` pokazuje łęg.
- `/polishforests find biome coastal_pine_forest`: bór nadmorski przy plaży; `/polishforests find biome bog_woodland`: bór bagienny na płaskiej nizinie (rzadki, ok. 3,6 tys. m od startu ziarna testu).
- `/polishforests find biome dry_pine_forest` i `/polishforests find biome moist_pine_forest`: płaty borów w borze mieszanym i świeżym albo na suchej równinie.
- `/polishforests find biome upland_fir_forest`: jodły i buki na wzgórzach `windswept_hills`; `/polishforests find biome gray_alder_forest`: olsza szara nad potokiem w górach.
- `/polishforests find biome dwarf_pine_scrub`: kosodrzewina na stokach śnieżnych (na śniegu, rzadka, krzewiasta).
- `/polishforests find biome ash_alder_forest`: łęg jesionowo-olszowy nad rzeką w chłodnej albo wyżej położonej okolicy.
- `/locate biome minecraft:jungle`, potem `/polishforests here`: druga linia pokazuje siedlisko łęgu wiązowo-jesionowego (drzewostan).

## Otwarte sprawy

- `find biome` zna w W1 wszystkie 18 lasów (etap 2); dla biomów wanilii lista używa `/locate biome`. `here` na kolumnie drzewostanu pokazuje las drzewostanu (etap 2).
- Dbb od H w W1 czeka na DR2 (tor DR): skala pionowa W1 jest gotowa (DR4R-h).
- Jedlina 29,8 i bór suchy 30,0 pni na 1000 suchych kolumn (tuż przy progu 30 lasów DR4a; lasy siedliskowe tylko raport): strome skaliste wzgórza i suche wyżyny. Do kroku porządkowego: ewentualnie próg osobno dla lasów siedliskowych.
- Bór bagienny rzadki (< 0,05% próbek spisu): warunek płasko + wilgotne płaty w borach i chłodnych równinach. Do CP: czy ma być częstszy (np. erozja od 0,35).
- Koszt: zapis biomów lasów siedliskowych (1164 chunki w przebiegu) i odczyt przez filtr w dekoracji — pomiar w A/B nr 1 (INT, `quiet-pending.md`).
- Koszt: drzewostan planowany w dżunglach i bladym ogrodzie jest gęsty (dżungla wanilii miała ok. 50 prób na chunk), pomiar w A/B nr 1 (INT).

## Problemy blokujące

[]

## Runda poprawek 1 (etap 2)

Trzy uwagi recenzji (major) potwierdzone i naprawione:

- **Gleba w lasach gospodarzy (teren inny niż w 1.0).** Zgoda: `soilTops` pomijał kolumny lasów siedliskowych, więc w borach i buczynach wierzch gleby moda z 1.0 zamieniał się w trawę wanilii, a `blendSoil` mieszał kolumny DR4a w stronę gleby lasu siedliskowego, którego nie ma w świecie. Poprawka: `VanillaForestWorld.hostCodes` daje glebie kod kolumny gospodarza ze świata 1.0 (ten sam zoom źródła, bez lasów siedliskowych); `soilTops` i `blendSoil` (region ekotonów zbudowany z kodów gospodarzy własnego chunku i sąsiadów) używają go, a gdzie gospodarz nie jest lasem (równiny, wzgórza, łąka, gaj, stoki) zostaje wierzch wanilii. Skutek: wierzch gleby jak w 1.0 także w borach, buczynach i świerczynach. Korekta DR4R-j.
- **Okna determinizmu.** Dodane okna `taiga` (gospodarz borowy) i `windswept_forest` (gospodarz buczyny górskiej); pasmo odniesienia 1.0 dla nich trzeba zapisać na kodzie 1.0 z nową listą okien (INT), do tego czasu przebieg tylko ostrzega.
- **Stoki śnieżne.** Zgoda: cały biom stał się kosodrzewiną (znikały kozice, szmaragdy, zainfekowany kamień). Poprawka: kosodrzewina tylko na płatach (szum płatów > 0,15, ok. jedna trzecia stoków). Skutki podmiany biomu nieleśnego (kozice, lamy, konie, rudy) opisane w DR4R-l wraz z pytaniem do CP-M3-1 (jedlina na połowie wzgórz wiatrów zostaje).
- Koszt: `hostCodes` liczy zoom dla kolumn lasów siedliskowych w chunku i 8 sąsiadach przy każdym `blendSoil` (tylko chunki z lasami siedliskowymi); do pomiaru w A/B nr 1 (INT quiet-pending).

## Do potwierdzenia przy CP-M3-1 (dodatkowe drobne wybory, runda 1)

- **DR4R-m, KD-1 lasów siedliskowych tylko raportowane.** KD-1 (`docs/05` DR4: „KD-1 w W1 dla każdego obecnego lasu”) jest dla 10 lasów siedliskowych tylko raportem, a próg DP-125 (30 pni na 1000 suchych kolumn) jest dla nich zawieszony. Dla `willow_poplar`, `elm_ash`, `gray_alder` i `dwarf_pine_scrub` N1 nie da się zmierzyć: 0 głębokich kolumn (co najmniej 24 bloki od innego biomu), bo pasy są wąskie. Jedlina 29,8 i bór suchy 30,0 są na progu 30 albo pod nim, kosodrzewina 6,9, łęgi 48–51. To jest formalne odstępstwo od kryterium „Ukończony, gdy”, a nie spełnienie. Propozycja: osobna miara dla lasów siedliskowych (pnie planera na 1000 suchych własnych kolumn, próg na las) i N1 na własnych kolumnach zamiast głębokich.
- **DR4R-n, stary świat 1.0 w W1.** Proto-chunki zapisane po haku TERRAIN, a przed FEATURES (pierścień wygenerowany, ale niepełny, wokół zwiedzonego obszaru) mają kody siedlisk 1.0 bez kodów lasów siedliskowych, a dekoracja 1.1 i tak biegnie `writeSites`. Skutek: na dawnej granicy zwiedzonego obszaru jeden chunk ze szwem (biom lasu siedliskowego, drzewa wg kodów 1.0, np. samotne drzewa równiny w chunku `willow_poplar_forest`). Uwaga dla graczy aktualizujących świat W1; ewentualnie pominąć `writeSites` dla chunków z kodami sprzed DR4R.
- **DR4R-o, okna determinizmu.** Trzy nowe okna (`river`, `snowy_slopes`, `jungle`) oraz dwa z rundy 1 (`taiga`, `windswept_forest`) nie mają referencji 1.0 (P6-f). Twierdzenie „teren 0 wobec 1.0” jest udowodnione tylko dla 4 starych okien z 7 (po rundzie 1: z 9); reszta ma tylko kolejność stałą i swobodną oraz 0 różnic terenu w odwróconej kolejności rastra `vanilla_forests`. Przebieg determinizmu dla nowych okien w rundzie 1 nie biegł.

## Do kroku porządkowego

- Miara KD-1 dla lasów siedliskowych (DR4R-m) z dolnym progiem, np. 15 pni na 1000 suchych kolumn albo osobno ok. 3 dla `dwarf_pine_scrub`, żeby regresja do ok. 0 zawodziła test (`VanillaForestsClientGameTest`, ok. wiersza 776–817); N1 na własnych kolumnach.
- Referencja 1.0 dla wszystkich okien W1 (kod 1.0 albo `d5861b8`), potem porównanie terenu DR4R.
- Zależność dekoracji od kolejności chunków: odwrócony raster `vanilla_forests` wzrósł z 3,05% (etap 1 i 1.0) do 3,92% różnic powierzchni dekorowanej (limit 5%), głównie na granicy chunku (odległość 0: 77 → 94). Margines do bramki skurczył się o ok. 40%. Sprawdzić w A/B nr 1 albo w kroku porządkowym, czy winne są gęste drzewostany lasów siedliskowych przy granicach chunków i wąskie pasy łęgów.
- Klucz pamięci podręcznej lasów siedliskowych w `VanillaForestWorld` (ok. wiersza 383) pakuje qx i qz po 21 bitów (ok. ±4,2 mln bloków), a świat sięga ±30 mln. Kolizje praktycznie nieosiągalne, ale zależne od kolejności; podobne pakowanie jest w `resolver()` i `vanillaBase`. Poprawka: 3 bity gospodarza + 30 + 30 bitów (np. `host << 60 | (qx & 0x3FFFFFFF) << 30 | (qz & 0x3FFFFFFF)`). `SITE_MEMO` jest statycznym `ThreadLocal` trzymającym ostatnie `Binding` (stan losowania i szumy), co przy trwałych wątkach roboczych przetrzymuje stan zamkniętego świata; użyć słabej referencji albo czyścić przy odpięciu.
- JUnit na `VanillaForestWorld.VERTICAL` (Y 63 = 0 m, Y 88 = 250 m, Y 128 = 650 m, `blocksForMeters` i `metersForBlocks` odwrotne) oraz opcjonalnie raport liczby modrzewi powyżej i poniżej Y 88–128 w spisie `vanilla_forests` (kryterium DR1 „0 modrzewi poza zasięgiem” w W1 nie ma testu).
- Zgodność z paczką testową: C2ME 0.4.2-alpha.0.88 (`opts-natives-math`, `MixinBiomeAccess`) robi `@Overwrite` na `BiomeManager.getBiome(III)`; z analizy `@WrapOperation` w `BiomeManagerMixin` nadal działa (wstrzyknięcia po nadpisaniach, ciało nadal woła `BiomeResolver.getNoiseBiome(III)` raz), ale przy `defaultRequire 1` każda zmiana po stronie C2ME wywróci start. INT: `determinism -Pscales=w1` z `-Poptimization` (C2ME) i start z pełną paczką w partii DR4R; dopisać do mapy testów (obszar `mixins`). Lithium nie ma mixinów `BiomeManager` ani `applyBiomeDecoration`.
- Spójność dokumentacji: lista „Do sprawdzenia w grze” stopnia 1 mówi, że `/polishforests here` w dżungli pokazuje biom wanilii, a stopień 2 że łęg wiązowo-jesionowy (obowiązuje stopień 2). Pominięcie `bamboo_vegetation` odbiera też domyślne płaty `grass_jungle` w `bamboo_jungle`.
- Dodatkowo do mapy testów: determinizm W1 z C2ME (punkt wyżej) i okna `taiga`, `windswept_forest`.
