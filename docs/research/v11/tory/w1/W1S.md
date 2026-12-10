stan: zamknięty (runda poprawek 1, 2026-12-09)
commit: 99ea056

# Tor W1, krok W1S (plan 1.1): opcja „Gleby moda” w świecie „Default + Polish Forests”

Propozycja toru dla INT (plan `docs/07` §2.5 „W1S”, `docs/00` I.22, G11-6b). Baza kroku: `2ef2f85` (DR4R po rundzie 1, po `git merge origin/main`). Gałąź `v11/w1`, worktree `pl-v1-w1`.

## Stan po W1S, etap 1 (2026-12-09)

**Co zrobiono:**

- **Opcja świata** `W1Options` (rekord, `worldgen/vanilla`) zapisana razem ze źródłem biomów `polishforests:vanilla_forests` w danych świata (pole `mod_soils` w kodeku `VanillaForestsBiomeSource.CODEC`, jak ustawienia „Polski” w kodeku generatora). Pole zapisywane zawsze (także `false`), brak pola = wyłączona (`W1Options.OLD_WORLD`), więc stare światy W1 generują nowe chunki jak w DR4R, bez szwu. Preset `default_polish_forests.json` (zasób ręczny, nie datagen) dostał `"mod_soils": true` — nowe światy mają opcję włączoną.
- **Profil gleby** `W1Soils` (czysta Java): kolumna z kodem siedliska (`eligible`: las moda, także las siedliskowy DR4R, drzewostan otwartego terenu `STAND`, otwarty teren — łąka, kępa, gaj, wrzosowisko; nie rzeki, morza, plaże) dostaje profil suchej kolumny jak w „Polsce” (`SoilBlocks.dry` przez nowe `SurfaceBuilder.soilProfile`, te same szumy płatów co `soilTop`, więc wierzch lasu moda poza lasem siedliskowym jest ten sam co bez opcji), a pod nim osady podłoża gleby (`W1Soils.deposit`, przez nowe `SoilBlocks.at` = reguły `ChunkSurface.deposit`): piasek pod bielicami i glebami rdzawymi borów i wrzosowisk, glina zwałowa (ziemia, potem glina) pod glebami brunatnymi grądu, buczyny i łąki, torf (błoto na glinie) pod glebami torfowymi i murszowymi olsu i boru bagiennego, mady (ziemia, potem piasek) pod glebami aluwialnymi łęgów, zwietrzelina fliszu pod glebami górskimi; do `MAX_DEPTH` = 8 bloków.
- **Zapis w świecie** (`VanillaForestWorld.soilProfiles`, na końcu TERRAIN zamiast `soilTops`, gdy opcja włączona): tylko kolumny suche, poza elementami budowli (`pieceDistance > 1`, jak `soilTops`), z wierzchem „luźnego gruntu wanilii” (`looseGround`: trawa, ziemia, ziemia gruboziarnista, bielica, ziemia ukorzeniona, błoto). Zastępowany jest tylko ciągły odcinek luźnego gruntu od wierzchu (zatrzymuje się na pierwszym innym bloku: skała, terakota, powietrze jaskini, woda), więc kształt terenu, skały, jaskinie i budowle zostają wanilii; piasek, śnieg, lód, skała i grzybnia na wierzchu zostają (pustynie, plaże, stoki śnieżne, szczyty, wyspy grzybowe). Najniższy blok, który byłby piaskiem albo żwirem nad jaskinią, zostaje blokiem wanilii (nie spadnie). Las siedliskowy ma przy opcji **własną** glebę (nie gospodarza, jak w rundzie 1 DR4R), a przejścia gleb (`blendSoil`, Z10) widzą wszystkie kolumny po własnym kodzie.
- **Ekran „Dostosuj”** typu świata W1: `W1PresetEditor` (mixin `WorldCreationUiStateMixin` zwraca go dla `default_polish_forests`) i `W1WorldOptionsScreen` z jednym przełącznikiem „Gleby moda” (podpowiedź wł./wył.); „Gotowe” daje nadświatowi nowy generator szumu z tymi samymi ustawieniami i nowym źródłem z opcją (`replaceOverworldGenerator`). Klucze `polishforests.w1_options.*` (en_us, pl_pl) w `ModLanguageProvider.w1Options` (własny blok na końcu klasy, wołany po `english`/`polish`).
- **Gametesty (kod):** `vanilla_forests -Psites=soils` (`W1SoilCensus`): dwa światy tego samego ziarna (preset z opcją, opcja wyłączona przez `W1PresetEditor.apply`), 4 × 4 chunki wokół 4 wymaganych i 7 opcjonalnych celów, porównanie kolumn na końcu TERRAIN: wysokości i każdy blok poza oknem gleby identyczne, w oknie tylko luźny grunt → blok gleby, każda kolumna uprawniona ma dokładnie profil `W1Soils.column`, świat bez opcji nie zapisuje żadnego profilu; raport udziału gleb moda wg gleby i bloków pod wierzchem. `determinism -Pmodes=w1_soils_off` tworzy światy okien W1 z opcją wyłączoną (porównanie z referencją bazy). `ui -Psites=w1`: przycisk „Dostosuj” W1, preset startuje z opcją wł., przełącznik ją wyłącza, „Gotowe” zachowuje generator i ustawienia szumu.
- **JUnit:** nowe `W1SoilsTest` (5: uprawnione kody, osady wg gleby, profile boru, grądu, olsu i łęgu, brak piasku nad jaskinią, wierzch profilu = wierzch gleby 1.0 dla wszystkich lasów W1), `W1OptionsTest` (3: stary świat bez pola = wył., zapis i odczyt obu wartości z polem zawsze, preset = wł.); `DefaultPolishForestsPresetTest` sprawdza `mod_soils: true`.

