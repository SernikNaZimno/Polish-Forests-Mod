stan: zamknięty
commit: 5729e1d

# Tor DR, krok DR2: osika i dąb bezszypułkowy

Propozycja toru DR dla INT (plan 1.1, `docs/05` §3 DR2). Plików tylko INT tor nie zmieniał; poniżej wpisy do przeniesienia. Etap 1 (bez zmian) na końcu pliku.

- **commity:** etap 1 `972017d` (WIP) i `20654c0` (propozycja); etap 2 `d40f6cd` (WIP), `447f5d5` (strojenie z przebiegów) i commit zamykający (ten plik)
- **baza kroku:** `d5861b8` (`main`, wydanie 1.0.0); `git fetch` przed etapem 2: nic nowego na `origin/main`
- **gałąź:** `v11/dr`

## Stan po etapie 2

- **Dąb bezszypułkowy `SESSILE_OAK`** (stała `Species` z M2, liczba porządkowa 17, bez zmiany) jako pełny gatunek planera:
  - bloki na końcach enumów za osiką (`TreeTrunk`, `StrippedTrunk`, `RootFlare`, `TreeFoliage`; rejestr tylko dopisywany): pień, okorowany pień, nabieg, liście, sadzonka, sadzonka w doniczce; nazwy en_us/pl_pl z enumów („Sessile Oak …”, „… dębu bezszypułkowego”); zakładka kreatywna iteruje enumy;
  - drewno dębu wanilii (kłoda, okorowana kłoda; `#polishforests:sessile_oak_logs` w `#minecraft:oak_logs`);
  - kształt BROAD jak dąb, węższy i regularniejszy: promień korony 2,2/4,4/5,5 (dąb 2,6/5,4/6,8), przewodnik z bocznymi gałęziami do szczytu zamiast rozwidlenia w konary (dąb 3 konary), nieco wyższy; samotne dojrzałe drzewa okapu: wysokość śr. 27,7 (dąb 27,3), szerokość korony 13,6 (dąb 16,1); sadzonki: mała, średnia, duża wyraźnie różne (`SaplingSizeTest`); korzenie jak dąb (`RootPlan`);
  - cechy jak dąb (`SpeciesTraits`): marcescencja 0,5/0,4/0,0, formy zamierania 0,45/0,30/0,17/0,08, złom 0,6–0,85, sucha wierzchołkowa korona;
  - krzywa liści: rozwój liści 6,4 (dąb 6,1), lato ciemniejsze (`0x485830`, lato `#508330`, ΔE 7,4 od dębu, ≥ 6 od wszystkich), jesień żółtobrązowa → rdzawa (23,8 → 25,2), suche liście zimą u młodych drzew jak u dębu;
  - grafika z `tools/art`: własna kora (bruzdy płytsze i gęstsze niż u dębu, 2 warianty), sadzonka; czoła, okorowany pień i gałązki z dębu (`ModBlockModels`); `checkArt` 254 tekstury, lint przechodzi, `CREDITS.md` aktualny, żaden istniejący PNG bez zmian.
- **Zasięg dębu bezszypułkowego (M3-11, ZM-6):** `SpeciesRamp.sessileOak(o, p, shift)` (część O i P na chunk: O ≥ 0,35 lub P ≥ 0,40, rampa 0,10, przesunięcie szumem rampy ±0,05, jak w `SpeciesRangeRampFeasibilityTest` z DR0), `sessileOakHeight(h)` (H ≤ 600 m, rampa 100 m na kolumnę) i `sessileOakField(...)` (pole na kolumny chunku jak `larchField`). `TreeStandPlan.Stand` ma pole `sessileOakRange`; ustawiają je `TreeStandFeature.plant` i uprząż kosztu.
- **Podział dębów (`TreeStandPlan.Split`, nowa sól `SPLIT_SALT`):** w każdej warstwie (okap, podokap, odnowienie, luki) drzewo `from` (dąb) staje się `to` (dąb bezszypułkowy) z szansą `share × zasięg`; bez pola zasięgu 0. Podział zmienia tylko gatunek drzewa, nigdy to, czy rośnie (`StandVacancies` bez zmian). Kodek palety `split` (`from`, `to`, `share`, `range`). Udziały w zasięgu:
  - bór mieszany 0,8 (okap podstawowy So 55 / Dbb 20 / Db 5, ZHL So 70 / Dbb 20 z modrzewiem i brzozą),
  - las mieszany 0,55, grąd 0,4 (Galio-Carpinetum na zachodzie i południu), buczyna niżowa (oba wpisy) 0,5 domieszki dębu.
