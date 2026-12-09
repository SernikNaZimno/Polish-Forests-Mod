stan: etap 1 (WIP), etap 2 w toku
commit: (etap 1: patrz raport kroku)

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

## Drobne wybory (termin CP-M3-1, do `docs/00` H przez INT)

| Nr | Wybór | Domyślnie |
|---|---|---|
| W1S-a | Które kolumny | Kod siedliska wg `W1Soils.eligible`: lasy moda (z siedliskowymi), drzewostany `STAND`, otwarty teren (łąka, kępa, gaj, wrzosowisko — także sawanny i równiny śnieżne pod śniegiem); nie rzeki, morza, plaże. Zwykły ląd obcy (pustynie, góry) ma kod łąki, ale piasek lub skała na wierzchu go wyklucza |
| W1S-b | Głębokość | Do 8 bloków, tylko ciągły luźny grunt wanilii od wierzchu; skały nie zastępujemy (profil torfu boru bagiennego bywa płytszy niż w „Polsce”, gdzie torf leży na pokrywie) |
| W1S-c | Osady pod profilem | Piasek (bory, wrzosowisko), glina zwałowa (gleby brunatne), torf (ols, bór bagienny, mursz), mady (łęgi), flisz (góry) — reguły `ChunkSurface.deposit` |
| W1S-d | Piasek i żwir nad jaskinią | Najniższy blok zostaje blokiem wanilii |
| W1S-e | Budowle | Bez zmian w odległości ≤ 1 od elementów budowli (jak `soilTops`) |
| W1S-f | Przejścia gleb (Z10) | Jak dotąd tylko wierzch kolumn lasów moda (niezablokowanych); przy opcji wszystkie kolumny po własnym kodzie (las siedliskowy z własną glebą) |
| W1S-g | Zapis | Pole `mod_soils` w źródle biomów, pisane zawsze; brak = wył.; preset = wł. |
| W1S-h | Gametest „Polski” | Bez zmian; przełącznik W1 w `determinism` przez `-Pmodes=w1_soils_off` (bez zmiany `build.gradle`) |

## Wpisy mapy testów (do `docs/mapa-testow.md` i `tools/dev/test_plan.py`, INT)

- Obszar `vanilla_world`: JUnit `*W1SoilsTest*`, `*W1OptionsTest*`, `*DefaultPolishForestsPresetTest*`; gametest `vanilla_forests -Psites=soils` (spis gleb W1, ok. 3–6 min); `determinism -Pscales=w1` w dwóch ustawieniach: `-Pmodes=w1_soils_off -PdeterminismReference=<referencja W1 sprzed zmiany>` (0 różnic) oraz bez `-Pmodes` (opcja wł.; zmiana gleb wobec starej referencji jest oczekiwana, więc bez referencji albo z referencją po W1S).
- Nowe ścieżki: `src/main/java/pl/polishforests/worldgen/vanilla/W1Soils`, `W1Options` (obszar `vanilla_world`), `src/client/java/pl/polishforests/client/screen/W1*` (obszary `vanilla_world` i `ui`: `ui -Psites=w1`), `src/gametest/.../W1SoilCensus` (`gametest_code`, `vanilla_world`).

## Zamówione gametesty

Etap 2 (≤ 10 min każdy, `scratchpad/handoff/v11/W1/W1S/runs.md`): referencja W1 na bazie `2ef2f85`, `determinism -Pscales=w1` z opcją wył. wobec niej (0 różnic), `determinism -Pscales=w1` z opcją wł. (kolejności), `vanilla_forests -Psites=soils`, `ui -Psites=w1`. Partia INT: pełne `vanilla_forests` (świat z opcją wł.), pełne `ui`, pełne `determinism`, C2ME.

## Linia BRIEF

- W1S (tor W1): opcja „Gleby moda” w świecie „Default + Polish Forests” (ekran „Dostosuj”, domyślnie wł. w nowych światach, stare bez zmian): pełny profil gleby moda w kolumnach z kodem siedliska, teren bez zmian.

## Do sprawdzenia w grze

1. Nowy świat „Default + Polish Forests” → przycisk „Dostosuj”: jeden przełącznik „Gleby moda” (wł.), podpowiedź po polsku i angielsku; po wyłączeniu i „Gotowe” świat tworzy się normalnie.
2. W świecie z opcją: `/polishforests find biome fresh_pine_forest` — pod bielicą 1 blok ziemi gruboziarnistej, niżej piasek (wykop 3–4 bloki); `/polishforests find biome oak_hornbeam_forest` — trawa, ziemia ukorzeniona, ziemia, głębiej glina tam, gdzie ziemi wanilii jest dużo.
3. `/polishforests find biome alder_carr` — błoto od wierzchu; `/polishforests find biome elm_ash_forest` albo `/locate biome minecraft:jungle` — trawa na ziemi (mady); `/locate biome minecraft:savanna` — ziemia gruboziarnista i bielica (wrzosowisko) zamiast trawy.
4. Pustynia, plaża, stok śnieżny, wioska (`/locate structure minecraft:village_plains`) — bez zmian; krawędzie gleb lasów nie są prostymi liniami.
5. Stary świat W1 (sprzed W1S) — nowe chunki bez szwu z dawnymi (opcja wył.).