**JUnit etapu 1** (`test_plan.py 2ef2f85`, wybrane klasy, slot light, `-PtestForks=1`): 18 klas, 100 testów, 0 porażek (`W1SoilsTest` 5, `W1OptionsTest` 3, `DefaultPolishForestsPresetTest` 2, `VanillaForestsTest` 13, `VanillaSitesTest` 7, `W1WindowsTest` 10, `W1OpenLandPaletteTest` 6, `ChunkHabitatsTest` 4, `ColumnClimateSyncTest` 2, `VanillaClimateTest` 13, `BorderFreezeTest` 1, `SoilTest` 4, `LanguageParityTest` 3, `GoldenTerrainTest` 2, `GoldenTatraTest` 1, `TatraIsolationTest` 6, `TatraReliefTest` 12, `TatraRiverTest` 6), 7 min 33 s. Gametesty etapu 1 nie biegły (zamówione na etap 2).

**„Polska” bez zmian z konstrukcji:** nowe metody `SoilBlocks.at` i `SurfaceBuilder.soilProfile` woła tylko W1; `ChunkSurface`, `SoilBlocks.dry` i generator „Polski” nietknięte (złoty test terenu i Tatr w JUnit etapu 1).

## Stan po W1S, etap 2 (2026-12-09)

**Przebiegi etapu 2** (uruchamiacz na kodzie `f063456`, potem jedna poprawka spisu; wyniki `scratchpad/handoff/v11/W1/W1S/results.md`, czekanie na grę 0 min):

- Referencja W1 na bazie `2ef2f85` (`determinism -Pscales=w1`): EXIT 0, 9 okien, teren 0 różnic między światami.
- `determinism -Pscales=w1 -Pmodes=w1_soils_off` wobec tej referencji: EXIT 0, 9/9 okien „as in the reference”, teren identyczny, dekoracja 0 z 16384 kolumn w każdym oknie — **z opcją wyłączoną świat W1 jest identyczny jak po DR4R** (G11-6b).
- `determinism -Pscales=w1` z opcją włączoną: EXIT 0, teren przed FEATURES 0 różnic w kolejności stałej, swobodnej i odwróconej (profil czyta tylko własną kolumnę), stała kolejność dekoracji 0, swobodna najwyżej 0,012% bloków (równiny 23/191055, dżungla 14/264291), odwrócona jak w DR4R (≤ 1,95%, dżungla).
- `ui -Psites=w1`: EXIT 0, ekran „Dostosuj” działa, preset startuje z opcją wł., przełącznik ją wyłącza.
- `vanilla_forests -Psites=soils`, przebieg 1: EXIT 1 — „foreign block changes” 3 (bór świeży) i 40 (świerczyna górska), obie bryły w tym samym rejonie 608,-3470.
  **Przyczyna (błąd spisu, nie świata):** świat 2 to świat DR4R, nie wanilia — jego `soilTops` zamienia trawę wierzchu kolumn lasów (las siedliskowy wg gleby gospodarza) na wierzch gleby, czasem blok, który nie jest „luźnym gruntem” (mech, piasek, żwir). Spis brał ten wierzch za wierzch wanilii, więc zmianę „wierzch DR4R → profil własnej gleby” liczył jako obcą, a kolumnę jako bez profilu. Liczby się zgadzały co do sztuki: 3 i 40 kolumn uprawnionych bez profilu = 3 i 40 obcych zmian.
  **Poprawka (`W1SoilCensus.replacedTop`):** wierzch świata 2, który jest blokiem gleby, ale nie luźnym gruntem, w suchej kolumnie poza budowlami, gdy okno gleby obu światów się różni (świat 1 zmienia tylko odcinek luźnego gruntu od wierzchu, świat 2 tylko wierzch-trawę), spis czyta jako trawę wanilii. Do raportu doszły przykłady obcych zmian, liczba odczytanych tak wierzchów i wierzchy kolumn bez profilu. Kod świata bez zmian.