- **Grupy klonalne osiki (`TreeStandPlan.Clones`, pole `feature.stand.aspen_clone`, sól `CLONE_SALT`):** krata 32 bloków; w każdym oczku środek w losowym miejscu i promień 4–8 bloków; oczko czynne z szansą `udział / CLONE_COVER` (`CLONE_COVER` ≈ 0,115, średnie pole dysku na oczko), więc grupy zajmują ok. `udział` powierzchni. Kandydat w czynnym dysku, który rośnie w okapie podstawowym (nie w typie składu) albo jako młode drzewo odnowienia (odrośla korzeniowe, pod okapem i w lukach), dostaje osikę. `TreeStandPlan.cloneOf(seed, x, z, udział)` to czysta funkcja kolumny. Udziały (`ModVegetation`, stałe toru na końcu klasy: `ASPEN_MANAGED` 0,012, `ASPEN_NATURAL` 0,02): bór mieszany i las mieszany 1,2% / 2% (gospodarczy / naturalny), grąd 0,6% / 1,5%; buczyna bez osiki. Kodek palety `clones` (`trees`, `managed_share`, `natural_share`).
  - Strojenie z karty: przy dyskach 5–11 i udziałach 2% / 4% powierzchnia REAL nat1 boru mieszanego (drągowina, gęsty okap) miała 9% osiki w a1 (✗), przy 4–10 i 1,5% / 3% oraz 1,2% / 2% nadal 6,9% (trzy grupy o progach poniżej 0,7% w jednej powierzchni 0,64 ha); dyski 4–8 i odrośla w odnowieniu: 4,8% (✓), a grupy nadal ≥ 3 pnie w ≥ 50% wystąpień.
- **Karta norm:** klucz składu `aspen` (przed `other`) z normą N3 0–5% dla bn, bm, ln, lm [S R-eko §3.2]; kontrola `X.sessile_oak_of_oaks` (udział dębu bezszypułkowego w dębach a1, bez normy); oba dęby nadal liczą się jako `oak` w N3.
- **Gametesty:** `-PfaunaOnly=squirrel` (`FaunaTrials`, `FaunaCensus`: tylko próby wiewiórki); `SquirrelTrials.board`: tablica 33 × 33 z 5 dojrzałymi osikami i 2 dębami bezszypułkowymi, 12 wiewiórek, liczy próbki na pniach osiki (0 = błąd). `SaplingSamples`: przed ścinką czeka (do 100 ticków), aż byty tykają wokół drzewa (poprawka „logs 0” małych drzew po skoku, widocznego od 2026-11-12). Dąb bezszypułkowy na tablicach `deadwood`, `felling`, `roots`, `samples`.

Testy JUnit etapu 2: nowe `StandDr2Test` (pokrycie grup, osika w planach, podział dębów, pole zasięgu) i `SessileOakStepDr2Test` (stałe, drewno, kształt, cechy, krzywa); poprawione `AspenStepDr2Test` (osika już nie ostatnia w enumach bloków), `SpeciesTraitsTest` (dąb bezszypułkowy jak dąb), `StandPlanHashTest` (nowe hasze DR2; paleta bez grup i podziału = DR1), `TreeShapePlanTest.theDefaultFormKeepsTheTreesOfTheEarlierSteps` (osika i dąb bezszypułkowy pominięte przed losowaniem żądań), `ForestCensusTest` (kolejność metryk).

Liczby z JUnit (plany wygenerowanej palety, 32 × 32 chunki, drzewostany dojrzałe, pole zasięgu 1):

| las | drzewostan | osika w a1 | grupy | grupy ≥ 3 pnie | pni na grupę | Dbb wśród dębów |
|---|---|---|---|---|---|---|
| bór mieszany | naturalny | 2,0% | 33 | 58% | 2,9 | 80% |
| bór mieszany | gospodarczy | 1,6% | 30 | 87% | 5,1 | 81% |
| las mieszany | naturalny | 2,1% | 33 | 58% | 3,4 | 55% |
| las mieszany | gospodarczy | 1,6% | 30 | 87% | 5,1 | 55% |
| grąd | naturalny | 1,9% | 31 | 68% | 3,6 | 38% |
| grąd | gospodarczy | 0,8% | 17 | 76% | 4,8 | 40% |
| buczyna niżowa | naturalny / gospodarczy | 0 | 0 | — | — | 53% / 50% |

