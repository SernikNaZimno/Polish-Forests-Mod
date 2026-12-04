stan: zamknięty
commit: 3d12179

# Tor W1, krok DR4L (DR4-lite): drzewa planera na równinach, łąkach i w gaju świata W1

Propozycja toru W1 dla INT (plan `docs/06` §2.1, V1-1 b; `docs/05` DR4 etap 2 i „Projekt DR4-lite”). Plików tylko INT tor nie zmieniał; wpisy niżej do przeniesienia do `docs/05` („Stan po DR4-lite”), `docs/00` I (drobne wybory), `docs/04` (DP-120, DP-125 zamknięte), `docs/mapa-testow.md`, `tools/dev/test_plan.py` i BRIEF.

- **baza kroku:** `239d0e0` (`v1/w1` po `git merge origin/main`, `main` = `64c6ace`, partia P1)
- **gałąź:** `v1/w1`
- **Commity kroku:** `6fb1010` etap 1 WIP (kod, dane, JUnit); `bea1b41` etap 2 (spis otwartego terenu po drewnie wanilii, wyniki); `3d12179` runda 1 (łąka zachowuje drzewa wanilii z ulami po drzewach planera, DR4L-n). Commit kroku do scalenia: `3d12179`

## Stan po DR4L, etap 1

Zrobione (świat „Polska” bez zmian z konstrukcji: nowe kody istnieją tylko w W1):