- `vanilla_forests -Psites=soils`, przebieg 2 (po poprawce): **EXIT 0, PASS.** We wszystkich 10 obszarach kształt 0 kolumn, obce zmiany 0, profil dokładny w każdej kolumnie z profilem; świat z opcją wył. 0 profili. Wierzchy DR4R odczytane jako trawa: 3 (bór świeży) i 40 (świerczyna górska), poza tym 0.

**Udział gleb moda** (kolumny suche z kodem siedliska): bór świeży 79,2% (reszta: 852 kolumn przy budowlach), grąd 100%, buczyna 99,8% (9 ze skałą na wierzchu), ols 99,4% (18 ze skałą), świerczyna górska 40,7% (2429 z 4096 przy budowlach — wioska; poza budowlami 100%), równiny 96,6% (82 ze skałą), sawanna 100%, dżungla 100%, namorzyny 47,9% (1354 kolumny z kodem gleby brunatnej mają wierzch z piasku 1295 lub piaskowca 59 — plaża i pustynia przy namorzynach, zostają wanilii zgodnie z W1S-a), rzeka 100%; razem 84,0% z 29628. Pod wierzchem: piasek w borze (6414), glina pod grądem i buczyną (4057), błoto w olsie (5127), glina i piasek w dżungli i nad rzeką (mady). Bór bagienny nie wystąpił w promieniu (opcjonalny).

**Testy końca kroku:** `test_plan.py f063456` po poprawce wskazuje tylko `compileGametestJava` (zielone) i `PerformanceThresholdsTest` (pada w torze przez sparse checkout — znane, sprawdza INT); `fastTest -PtestForks=2` przez `tools/dev/run-tests` (slot heavy, ok. 40 min czekania na slot zajęty przez tory HG i DR, przebieg 31,5 min): 708 testów, 3 porażki — wszystkie w `PerformanceThresholdsTest` (sparse checkout toru, znane, nie regresja), 8 pominiętych. JUnit `test_plan.py 2ef2f85` z etapu 1 (100 testów, 0 porażek) bez powtórki: kod `src/main` i `src/client` bez zmian od etapu 1.

**Dla INT:** `src/main/generated` bez kluczy `polishforests.w1_options.*` (datagen lokalnie tylko na czas gametestów, cofnięty) — INT uruchamia datagen. Pełne `vanilla_forests`, `ui`, `determinism` i C2ME w partii INT; pomiar kosztu niepotrzebny (profil: do 9 odczytów i 8 zapisów bloku na kolumnę, tylko W1 z opcją), ewentualnie `performance -Psites=w1 -PtimingsReportOnly` nocą.

## Drobne wybory (termin CP-M3-1, do `docs/00` H przez INT)