Poza zasięgiem i bez pola zasięgu: 0 dębów bezszypułkowych; liczba drzew i suma dębów jak bez podziału. Pokrycie grup (pas 4096 × 4096, co 2 bloki): 2,00% przy udziale 0,02, 4,01% przy 0,04. Pnie grupy liczone ze wszystkich warstw (okap i odnowienie).

Gametesty etapu 2 (slot machine, każdy po straży gry użytkownika; czekanie na grę użytkownika 0 s, na sloty innych torów ok. 55 min):

- `slice -Psites=saplings` (5 min 48 s, przed DR2-r, czyli z koroną dębu bezszypułkowego na 2 konarach; po DR2-r przechodzi `SaplingSizeTest`): **0 problemów**, 63 ścinki ręczne bez „logs 0” (poprawka oczekiwania na byty działa; w przebiegach 2026-11-12 i etapu 1 małe drzewa 9 gatunków dawały 0 kłód); osika 1/6/17 kłód (mała, średnia, duża), dąb bezszypułkowy 2/11/16, rozkład sadzonek dębu bezszypułkowego 7/12/5 z 24, spadek do małego drzewa pod sufitem i blokada przy suficie 2 bloki jak u innych gatunków. Pierwszy przebieg: 3 problemy „fell aspen: no tree”, bo lokalny datagen z nieaktualną pamięcią podręczną (`src/main/generated/.cache` po `git checkout -- src/main/generated` z etapu 1) nie dopisał `#polishforests:aspen_logs` do `#minecraft:logs_that_burn`; po datagenie bez pamięci podręcznej przebieg czysty. **Dla INT:** przed datagenem usuwać `src/main/generated/.cache`, jeśli `src/main/generated` przywracano z gita.
- `slice -Psites=none -PnormsForests=mixed_pine_forest,mixed_forest` (5 przebiegów po ok. 4,5 min: strojenie grup osiki, wyżej, i ostatni po DR2-r): ostatni przebieg wobec karty DR1 (`table.py --compare docs/wycinek/dr1/karta-norm-dr1.csv`): **nowe ✗: 0, znikłe ✗: 0, ✗ 28 jak w DR1**, zmienione werdykty 3 z 1428 (tylko ≈/✓). `N3.aspen`: BMśw 0–4,8% ✓ we wszystkich powierzchniach, LMśw 0–1,5% ✓. `X.sessile_oak_of_oaks` w powierzchniach BMśw 60–90% (≥ 1/3 ✓; GAME gosp2, świerczyna sadzona, 0 z kilku dębów), LMśw 19–72%. `N3.oak` bez nowych ✗ (oba dęby liczone razem).
- `fauna -PfaunaOnly=squirrel`: tablica prób DR2 (REAL N, 5 osik i 2 dęby bezszypułkowe): 12 wiewiórek, 12 żywych po 2400 tickach, **utknięte 0**, 28 wspięć, 221 próbek na pniu osiki, 89,6% próbek na drzewach. Przebieg przerwany (`tools/dev/kill-stale-gametest --folder pl-v11-dr`) po 22 min, bo filtr wiewiórki uruchamia też pełne próby wiewiórki w kolejnych światach (ponad limit 10 min); tablica DR2 przeszła w pierwszym świecie. **Dla INT:** pełne `fauna -PfaunaOnly=squirrel` trwa ponad 20 min (do skrócenia w kroku porządkowym: tablica DR2 tylko w jednym świecie albo osobny filtr).
- Etap 1 (wyniki uruchamiacza): `leaves` 0 FAIL, `deadwood` 0 bez podparcia; `samples` i `felling` z FallingTree zatrzymane przez IO zapisu świata (środowisko, nie kod) — do powtórzenia u INT razem z dębem bezszypułkowym.

Odstępstwa:

- Rejestr: +12 bloków (osika 6, dąb bezszypułkowy 6), nie ok. +24 z szacunku planu [S R-tech §2.1]: oba gatunki bez własnych zestawów drewna (drewno wanilii, U-8). Migawkę rejestru i `src/main/generated` regeneruje INT; do tego w torze nie przechodzą `RegistrySnapshotTest`, `SpeciesCompletenessTest`, `TreeWoodTest.logDropsFollowTheLootTables`.
- LMw nie ma osobnej palety (wchodzi w las mieszany `MIXED_FOREST`), więc osika LMw to osika lasu mieszanego; buczyna niżowa ma w planie domieszkę dębu, nie osiki.
- Świat zmienia się celowo w lasach z grupami i podziałem (bór mieszany, las mieszany, grąd, buczyna niżowa) w obu światach („Polska” i W1). `determinism` i bramka kosztu u INT (niżej).

## Drobne wybory (do `docs/00` I)

Etap 1: DR2-a … DR2-h (tabela na końcu pliku).

| Id | Wybór | Uzasadnienie |
|---|---|---|
| DR2-i | W1 (świat „Default + Polish Forests”, bez modelu wysokości): zasięg dębu bezszypułkowego tylko z części O i P, stały w chunku | W1 nie ma H; O 0,45 i P 0,65 W1 (`VanillaForests`, „rampa pełna”) dają pełny zasięg w całym świecie, jak buk i jodła |
| DR2-j | Grupy klonalne jako dyski na kracie 32 bloków (środek i promień 4–8 z haszu oczka), nie drzewo mateczne z odroślami wokół | czysta funkcja kolumny (niezależna od kolejności chunków, bez pamięci); skutek ten sam: kępy osobnych pni; dyski do 8 bloków, bo większe przekraczały 5% a1 w gęstej powierzchni karty |
| DR2-k | Grupy w okapie podstawowym (nie w typach składu) i w całym odnowieniu (odrośla korzeniowe), nie w podokapie | typy składu (brzezina, sosna i świerk sadzone) mają własny okap; odrośla dają grupie pnie bez podnoszenia udziału w a1 (N3) |
| DR2-l | Podział dębów (`Split`) zamiast osobnych wpisów dębu bezszypułkowego w paletach | jeden parametr na las, zasięg jako pole jak u modrzewia; wagi palet i inne drzewa bez zmian (hasz bez podziału = DR1) |
| DR2-m | Udziały: osika 1,2% / 2% (gospodarczy / naturalny), grąd 0,6% / 1,5%; Dbb wśród dębów w zasięgu: BMśw 0,8, LMśw 0,55, grąd 0,4, buczyna 0,5 | stałe toru w `ModVegetation` (ZM-9); Os 1–5% [S R-eko §3.2], Dbb ≥ 1/3 dębów BMśw [Ź R-eko §2.1 N3], ZHL [Ź R-eko §2.5]; do strojenia po grze |
| DR2-n | `Layers.with(compositions, admixture)` zachowuje grupy i podział; zdejmuje je `withDr2(null, null)` | wariant `ForestIsolationTest` (typ składu wyłączony) nie może gubić grup poza swoim pasem |
| DR2-o | Lato dębu bezszypułkowego `0x485830` (ciemniejsza, chłodniejsza zieleń) | `FoliageCurveTest` ΔE ≥ 6; pierwszy wybór (`0x4E7444`) dawał ΔE 3,8 od dębu |
| DR2-p | Kora dębu bezszypułkowego własna; czoła, okorowany pień i gałązki z dębu | drewno dębu wanilii; gałązki obu dębów z daleka nie do odróżnienia |
| DR2-q | Kontrola `X.sessile_oak_of_oaks` w karcie bez normy | poza zasięgiem 0% jest poprawne; warunek „≥ 1/3 w zasięgu” sprawdza `StandDr2Test` |
| DR2-r | Dąb bezszypułkowy bez rozwidlenia w konary (`limbs` 0), przewodnik do szczytu | u Dbb przewodnik często biegnie w głąb korony; 2 konary w wąskiej koronie dawały płaski, niski wierzchołek (średnia sadzonka 18,5 wobec 17 małej, `SaplingSizeTest` żąda ≥ 3 bloków różnicy) |

## Wpisy do `docs/mapa-testow.md` i `tools/dev/test_plan.py`