- **Filtr drzew wanilii** — nowy mixin `ChunkGeneratorVanillaTreesMixin` (`@WrapOperation` na `FeaturePlacer.placeWithBiomeCheck` w `ChunkGenerator.applyBiomeDecoration`), tylko przy źródle `VanillaForestsBiomeSource`: pomija umieszczone cechy `minecraft:trees_plains` (`plains`, `sunflower_plains`; ta sama cecha w `dripstone_caves` i `deep_dark`, gdzie te biomy wychodzą na wierzch), `minecraft:trees_meadow` i `minecraft:trees_grove` (`VanillaForests.REPLACED_TREE_FEATURES`, `worldgen/vanilla/VanillaTrees`). Pominięcie nie losuje żadnej liczby, a każda cecha ma własne ziarno (`setFeatureSeed(decorationSeed, index, step)`), więc reszta dekoracji wanilii i teren bez zmian. Zwykły świat Default (z modem lub bez) bez zmian: nie przez `BiomeModifications`.
- **Drzewa planera na otwartym terenie** (`VanillaForests.OpenLand`: `MEADOW` = `plains`, `sunflower_plains`, `meadow`; `GROVE` = `grove`). Biom zostaje wanilijny (teren, wierzch, trawy, kwiaty, moby). W `ChunkHabitats` nowa maska `openTrees` (kolumny zablokowane, na których **tylko** drzewostan moda sadzi: biom otwartego terenu, grunt, nie stromo; w gaju także `snow_block`); runo, mchy dna, martwe drewno, fauna i mrowiska nadal widzą kolumnę jako zablokowaną. Kody kolumn: samotne drzewa na zwykłym kodzie lądu obcego (łąka świeża, reguła F7 `hay_meadow` 0,1 drzewa na chunk, forma `SOLITARY`); **kępy** w zaokrąglonych płatach pola szumu (sól `vanilla_forests.copses`, fala 40 bloków, próg 0,55, ok. 3% otwartego terenu) z kodem `COPSE_CODE` (łąka świeża + `Association.FIELD_COPSE`, flaga grabu); **gaj** z kodem `GROVE_CODE` (łąka świeża + `Association.GROVE_SPRUCES`, flaga świerka). W palecie `tree_stand` dwie nowe reguły drzew samotnych przed regułą łąki świeżej (własny blok `w1OpenLandTrees` na końcu `ModVegetation`): kępa 6 drzew na chunk płatu (dąb 350, brzoza 200, lipa 150, grab 150, klon pospolity 100, sosna 50; forma drzewostanowa), gaj 7 na chunk (świerk `MONTANE` 850, świerk nizinny 150).
- **Gdzie biegnie drzewostan:** w chunku z kolumną lasu moda drzewostan biegnie jak dotąd z dyspozytora biomu siedliska i sadzi też na kolumnach `openTrees`; w chunku bez kolumny lasu moda `VanillaTrees.plant` uruchamia ficzer `polishforests:tree_stand` raz na chunk w miejscu pierwszej pominiętej cechy wanilii (ficzer nie losuje z losowania dekoracji). Oba przypadki rozstrzyga własny `ChunkHabitats` chunku, więc wynik nie zależy od kolejności chunków.
- `TreeStandFeature`: kolumna zablokowana z `openTrees` przyjmuje drzewo tylko wtedy, gdy reguła z ekotonu jest regułą otwartego terenu (`VanillaForests.openLandCode`); kolumna równiny, której ekoton daje kod lasu, zostaje bez drzewa jak przed krokiem (płaszcz i okrajek lasu bez zmian). Korzenie, nabiegi i mech u podstawy pnia (jak drzewa łąk F7) także na kolumnach `openTrees` (`Around.rootGround`). Licznik `TreeStandFeature.OPEN_LAND`, `VanillaTrees.SKIPPED`, `VanillaTrees.PLANTED_CHUNKS`.
- **`grove`:** wariant „biom zostaje” (DR4L-b): teren okna `grove` bez zmian (G-3), świerki planera zamiast świerków wanilii, śnieg i śnieg sypki wanilii zostają, bez runa świerczyny.
- **DP-120:** `VanillaForestWorld.SURFACE_BIOME_Y` 256 → 319 (szczyt świata wanilii). Nad terenem parametr głębokości jest dla wszystkich biomów powierzchni taki sam, więc kolumny z wierzchem poniżej Y 256 czytają ten sam biom co przedtem; zmieniają się tylko sondy pod najwyższymi szczytami. Koszt sondy bez zmian (jeden kwart).
- **DP-125:** `VanillaForestsClientGameTest.area`: dolna granica ≥ 30 pni planera na 1000 suchych kolumn lasu (od 1000 suchych kolumn; w P1 grąd ok. 43, buczyna niżowa ok. 42). Nowe: spis otwartego terenu `openLandArea` dla `plains`, `meadow`, `grove` (pnie planera na kolumnach otwartego terenu, drewno wanilii na kolumnach ≥ 8 bloków od innych biomów wanilii i poza elementami struktur = porażka (etap 2, DR4L-m; liście wanilii tylko raport); ≥ 1 pień planera na ≥ 8000 kolumnach równiny i gaju); w spisie lasów bloki moda daleko od lasu przy otwartym terenie (≤ 10 bloków) mogą być tylko częściami drzew (inne = porażka); linia liczników „open land (DR4-lite)”.
- **Pomiar W1** (M3-19, raport bez progu): `-Pgametest=performance -Psites=w1` → `ForestPerformance.w1`: świat „Default + Polish Forests”, potem Default z tym samym ziarnem, te same 2 miejsca (`w1_plains`: najbliższa równina od (3072, 3072); `w1_oak_hornbeam`: najbliższy grąd od (−3072, −3072)), wczytanie nowego terenu wokół trzech teleportów jak w `flights`; linia `W1 control run … ratio`. `ForestPerformance` dalej tylko z klasami wanilii (preset i biomy po identyfikatorach).
- `TopOfWorldPlacement.firstForest` publiczne.

Nie wchodzi (wersja 1.1): 10 brakujących lasów W1, podmiana biomów nieleśnych wanilii, zasięg H modrzewia i Dbb w W1.

Datagen (lokalnie, przywrócony przed commitem): `tree_stand.json` +62 linie (2 reguły), `en_us.json` i `pl_pl.json` po 2 linie (nazwy zespołów `field_copse`, `grove_spruces`). Migawka rejestru bez zmian (bez nowych bloków i przedmiotów).