| Nr | Wybór | Domyślnie |
|---|---|---|
| W1S-a | Które kolumny | Kod siedliska wg `W1Soils.eligible`: lasy moda (z siedliskowymi), drzewostany `STAND`, otwarty teren (łąka, kępa, gaj, wrzosowisko — także sawanny; kolumny równin śnieżnych zostają wanilii zgodnie z docs/07 §2.5, runda poprawek 1); nie rzeki, morza, plaże. Zwykły ląd obcy (pustynie, góry) ma kod łąki, ale piasek lub skała na wierzchu go wyklucza |
| W1S-b | Głębokość | Do 8 bloków, tylko ciągły luźny grunt wanilii od wierzchu; skały nie zastępujemy (profil torfu boru bagiennego bywa płytszy niż w „Polsce”, gdzie torf leży na pokrywie) |
| W1S-c | Osady pod profilem | Piasek (bory, wrzosowisko), glina zwałowa (gleby brunatne), torf (ols, bór bagienny, mursz), mady (łęgi), flisz (góry) — reguły `ChunkSurface.deposit` |
| W1S-d | Piasek i żwir nad jaskinią | Najniższy blok zostaje blokiem wanilii |
| W1S-e | Budowle | Bez zmian w odległości ≤ 1 od elementów budowli (jak `soilTops`) |
| W1S-f | Przejścia gleb (Z10) | Jak dotąd tylko wierzch kolumn lasów moda (niezablokowanych); przy opcji wszystkie kolumny po własnym kodzie (las siedliskowy z własną glebą). Runda poprawek 1: przy opcji w mieszaniu biorą udział także kolumny otwartego terenu i drzewostanów (wrzosowisko sawanny przechodzi w trawę pasem, nie linią), pomija się tylko wodę, budowle i kody bez gleby moda |
| W1S-g | Zapis | Pole `mod_soils` w źródle biomów, pisane zawsze; brak = wył.; preset = wł. |
| W1S-h | Gametest „Polski” | Bez zmian; przełącznik W1 w `determinism` przez `-Pmodes=w1_soils_off` (bez zmiany `build.gradle`) |

## Wpisy mapy testów (do `docs/mapa-testow.md` i `tools/dev/test_plan.py`, INT)

- Obszar `vanilla_world`: JUnit `*W1SoilsTest*`, `*W1OptionsTest*`, `*DefaultPolishForestsPresetTest*`; gametest `vanilla_forests -Psites=soils` (spis gleb W1, ok. 3–6 min); `determinism -Pscales=w1` w dwóch ustawieniach: `-Pmodes=w1_soils_off -PdeterminismReference=<referencja W1 sprzed zmiany>` (0 różnic) oraz bez `-Pmodes` (opcja wł.; zmiana gleb wobec starej referencji jest oczekiwana, więc bez referencji albo z referencją po W1S).
- Nowe ścieżki: `src/main/java/pl/polishforests/worldgen/vanilla/W1Soils`, `W1Options` (obszar `vanilla_world`), `src/client/java/pl/polishforests/client/screen/W1*` (obszary `vanilla_world` i `ui`: `ui -Psites=w1`), `src/gametest/.../W1SoilCensus` (`gametest_code`, `vanilla_world`).

## Zamówione gametesty

Etap 2 (≤ 10 min każdy, `scratchpad/handoff/v11/W1/W1S/runs.md`, wszystkie zrobione, PASS): referencja W1 na bazie `2ef2f85`, `determinism -Pscales=w1` z opcją wył. wobec niej (0 różnic), `determinism -Pscales=w1` z opcją wł. (kolejności), `vanilla_forests -Psites=soils` (po poprawce spisu), `ui -Psites=w1`. Nowa referencja W1 po W1S (opcja wł.) potrzebna INT po scaleniu: `determinism -Pscales=w1` bez `-Pmodes`. Partia INT: pełne `vanilla_forests` (świat z opcją wł.), pełne `ui`, pełne `determinism`, C2ME.

## Linia BRIEF

- W1S (tor W1): opcja „Gleby moda” w świecie „Default + Polish Forests” (ekran „Dostosuj”, domyślnie wł. w nowych światach, stare bez zmian): pełny profil gleby moda w kolumnach z kodem siedliska, teren bez zmian.

## Do sprawdzenia w grze

1. Nowy świat „Default + Polish Forests” → przycisk „Dostosuj”: jeden przełącznik „Gleby moda” (wł.), podpowiedź po polsku i angielsku; po wyłączeniu i „Gotowe” świat tworzy się normalnie.
2. W świecie z opcją: `/polishforests find biome fresh_pine_forest` — pod bielicą 1 blok ziemi gruboziarnistej, niżej piasek (wykop 3–4 bloki); `/polishforests find biome oak_hornbeam_forest` — trawa, ziemia ukorzeniona, ziemia, głębiej glina tam, gdzie ziemi wanilii jest dużo.
3. `/polishforests find biome alder_carr` — błoto od wierzchu; `/polishforests find biome elm_ash_forest` albo `/locate biome minecraft:jungle` — trawa na ziemi (mady); `/locate biome minecraft:savanna` — ziemia gruboziarnista i bielica (wrzosowisko) zamiast trawy.
4. Pustynia, plaża, stok śnieżny, wioska (`/locate structure minecraft:village_plains`) — bez zmian; krawędzie gleb lasów nie są prostymi liniami.
5. Stary świat W1 (sprzed W1S) — nowe chunki bez szwu z dawnymi (opcja wył.).