- Obszar `stand`: `StandDr2Test` (grupy klonalne osiki, podział dębów, pole zasięgu Dbb, ok. 40 s) obok `StandCompositionDr1Test`.
- Obszar `blocks`: `SessileOakStepDr2Test` obok `AspenStepDr2Test`.
- Obszar `stand`: `StandPlanHashTest` ma trzecią trójkę haszy (DR2); `ForestIsolationTest` przechodzi z grupami i podziałem.
- Obszar `fauna`: `./gradlew runClientGameTest -Pgametest=fauna -PfaunaOnly=squirrel` (tablica prób wiewiórki na osikach).

## Gametesty zlecone INT (slot machine)

1. `determinism -PdeterminismStepZones -PdeterminismStepStands -PdeterminismReference=<DR1>/plain.txt` (krok drzewostanu: świat zmienia się celowo w BMśw, LMśw, grądzie i buczynie).
2. Pełna karta `slice -Psites=none` i `table.py --compare docs/wycinek/dr1/karta-norm-dr1.csv --fail-on-new` (liczba ✗ nie wyższa niż po DR1, także grąd i buczyna).
3. `vanilla_forests` (W1: grupy i podział w lasach W1).
4. `slice -Psites=samples`, `slice -Psites=saplings` (po DR2-r) i `slice -Psites=felling -PtreeFelling=fallingtree` (bloki i ścinka osiki i dębu bezszypułkowego; w etapie 1 `samples` i `felling` zatrzymane przez IO zapisu świata).

## Bramka kosztu (INT, slot quiet, noc)

`./gradlew costTest -PstandCostSet=all` ABBA wobec bazy `d5861b8`, ≤ 1,02 w grądzie i buczynie — już w `quiet-pending.md` INT. Koszt dodany: na kandydata jedno `cloneOf` (9 oczek kraty) tam, gdzie paleta ma grupy, i jedno losowanie podziału na dąb.

## Linia do `docs/BRIEF.md`

DR2 (`v11/dr`, zamknięty): osika w grupach klonalnych (ok. 1,5–2% okapu BMśw i LMśw, ok. 1–2% grądu, pole `feature.stand.aspen_clone`) i dąb bezszypułkowy (pełny gatunek, drewno dębu, zasięg `SpeciesRamp.sessileOak`, ≥ 1/3 dębów BMśw w zasięgu); `SpeciesTraits` (ZM-8), +12 bloków; bramka ABBA i `determinism` u INT.

## Do sprawdzenia w grze

1. `/polishforests find biome mixed_forest`, potem `/season set mid_autumn`: kępy osik (kilka–kilkanaście pni blisko siebie), żółte do czerwonopomarańczowych, między dębami i sosnami; w lukach młode osiki.
2. `/polishforests find biome mixed_pine_forest` w zachodniej części świata (zasięg Dbb): część dębów ma węższą, regularniejszą koronę i ciemniejsze liście (w F3 blok `polishforests:sessile_oak_trunk`); na wschodzie i powyżej ok. 600 m tylko dąb szypułkowy.
3. `/polishforests find biome oak_hornbeam_forest` i `/polishforests find biome lowland_beech_forest`: dęby obu gatunków; w buczynie bez osik.
4. Ścięty dąb bezszypułkowy daje kłody dębu wanilii, osika kłody topoli; okorowanie siekierą daje okorowany pień gatunku.
5. Sadzonka dębu bezszypułkowego (zakładka moda) z mączką kostną rośnie w trzech rozmiarach; `/season set mid_winter`: młode dęby bezszypułkowe trzymają suche brązowe liście.
6. Wiewiórka przy osikach (`/polishforests find biome mixed_forest`) wchodzi na pień i schodzi, nie utyka.
7. Zakładka kreatywna: bloki dębu bezszypułkowego z teksturami (bez szachownicy) i nazwami „Sessile Oak …” / „… dębu bezszypułkowego”.

## Drobne wybory nowe (do potwierdzenia przy CP-M3-1)