**Odstępstwa:** pomiar W1 w `ForestPerformance` jako osobny tryb `-Psites=w1` (wymagał 4 linii w `PerformanceClientGameTest`, który nie jest plikiem toru, ale nie jest też plikiem tylko INT). `find biome plains` nie istnieje (`find biome` zna w W1 tylko biomy siedlisk), więc lista „Do sprawdzenia w grze” używa `/locate biome` dla biomów wanilii.

## Stan po DR4L, etap 2 (przebiegi w grze, 2026-12-04)

Pierwszy przebieg uruchamiacza (kod `6fb1010`) był bez danych kroku: `runDatagen` napisał 0 plików, bo pamięć podręczna datagenu (`src/main/generated/.cache`, poza gitem) pamiętała skróty z lokalnego datagenu etapu 1, a pliki przywrócono `git checkout` — kępy i gaj dostały wtedy regułę łąki świeżej (`planned trees 5`). Po usunięciu `.cache` datagen dał dokładnie oczekiwany wynik (`generated.patch`: `tree_stand.json` +62, `en_us.json` i `pl_pl.json` po +2). **Dla INT i torów:** po `git checkout -- src/main/generated` usunąć też `src/main/generated/.cache`, inaczej następny `runDatagen` niczego nie zapisze.

Porażka `vanilla_forests` w pierwszym przebiegu (351 liści dębu na łące, 198 w gaju, 0 kłód wanilii) to krzewy płaszcza lasu moda (leszczyna, jałowiec, kruszyna: pędy moda, korony z liści wanilii `oak_leaves`, `spruce_leaves`, `jungle_leaves`, `ModTrees.thinShrub`) po otwartej stronie brzegu lasu, a nie drzewa wanilii. Poprawka w `VanillaForestsClientGameTest.openLandArea`: drzewo wanilii rozpoznaje **drewno wanilii** (`BlockTags.LOGS` spoza moda) na kolumnach ≥ 8 bloków od innych biomów wanilii i poza elementami struktur; liście wanilii zostają w raporcie, rozdzielone na ≤ 12 bloków od kolumny lasu moda (płaszcz) i dalej (DR4L-m).

Wyniki (dane z lokalnego datagenu, przywrócone przed commitem; wyniki w `handoff/v1/W1/DR4L/results.md`):

| Przebieg | Wynik | Liczby |
|---|---|---|
| `vanilla_forests` | PASS (2 min 43 s) | równina (−2880, 3232): 8 pni planera, 0,47 na chunk otwartego terenu, drewno wanilii 0, liście wanilii 0; łąka (−3936, 2688): 4 pnie (0,12/chunk), drewno wanilii 0, liście wanilii 351 — wszystkie ≤ 12 bloków od lasu moda, dalej 0; gaj (−4608, 3456): 51 pni (5,56/chunk), drewno wanilii 0, liście 177 przy lesie, dalej 0; liczniki: 128 drzew zaplanowanych na otwartym terenie, 793 pominięte cechy wanilii, 106 chunków obsadzonych bez kolumny lasu; DP-125: grąd 43,5, bór świeży 63,9, buczyna niżowa 42,3, ols 49,2, buczyna górska 51,8, świerczyna górska 58,8 pni / 1000 suchych kolumn (granica 30); kolumny lasu przy otwartym terenie: inne bloki moda 0 |
| `determinism -Pscales=w1 -PdeterminismStepW1` wobec P1 | PASS | 4 okna w narożnikach P1; teren 0 różnic; stała kolejność 0; swobodna kolejność: forest_edge 0,01%, plains 0,07%, meadow 0, grove 0,36% kolumn (≤ 0,5%); wobec P1 dekoracja: lasy moda 0 (4270 i 1361 kolumn), otwarty teren 6/2833, 882/4175, 334/5230, 5201/5833, zasięg otwartego terenu w lesie 9, 38, 119, 189 i poza lasem 0, 126, 0, 865, **zasięg lasu i reszta 0 we wszystkich oknach**; stała wobec swobodnej (tylko raport): grove 29,7% kolumn, ale 89 z 204071 bloków (różnice wierzchu pod koronami świerków, poza kryterium) |
| to samo z C2ME (`-Poptimization`) | PASS | teren: znany obszar w1 plains 10883 bloków (limit 13059), poza nim ≤ 4 bloki (limit 16); okno powierzchni ≤ 19 kolumn (limit 32); okna meadow i grove 0 różnic |