Runda poprawek 1: (1) mieszanie gleb przy opcji obejmuje otwarty teren i drzewostany (Z10; sawanna z równiną); (2) równiny śnieżne zachowują glebę wanilii (docs/07 §2.5). Do sprawdzenia w grze: `/locate biome minecraft:savanna` obok równin — granica gleby to pas, nie linia; `/locate biome minecraft:snowy_plains` — trawa pod śniegiem bez zmian, bok bloku biały przy stopniach terenu.

## Otwarte sprawy i problemy blokujące (po rundzie 1)

Problemy blokujące: [].

Przy CP-M3-1 do rozstrzygnięcia W1S-a (sawanna: wrzosowisko z piaskiem pod spodem zamiast gleby wanilii). Sprzeczność brzmienia: docs/07 §2.5 mówi „biomy pustynne, śnieżne, morskie i górskie skały bez zmian”, a równiny śnieżne są uprawnione jako wrzosowisko; runda 1 zostawia je wanilii (maska `snowy[]`). Jeśli biomy śnieżne mają zostać wanilii także w innych miejscach, wyłączyć kolumny HEATH ze śnieżnym wierzchem w `W1Soils.eligible` albo `soilProfiles`. Resztka: kolumna równin śnieżnych tuż przy wrzosowisku może w teorii dostać zmieszany wierzch.

### Do kroku porządkowego (drobne)

1. `W1Soils.java:524`: sprzeczność brzmienia specyfikacji (patrz wyżej); rozstrzyga W1S-a.
2. `VanillaForestWorld.soilProfiles` (ok. 757): profil zapisywany także w kolumnach zablokowanych (strome, nie-grunt), a `blendSoil` je pomija; w pasie ekotonu stroma kolumna leśna zachowuje wierzch lasu, sąsiedzi biorą wierzch drugiej strony (pojedyncze „plamki” na stokach, tylko z bliska). Włączyć zablokowane kolumny leśne do maski mieszania.
3. `W1Soils.java:536`: profil wrzosowiska (podpodzol, piasek od głębokości 1 do 7) kładzie piasek na odsłoniętych ścianach płaskowyżu sawanny i stoków wietrznej sawanny, gdzie wanilia miała ziemię; zgodne ze specyfikacją, ale widoczna zmiana (patrz „Do sprawdzenia w grze” pkt 6).
4. `W1OptionsTest.java:36`: test „stary świat ma gleby wyłączone” dekoduje tylko `W1Options.MAP_CODEC`, nie pełny `VanillaForestsBiomeSource.CODEC` z `RegistryOps` ani prawdziwego `level.dat` sprzed W1S. Opcjonalnie: test lub gametest dekodujący JSON źródła biomów z presetu 1.0 bez `mod_soils` (oczekiwane `options()==OLD_WORLD`, `modSoils()==false`).
5. `W1SoilCensus.java:257`: `replacedTop` czyta każdy nieluźny wierzch gleby świata 2 (mech, piasek, żwir, glina) jako zastąpioną trawę, bez sprawdzenia, że to `soilTop` kodu gospodarza w tej kolumnie; osłabia kontrolę „obcego bloku”. Dodać warunek `off.window()[i][0] == MaterialStates.of(world.soilBuilder().soilTop(hostCode, x, z))` albo kodu leśnego DR4R.
6. `VanillaForestWorld.blendSoil` (ok. 819): mieszany jest tylko wierzch, więc pod pasami ekotonu podłoże profilu (piasek pod borem, glina pod grądem) zmienia się linią kodów siedlisk; widoczne tylko w przekrojach pionowych. Opcjonalnie przesunąć profil razem z mieszanym wierzchem albo uznać za przyjęte uproszczenie.
7. Serwer dedykowany: `level-type=polishforests:default_polish_forests` ma opcję zawsze włączoną (preset pisze `mod_soils:true`), a `W1PresetEditor` istnieje tylko na kliencie; kod serwerowy działa poprawnie (`W1Options`, `W1Soils` w `main`). Do dokumentacji: świat z opcją wył. na serwerze = `level.dat` utworzony na kliencie albo paczka danych z własnym presetem. Niepotrzebne w 1.1.

### Do sprawdzenia w grze (uzupełnienie rundy 1)

6. `/locate biome minecraft:savanna_plateau`: piasek na ścianach cięć pod wrzosowiskiem; ocenić, czy do przyjęcia (W1S-a).