- Grupy osiki to dyski na kracie, niezwiązane ze skrajami lasu i lukami (plan: „pionier skrajów i luk”); DR2-j opisuje dyski, ale nie utratę preferencji skraju. Do rozważenia: ważenie szansy oczka odległością od luki lub skraju (nowa sól, hasze palet bez grup bez zmian).
- Norma N3 dla osiki to 0–5%, więc karta nie wykryje braku osiki; rozważyć dolną granicę na poziomie lasu.
- Bór mieszany naturalny trzyma sosnę 55 (gospodarczy 65), nie „So 70 / Dbb 20” z planu; Dbb 20 powstaje tylko z podziału.
- Dla gosp2 (GAME) nie podano zasięgu dębu bezszypułkowego; `X.sessile_oak_of_oaks` liczone bez współczynnika zasięgu. INT przy pełnej karcie podaje współczynnik zasięgu środka powierzchni.

## Otwarte sprawy

- Oczekiwane porażki JUnit na gałęzi toru (bez datagenu): `RegistrySnapshotTest`, `SpeciesCompletenessTest`, `TreeWoodTest.logDropsFollowTheLootTables`, `StandDr2Test`, `StandPlanHashTest.plansAsBeforeTheStepInOneAndFourThreads`. INT po `runDatagen` (z usuniętym `src/main/generated/.cache`) uruchamia `StandDr2Test`, `StandPlanHashTest`, `ForestIsolationTest` i potwierdza trójkę haszy DR2.
- `fauna -PfaunaOnly=squirrel` trwa 22 min (limit 10); `saplings` uruchomione przed DR2-r: powtórzyć u INT.

## Problemy blokujące

[]

## Drobne do kroku porządkowego

1. `TreePalette.Clones`: kodek przyjmuje udziały do 0,2, a konstruktor `TreeStandPlan.Clones` rzuca wyjątek powyżej `CLONE_COVER` (ok. 0,1145); użyć `Codec.floatRange(0, CLONE_COVER)` lub `DataResult.error`. Także: `Split` z zasięgiem `larch` i `Admixture` z `sessile_oak` są po cichu traktowane jako bez zasięgu; odrzucać.
2. `TreeStandFeature` (ok. l. 334): pole zasięgu dębu bezszypułkowego liczone w każdym chunku, także w paletach bez podziału; budować tylko przy palecie z podziałem (flaga w konstruktorze) lub leniwie, jeśli bramka ABBA przejdzie.
3. `ForestNorms` (ok. l. 1019): grupy osiki ważyć ku lukom i skrajom; dolna granica osiki; sprawdzić udział sosny w BMśw.
4. Gametesty: tablica DR2 w jednym świecie lub osobny filtr (`-PfaunaOnly=squirrel_board`); `saplings` po DR2-r u INT.
5. Kod kosmetyczny: wybór tekstur w `ModBlockModels` (`twigsTexture`, `thickBarks`) przenieść do tabeli cech; komentarz w `StandDr2Test` (ok. l. 126) ma stare udziały (2%/4%, 1%/3%), faktyczne 1,2%/2% i 0,6%/1,5%.
6. Strażnik ZM-8 w `SpeciesTraitsTest` (ok. l. 130) liczy tylko `== Species.X` i `!= Species.X`; rozszerzyć o etykiety `case` i porównania `TreeFoliage.`/`TreeTrunk.` z listą dozwolonych albo przenieść nawyk korzeni i korę bazową do `SpeciesTraits`.

## Etap 1 (z `20654c0`, bez zmian)

### Stan po etapie 1

Zrobione:

- **`SpeciesTraits` (DP-10, ZM-8).** Nowa klasa `worldgen/tree/SpeciesTraits`: jedna tabela cech gatunku (`EnumMap`, wpis dla każdej stałej `Species`, `complete()`): iglasty, zimozielony, marcescencja (szansa i udział drągowiny, szansa okapu), odrośla pniakowe, niskie rozwidlenie, podszyt, długa korona, owocowanie, odrośla korzeniowe (`suckers`, nowe, dla osiki), sposoby zamierania (4 udziały), zakres wysokości złomu, sucha wierzchołkowa korona. Czytają ją `TreeFoliage.conifer/evergreen/marcescent`, `SpeciesShape.stoolChance/lowFork/understory/longCrown`, `DeadwoodPlan` (iglaste, formy zamierania, złomy), `ProceduralTreeFeature.marcescentChance/Share`, `TreeFruit.fruiting`, `ForestCensus.CONIFERS`. **Świat bez zmian z konstrukcji:** wartości przepisane 1:1 z zastąpionych `switch` i literałów (pilnuje `SpeciesTraitsTest.traitsAreThoseOfTheCodeBeforeDr2`).
- **DP-10:** `CrownCover.pole` bierze progi gołego słupa ze stałych planera (`TreeShapePlan.SUPPRESSED_HEIGHT`, `SUPPRESSED_LEAVES`, obie 12 jak literały), `StandCrownCoverTest` rozpoznaje iglaste po archetypie planera (`SpeciesShape.of(s).archetype().conifer()`), nie po liście SCOTS_PINE/SPRUCE.
- **ZM-8, strażnik:** `SpeciesTraitsTest.noNewSpeciesChecksOutsideTheTable` liczy `== Species.X` / `!= Species.X` w `src/main/java` i `src/client/java` (poza `SpeciesTraits`) i pozwala tylko na stan po DR2: `ProceduralTreeFeature` 2 (bloki pnia sosny i kosodrzewiny), `DeadwoodFeature` 1 (brzoza), `LeafFall` 1 (sosna), `DeadwoodPlan` 1 (talerz świerka). Nowa cecha → tabela.
- **M3-26:** usunięte `Species.substitutePath` i bliźniaki zastępstw M2 w `TreeStandFeature` (pole, licznik `TWINS`, `twin()`, użycie w pętli sadzenia; od F7 żadna paleta nie ma `tree_substitute`, więc bliźniak był zawsze −1). `TWIN_SALT` zostaje jako „wycofana, nigdy nie używać ponownie”. Uprząż kosztu i statystyki `slice` bez bliźniaków. `ModTrees.M2_SHRUBS` zostaje.
- **Osika `ASPEN`** (ostatnia stała `Species`, `TreeTrunk`, `StrippedTrunk`, `RootFlare`, `TreeFoliage`; rejestr tylko dopisywany, 6 bloków: pień, okorowany pień, nabieg, liście, sadzonka, sadzonka w doniczce, i 5 przedmiotów):
  - kształt SLENDER (archetyp brzozy), wyższa i węższa od brzozy, pędy wznoszące (bez zwisających końców brzozy: w `TreeShapePlan.slender` zwisający koniec pędu tylko przy `bend < 0`, brzoza bez zmian); samotne dojrzałe drzewa okapu: wysokość śr. 23,9 (brzoza 21,0, dąb 27,3), szerokość korony 7,4 (brzoza 8,4, dąb 16,1), najniższy liść na 0,41 wysokości (brzoza 0,33);
  - kora zielonkawoszara z ciemną, spękaną podstawą (`aspen_base_bark` na pniu i nabiegu od promienia 4 w górę), czoła i okorowane czoło z topoli wanilii, własna tekstura okorowanego pnia;
  - krzywa liści: zielone lato (`0x5CB06C`, ΔE ≥ 6 od innych gatunków), jesień złocistożółta (krok 21,4) → pomarańczowa (22,3) → czerwonopomarańczowa (23,0), bezlistna zima z mgiełką gałązek;
  - drewno topoli wanilii (kłoda i okorowana kłoda), sadzonka S1 (trzy rozmiary jak inne gatunki), ścinka G1 (tablice gametestu `felling`), korzenie (`RootPlan`: płytki system, nabieg wąski), martwe drewno z przewagą złomów i drzew złamanych (formy 0,40/0,20/0,30/0,10, złom 0,3–0,7 wysokości);
  - nazwy en_us/pl_pl z datagenu (blok `SPECIES.put("aspen", …)` toru na końcu `ModLanguageProvider`: „Aspen …”, „… osiki”, „Osika”).
- **`tools/art`:** słownik gatunku `SPECIES_ART` i funkcja `species_textures` (kora, kora podstawy, liście, okorowany, sadzonka, gałązki); osika jako pierwszy wpis. `checkArt`: 251 tekstur zgodnych, lint przechodzi, `CREDITS.md` aktualny; **żaden istniejący PNG nie zmienił się** (wynik bit w bit).
- **Gametesty:** osika na listach tablic `deadwood`, `felling`, `roots`, `samples` (upuszczone przedmioty); `leaves`, `saplings`, `trees` iterują enumy.
- **Osiki nie ma jeszcze w żadnej palecie** (grupy klonalne i domieszka to etap 2), więc świat „Polska” i W1 bez zmian poza nowymi blokami.