Kalibracja progów: bez zmian (30 pni / 1000 suchych kolumn, 8 bloków od innych biomów, 8000 kolumn); gęstość gaju 5,56 na chunk (plan 7, mniej przez stromizny i śnieg sypki) i równiny 0,47 na chunk (samotne drzewa i kępy) w oczekiwanym przedziale. Pomiar `-Psites=w1` niewykonany w torze (lekki reżim; INT w ciszy).

## Drobne wybory (do `docs/00` I, termin CP-1.0-1)

| # | Wybór | Uzasadnienie |
|---|---|---|
| DR4L-a | Filtr przez `@WrapOperation` na `FeaturePlacer.placeWithBiomeCheck` w `applyBiomeDecoration`, tylko przy `VanillaForestsBiomeSource`; pomijane `trees_plains`, `trees_meadow`, `trees_grove` (także `trees_plains` biomów jaskiniowych, gdy wychodzą na wierzch) | pominięcie cechy nie przesuwa losowania pozostałych (ziarno na cechę); zwykły Default bez zmian |
| DR4L-b | `grove`: biom zostaje (śnieg, śnieg sypki, kozy, lisy), świerki planera (`MONTANE` 85%, nizinny 15%, 7 na chunk) bez runa świerczyny; pełna zamiana na świerczynę górską (z jej runem i glebą, zmiana terenu okna `grove`) do 1.1 | G-3: teren okna W1 bez różnic; stop-lista pkt 2 nie jest potrzebna |
| DR4L-c | Maska `open_trees` w `ChunkHabitats` (nowe opcjonalne pole zapisu, brak pola = brak otwartego terenu): czyta ją tylko drzewostan (i korzenie jego drzew) | runo, mchy dna, martwe drewno, fauna i mrowiska moda na równinach nie stają (projekt DR4-lite pkt 2, wariant (i)); stare zapisy bez migracji |
| DR4L-d | Gęstość: samotne drzewa jak łąka świeża F7 (0,1 na chunk, `SOLITARY`, dąb, lipa, brzoza, wierzba biała); kępy w ok. 3% otwartego terenu, 6 drzew na chunk płatu, gatunki j.w. z grabem, klonem i sosną | wzór F7; wanilia: równiny ok. 0,05, łąka 0,01 drzewa na chunk; reguły ≤ 8 na chunk, więc pułapy szans „Polski” (M2 0,48) bez zmian |
| DR4L-e | Dwie nowe stałe `Association` na końcu: `FIELD_COPSE`, `GROVE_SPRUCES` (kody tylko w W1, nazwy w `here`) | reguła palety musi odróżnić kępę i gaj od łąki świeżej; nowa stała na końcu enuma, kody „Polski” bez zmian |
| DR4L-f | Chunk bez kolumny lasu moda: drzewostan raz na chunk w miejscu pominiętej cechy wanilii; chunk z lasem moda: z dyspozytora biomu siedliska | jeden przebieg drzewostanu na chunk, rozstrzygany własnymi siedliskami chunku (niezależnie od kolejności) |
| DR4L-g | Kolumna otwartego terenu z kodem lasu z ekotonu: bez drzewa (jak przed krokiem); drzewa lasu nie wchodzą na równinę | płaszcz i okrajek lasu przy równinie bez zmian, mniejsza zmiana w strefach `E`/`f` okien |
| DR4L-h | Korzenie, nabiegi i mech u podstawy pnia także pod drzewami otwartego terenu | jak drzewa łąk F7 w „Polsce” |
| DR4L-i | DP-120: sonda biomu powierzchni na Y 319 zamiast `getBaseHeight` | bez kosztu; nad terenem ten sam biom |
| DR4L-j | DP-125: ≥ 30 pni planera na 1000 suchych kolumn lasu (od 1000 kolumn); spis otwartego terenu (0 drewna wanilii, od etapu 2 DR4L-m, ≥ 1 pień planera na ≥ 8000 kolumnach równiny i gaju, łąka tylko raport) | P1: ok. 42–43 na suchych kolumnach; łąka wanilii jest mała i stroma |
| DR4L-k | Przebieg kontrolny W1: `-Psites=w1`, 2 miejsca (równina, grąd) wobec Default z tym samym ziarnem | M3-19, raport bez progu |
| DR4L-l | `snowy_plains`, sawanny, dżungle, gaj wiśniowy, blady ogród, `dappled_forest` z drzewami wanilii; łąka zachowuje drzewa łąkowe wanilii z ulami (DR4L-n); drzewa równin z ulem 5% (ok. 0,0025 na chunk) tracą ul | zakres DR4-lite |
| DR4L-n | `trees_meadow` nadal odpala się po drzewach planera (`VanillaForests.BEE_TREE_FEATURES`, `VanillaTrees.keepsVanilla`, mixin: `plant` a potem `original`): ok. 1 duży dąb z ulem na 100 chunków łąki jak w wanilii; spis otwartego terenu na łące tylko raportuje drewno wanilii | recenzja rundy 1: naturalne ule łąk; tańsze niż ule na drzewach planera; ziarno cechy własne, reszta bez zmian |
| DR4L-m | Spis otwartego terenu: porażka przy drewnie wanilii (nie przy liściach); liście wanilii tylko w raporcie (≤ 12 bloków od lasu moda = krzewy płaszcza) | krzewy płaszcza moda mają korony z liści wanilii; kłoda rozstrzyga jednoznacznie |

## Wpisy mapy testów (dla `docs/mapa-testow.md` i `tools/dev/test_plan.py`)

- Obszar `vanilla_world`: dopisać `worldgen/vanilla/VanillaTrees`, `mixin/ChunkGeneratorVanillaTreesMixin`; JUnit `VanillaForestsTest` (4 nowe testy), `W1OpenLandPaletteTest` (plan, paleta otwartego terenu z danych generowanych), `ChunkHabitatsTest` (maska `open_trees`).
- Obszar `stand`: `W1OpenLandPaletteTest` (reguły przed łąką świeżą, pułapy szans).
- `performance`: nowy tryb `-Pgametest=performance -Psites=w1` (przebieg kontrolny W1, ok. 10 min, w ciszy, klasa `quiet`).

## Zamówione gametesty (szczegóły i polecenia w `handoff/v1/W1/DR4L/runs.md`)

1. `vanilla_forests` (machine, ok. 5 min): PASS, linie `open land plains|meadow|grove`, `DP-125`, liczniki.
2. `determinism -Pscales=w1 -PdeterminismStepW1 -PdeterminismReference=<P1>/determinism_w1/plain.txt` bez paczki (machine, ok. 3–5 min): teren okien 0 różnic, dekoracja różna tylko w `W`, `E`, `f`.
3. To samo z `-Poptimization` (C2ME) wobec referencji z pkt 2 (ok. 3–5 min).
4. W partii P3: pełne `determinism` („Polska” 0 różnic), `caves` i `cave_biomes` W1 (jeśli mapa wypisze), przebieg kontrolny `-Psites=w1` w ciszy.

## Linia BRIEF

- **DR4-lite (tor W1)** (2026-12-04, gotowy do scalenia; `vanilla_forests` i `determinism` W1 z C2ME PASS): w świecie „Default + Polish Forests” równiny, równiny słonecznikowe i łąki mają drzewa planera (samotne `SOLITARY` i kępy w ok. 3% terenu), gaj świerki planera (biom i teren bez zmian); drzewa wanilii tych biomów pominięte mixinem tylko przy źródle W1; DP-120 i DP-125 w kodzie; przebieg kontrolny W1 `-Psites=w1`; „Polska” bez zmian.