**Oczekiwane porażki toru po etapie 2 (czytają `src/main/generated`, które INT regeneruje):** `StandDr2Test` (2 testy), `StandPlanHashTest.plansAsBeforeTheStepInOneAndFourThreads` (skrót planów liczy paletę z grupami i podziałem), do tego `RegistrySnapshotTest`, `SpeciesCompletenessTest`, `TreeWoodTest.logDropsFollowTheLootTables`. `ForestIsolationTest` przechodzi w torze tylko dlatego, że wygenerowana paleta nie ma grup ani podziału. **Kolejność INT:** po `runDatagen` (przedtem usunąć `src/main/generated/.cache`) powtórzyć `StandDr2Test`, `StandPlanHashTest` i `ForestIsolationTest`; `StandDr2Test` bez pól DR2 w palecie pada czytelnym komunikatem „regenerate it”.

Odstępstwa: migawka rejestru i `src/main/generated` dla INT (niżej); `SpeciesCompletenessTest`, `RegistrySnapshotTest` i `TreeWoodTest.logDropsFollowTheLootTables` w torze nie przechodzą do datagenu INT (czytają `src/main/generated`). Dąb bezszypułkowy to etap 2. Pomiarów brak (lekki reżim V1-3; świat bez zmian, więc bramka kosztu ma sens dopiero po etapie 2).

### Drobne wybory (do `docs/00` I)

| Id | Wybór | Uzasadnienie |
|---|---|---|
| DR2-a | Cechy gatunku jako `final class` z `EnumMap` i budowniczym, nie pola enumu `Species` | `Species` jest w pakiecie siedlisk i nie zależy od drzew; tabela w `worldgen/tree` obok planera; test kompletności jak dla `SpeciesShape` |
| DR2-b | Strażnik ZM-8 jako liczba porównań `Species.X` na plik (dozwolona lista w teście) | prosty, odporny na formatowanie; dopisanie gatunku nie wymaga zmian strażnika, nowa cecha poza tabelą go łamie |
| DR2-c | `TWIN_SALT` zostaje w kodzie (javadoc: wycofana) | sól raz użyta nie może wrócić z innym znaczeniem (zasada nowych soli) |
| DR2-d | Ciemna podstawa osiki przez korę „grubą” od promienia 4 (`THICK_FROM = 4`) na pniu i nabiegu | u osiki ciemna, spękana kora tylko u nasady starych pni; promień ≥ 4 to dolna część pnia drzew dojrzałych i nabiegi; inne gatunki bez zmian (`thickBarks` = `null`) |
| DR2-e | Czoła pnia i okorowanego pnia z topoli wanilii, okorowany pień z własną teksturą | drewno topoli wanilii (U-8), jak topola F5; własny okorowany, bo kolor drewna osiki jaśniejszy niż kora |
| DR2-f | Zwisające końce pędów SLENDER tylko przy `bend < 0` | osika ma pędy wznoszące; brzoza (`bend < 0`) blok w blok bez zmian |
| DR2-g | Lato osiki `0x5CB06C` zamiast zieleni bliskiej wiązu | `FoliageCurveTest.summerColorsOfTheSpeciesAreDistinct` (ΔE ≥ 6); osika ma chłodniejszą, jaśniejszą zieleń niż wiąz |
| DR2-h | Brak odrośli pniakowych osiki (`stoolChance` 0), nowa cecha `suckers` | `docs/05` DR2: klony to osobne pnie z planu drzewostanu (etap 2), nie pnie jednego drzewa |

### Wpisy do `docs/mapa-testow.md` i `tools/dev/test_plan.py`

- Obszar `stand` (i `unit`): `SpeciesTraitsTest` — dla `worldgen/tree/SpeciesTraits.java` i każdej zmiany w `src/main/java/pl/polishforests/worldgen/` oraz `season/` (strażnik ZM-8, ok. 1 s).
- Obszar `blocks`: `AspenStepDr2Test` (stałe osiki na końcach enumów, drewno topoli, kształt, krzywa) obok `ModCreativeTabTest`.
- Obszar `art`: `species_textures` w `tools/art/recipes.py` (nowe gatunki dopisują słownik w `SPECIES_ART`).
- `TatraStonePineStepTT4Test.blocksOfTheNewSpecies` sprawdza teraz stałą liczbę porządkową STONE_PINE (27) i osikę za nią.