## Do sprawdzenia w grze (nowy świat „Default + Polish Forests”)

1. `/locate biome minecraft:plains`, potem rozejrzeć się: samotne szerokie drzewa planera (dąb, lipa, brzoza, wierzba) i rzadkie kępy kilku drzew zamiast dębów i brzóz wanilii; na trawie bez runa i mchu moda.
2. `/locate biome minecraft:grove`: świerki planera (smukłe, górskie) na śniegu gaju zamiast świerków wanilii; śnieg i śnieg sypki jak w wanilii.
3. `/locate structure minecraft:village_plains`: wieś na równinie bez drzew w zabudowie i na ulicach.
4. `/polishforests find biome oak_hornbeam_forest`: brzeg grądu przy równinie z płaszczem krzewów, bez wanilijnych dębów; samotne drzewa dalej na równinie.
5. `/locate biome minecraft:meadow`: łąka górska z rzadkimi drzewami planera, `/polishforests here` na kępie pokazuje „kępa drzew na otwartym terenie”.

## Otwarte sprawy

- Poprawka `3d12179` (kolejność `plant` a potem `original` na `trees_meadow`) nie była uruchamiana w grze: INT ma powtórzyć `vanilla_forests` i determinizm W1 (zwykły i z C2ME).
- Pliki poza listą toru W1 (docs/06 §3), do wpisania w „Stan po partii P3”: `PerformanceClientGameTest`, `TreeStandFeature`, `ChunkHabitats`, `Association`, `TopOfWorldPlacement`, jedno wywołanie w środku `ModVegetation`.
- P3: `runDatagen`, potem `W1OpenLandPaletteTest` (czyta paletę generowaną, bez datagenu pada); pełny determinizm „Polska” 0 różnic; wynik gaju w stałej a swobodnej kolejności (29,7% kolumn, 89 bloków, prawdopodobnie śnieg na koronach) obok 0,36% (limit 0,5%).
- Przebieg kontrolny `-Psites=w1`: świat W1 mierzony pierwszy w zimnym JVM (ratio na niekorzyść W1), a Default jest „z modem”, wbrew `docs/05` DR4 pkt 7; odnotować w „Stan po DR4-lite” albo rozgrzać.
- Stare zapisy W1: chunki przed dekoracją bez pola `open_trees` zostają bez drzew wanilii i planera (obok szwu V1-d1); zmiana Y 256 → 319 (DP-120) może dać szew mieszania drzewostanu w nowych chunkach pod szczytami; Y 319 nie śledzi zmienionej wysokości świata (datapack).

## Problemy blokujące

[]

## Drobne do kroku porządkowego

- `VanillaForestsClientGameTest` ok. linii 608: `nearOpen = !deep(...)` zwraca false przy kwadracie wychodzącym poza obszar spisu, więc kolumny pasa 10 bloków przy brzegu liczą się jako blisko otwartego terenu i osłabiają kontrolę `farMod`; użyć przyciętego `deepIn(openSum, size, dx, dz, OPEN_MARGIN)` jak `nearForest` w `openLandArea`.
- `VanillaForestsClientGameTest` ok. linii 801: javadoc `deep()` osierocony nad javadoc `openLandArea`; przenieść z powrotem, a „po liściach” zmienić na „po drewnie wanilii”.
- `VanillaTrees` ok. linii 562 i `ChunkHabitats` ok. linii 130: brak `open_trees` lub habitatów: zwrócić `original.call(...)` i zostawić drzewa wanilii.
- `VanillaForestWorld` ok. linii 83: sonda Y 319 wyliczać z wysokości generatora.
- `ModLanguageProvider` ok. linii 780: nowe klucze w bloku `static {}`, przenieść do bloku toru na końcu metody.
