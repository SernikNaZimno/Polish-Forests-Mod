# Zakres wersji 1.0 (raport badawczy)

Data: 2026-12-02. Status: materiał do planu `docs/06-wersja-1-0.md` (prośba użytkownika `docs/00` I.1, punkt kontrolny CP-1.0-0). Raport niczego nie zmienia w kodzie, zasobach ani testach. Stan repozytorium: `main` na `4d888e5`; ostatni krok kodu to DR1 etap 1 `fe88fd8` (WIP); przebiegi etapu 2 DR1 trwają w tym samym drzewie (`handoff/DR1/drive_a.log`: `j1`, `j2`, `determinism` bez paczki PASS, o 21:39 start `determinism` z C2ME).

Oznaczenia: **[Ź]** liczba ze źródła z odsyłaczem, **[S]** szacunek tego raportu. „Agent-h” to godziny pracy agentów (etap 1, etap 2, recenzja, poprawki, kontrola), liczone osobno od „maszyny” (godziny gametestów, Gradle i pomiarów na jednym komputerze, kolejno, ZW-11). Przelicznik [S]: 1 dzień pracy z `docs/05` §3 ≈ 7–9 agent-h. Wynika on z tempa kroków DR0 (2–3 dni planu, ok. 2 dni kalendarzowe od CP-M3-0 do „Stan po DR0”, w tym 62 min czekania na grę [Ź `docs/05` „Stan po DR0”]) i F (ok. 0,5 dnia kalendarzowego na etap [Ź `docs/05` §3 „Tempo”]).

---

## 0. Najważniejsze wnioski

1. **Gra jest dziś funkcjonalnie kompletna jak na pierwsze wydanie.** Ma oba typy świata „Polska” w obu skalach i obu trybach, Tatry, jaskinie wanilii, 18 typów lasu z drzewami planera, 15 gatunków z pełnym drewnem, runo, martwe drewno, 5 zwierząt z dźwiękiem oraz świat „Default + Polish Forests” z 8 lasami moda (§1). Brakuje głównie rzeczy z M3–M9, a nie poprawek tego, co już jest.
2. **Przed wydaniem trzeba zrobić higienę, a nie nowe funkcje.** Po stronie gracza: ekran ustawień ma opcję-atrapę „Alien & Invasive Species” i nieaktualną podpowiedź suwaka lasów gospodarczych, a `/polishforests fauna` działa bez uprawnień. W materiałach: `CHANGELOG.md` kończy się mniej więcej na K1/P1, opis Modrinth jest z czasów 0.2.0-alpha.2, a `mod_version` w `gradle.properties` to 0.1.0. Do tego trzy drobne usterki serwera i zapisu: DP-175, DP-185, DP-186. Serwera dedykowanego nikt nigdy nie uruchomił (§2).
3. **DR1 trzeba dokończyć albo cofnąć.** `main` stoi na commicie WIP. Dokończenie zostało w połowie zrobione w etapie 2 (zostały przebiegi ok. 3–4 h maszyny, bramka kosztu, recenzja) i jest tańsze niż cofanie. Bazą zapasową jest zamknięty DR0 `d9bb7c2` (worktree `pl-pre-dr1`) (§3.1).
4. **DR2, DR3 i DR4 razem to ok. 50–75 agent-h i 25–35 h maszyny [S]**, do tego A/B nr 1 (9–10 h, dwie noce) i prawdopodobny DR-R. Zestaw DR2–DR4 da się zmieścić w 7 dniach tylko bez żadnej rundy B3. Równolegle mogą iść tylko: DR4 obok DR2 lub DR3 (prawie rozłączne pliki) oraz etapy 1 DR2 i DR3. Etapy 2 DR2 i DR3 dzielą `TreeStandPlan`, `DeadwoodPlan`, `ModVegetation`, plik werdyktów i referencję `determinism` (§3.3).
5. **Sprawy otwarte użytkownika są nieliczne.** Grupa G jest zamknięta poza usunięciem worktree `pl-m2-baseline`. H.3 i H.4 (drobne wybory DR0 i DR1) czekają na CP-M3-1. Dla wydania liczy się jedna nowa decyzja: **polityka starych światów po 1.0** (M3-9: szew w nowych chunkach przy każdej zmianie lasu w 1.x) (§4).
6. **Rekomendacja [S]: wariant „minimum”** (stan po DR1, higiena, przebieg końcowy, wieczór gry), ok. 25–38 agent-h, 15–22 h maszyny, 3–4,5 h gry użytkownika, 3–4 dni kalendarzowe z zapasem. DR2–DR4 przechodzą do 1.1. Wariant „rozszerzony” jest możliwy tylko przy pełnym tempie i bez blokad (§5).

---

## 1. Co dziś działa w grze (stan `main`, paczka `0.3.0-dev.37` + DR1 etap 1)

### 1.1 Według typu świata

| Element | Polska REAL (`poland`) | Polska GAMEPLAY (`poland_gameplay`) | „Default + Polish Forests” (W1) | Odsyłacz |
|---|---|---|---|---|
| Teren: niziny, morena, rzeki z meandrami, wybrzeże, Beskidy | tak, 1:1, wymiar do Y 2031 | tak, krajobrazy ok. 1,4 km, niższe góry | teren wanilii | M1/M2 (`docs/01` §8, §13), `docs/03` |
| Biomy-siedliska | 38 (36 z M2, `subnival_rocks`, `mountain_tarn` z TT3) | 38 | 11 lasów wanilii zastąpionych 8 lasami moda; siedliska ok. 27% spisu 16 × 16 km [Ź „Stan po W1”] | „Stan po TT3”, „Stan po W1” |
| Pokrywa osadów `loose_cover` (cienka domyślnie) | tak | tak | nie dotyczy | „Stan po K1” |
| Jaskinie, carvery, akwifery wanilii (ustawienie `caves`, domyślnie wł.) | tak | tak | jaskinie wanilii; carvery pod lasami moda (W1-v) | „Stan po J1”, „Stan po W1” |
| Biomy jaskiniowe i struktury podziemne wanilii (starożytne miasta) | tak | tak | wanilia | „Stan po J2”, „Stan po O2” |
| Tatry z Podhalem i przedgórzem (ustawienie `tatra`), stawy, żleby, piargi, śnieg, wodospady, kras, szałasy w trybie D | tak od TT5 (masyw 3,33 × większy, szczyty ok. Y 2003) | tak, domyślnie wł. | nie | „Stan po TT1” … „Stan po TT7”, „Stan po C1” |
| 18 typów lasu z drzewostanem planera, skraje z płaszczem, przejścia `ForestBlend` (Z10) | tak | tak | 8 lasów moda z drzewami planera; 10 lasów brakuje (DR4) | „Stan po F7” (karta `karta-norm-f7.md`) |
| Las gospodarczy / naturalny (suwak D9), klasy wieku, luki | tak | tak | tak (bez ekranu ustawień: W1 nie ma „Dostosuj”) | „Stan po V9”, „Stan po F1”; `PolandPresetEditor.PRESETS` [Ź kod] |
| DR1: typy składu (brzezina; w trybie D sośnina i świerczyna sadzona), modrzew poza Tatrami, `find stand` | etap 1 w kodzie, przebiegi w toku | jw. | typy rosną, bez naturalnego modrzewia (DR1-c), `find stand` niedostępne (DR1-d) | `docs/05` „Projekt DR1”, H.4 |
| Martwe drewno, pniaki, wykroty, korzenie i nabiegi | tak | tak | tak w lasach moda | „Stan po V11”, „Stan po I1” |
| Runo, mchy, ściółka (kilkadziesiąt bloków roślin z kroków V12, F1–F6, TT3, C3 [S]), byliny dwublokowe | tak | tak | tak w lasach moda | „Stan po V12”, „Stan po C3”, „Stan po PD1” |
| Pory roku: liście, gałązki zimą, marcescencja, runo, owoce borówki i jarzębu, opadające liście; z SS i bez; start w LATE_SPRING | tak | tak | tak (liście wanilii z fazą w świecie Polska; w W1 śnieg i lód według klimatu kolumny C2) | „Stan po V13”, „Stan po Z2”, „Stan po C2” |
| Fauna: sarna, dzik, wiewiórka, sójka, żaba trawna; pejzaż dźwiękowy (40 plików OGG własnych) | tak | tak | tak (sarna ×22,5, dzik ×71,7 przy małej próbie) | „Stan po FA1” … „Stan po FA6”, „Stan po FA10”, „Stan po PD1” |
| Mrowiska rudnicy | tak (bory) | tak | tak, gdzie są bory moda | „Stan po FA8” |
| Tryb N (naturalny) / D (dzisiejsza Polska) | oba | oba | brak trybów | `docs/03`, „Stan po PD1” (§4.6 D GAMEPLAY 56,9%) |

**Tryb D w liczbach i brakach:** ok. 30% lasu, łąki, odłogi, szpalery. Pola zajmują ok. 48% lądu D i są bez drzew [Ź `docs/05` §0.3], co nadrabia dopiero DR6. Park narodowy w Tatrach i szałasy są tylko w trybie D („Stan po TT3”, „Stan po TT6”).

### 1.2 Wspólne dla wszystkich typów świata

- **Bloki i przedmioty:** 15 drewien moda w pełnym zestawie: kłoda, drewno, okorowane, deski, schody, płyta, płot, furtka, płyta naciskowa, przycisk, drzwi, klapa, półka, tabliczka, tabliczka wisząca, łódź i łódź ze skrzynią („Stan po P2”, „Stan po FA7”, „Stan po FA8”). Do tego cienkie pnie z okorowaniem i zwężaniem siekierą („Stan po P1”) i sadzonki w trzech rozmiarach („Stan po S1”). Deski i części drewna liczy klient z tekstur wanilii po id, bez pikseli wanilii w jarze (G.39, G.69).
- **Zgodność z modami:** Serene Seasons (opcjonalnie), FallingTree i Tree Harvester ścinają drzewa planera w całości przez opcjonalne mixiny („Stan po G1”). Sodium, Nvidium i C2ME działają w paczce `.mrpack`, sprawdzone w gametestach `probes`, `determinism -Poptimization` i A/B.
- **Komendy:** `/polishforests find <cel>|biome|zone|stand`, `elevation`, `highest` (operator), `list`, `here`, `fauna` (bez uprawnień, §2). Do tego reguły gry `polishforests:forest_fauna`, `boar_rooting`, `forest_ambience` [Ź `en_us.json`].
- **Wydajność (FA10, OP2):** FPS z paczką ≥ 0,83 × M2. Norma lasu bez jaskiń jest „na progu”: 0,672–0,699 w 6 z 16 miejsc w wolniejszej sesji OP2, mediana 0,713; przyjęte w G.78. Strażnik z jaskiniami przeszedł w 16 z 16 miejsc, MSPT fauny wynosi 0,008–0,043 ms na zwierzę [Ź „Stan po FA10”, „Stan po OP2”, G.78]. Bez Sodium FPS wyraźnie spada [Ź `CHANGELOG.md` 0.2.0-alpha.2 „Known issues”].
- **Testy:** pełny `run-tests test` PASS (791 testów, 2316 s), `determinism` bez paczki i z C2ME EXIT 0, karta 218 ✗ na starych powierzchniach i 36 ✗ nowych kolumn BMśw/LMśw (DR0-m) [Ź „Stan po DR0”].

---

## 2. Co w 1.0 trzeba ukryć, wyłączyć albo dokończyć

### 2.1 Widoczne dla gracza

| # | Rzecz | Gdzie | Co zrobić w 1.0 | Koszt [S] |
|---|---|---|---|---|
| U-1 | Opcja „Alien & Invasive Species” na ekranie „Dostosuj” to atrapa. Podpowiedź mówi „will take effect in future versions”, a pole `alien_species` niczego nie zmienia | `PolandWorldOptionsScreen` l. 121, `PolandSettings` (pole kodeka) | ukryć przycisk; **pole kodeka zostaje** (stare światy, PW-11). Wraca w M8 | 0,5 agent-h |
| U-2 | Podpowiedź suwaka „Managed Forests” mówi tylko o grądzie i borach, a od F1 dotyczy wszystkich lasów planera | `ModLanguageProvider` (en_us, pl_pl), datagen | poprawić tekst w obu językach, `runDatagen` | 0,5 agent-h |
| U-3 | `/polishforests fauna [promień ≤ 256]` nie ma `requires`, więc na serwerze każdy gracz liczy encje w promieniu 256 bloków. To narzędzie list kontrolnych | `FaunaCommand.node()`, `PolishForestsCommands.register` | `requires(LEVEL_GAMEMASTERS)` jak `find`; `here` i `list` zostają dla wszystkich | 0,5 agent-h + gametest `ui` |
| U-4 | DP-196: stan sójki „siedzi na gałęzi”, choć sójki siedzą na wierzchu liści | `ModLanguageProvider` | „siedzi w koronie” | 0,2 agent-h |
| U-5 | DP-169: `find waterfall`, `karst_spring`, `cave_mouth` zwracają kotwicę odrzuconego miejsca | `HabitatTargets` | szukać tylko w miejscach przyjętych przez plan albo opisać w znanych problemach | 1–2 agent-h (albo 0 i opis) |
| U-6 | `find stand` w W1 daje `vanilla_no_stands` (DR1-d) | komunikat | zostaje, jest poprawny | 0 |
| U-7 | DP-20: pierwsze ok. 4 dni nowego świata (LATE_SPRING, krok 6) pokazują część dębów i jesionów jeszcze z gałązkami | `FallbackCalendar` | zdanie w znanych problemach albo start na kroku 7 (zmienia wygląd dnia 0; decyzja z CP-B mówi LATE_SPRING) | 0,2 agent-h (opis) |

### 2.2 Stabilność, serwer, zapis

| # | Rzecz | Znaczenie dla wydania | Co zrobić | Koszt [S] |
|---|---|---|---|---|
| S-1 | **DP-185:** żaby spawnera z chunków, które gracz opuścił przed sprawdzeniem, zostają w zapisie na zawsze (znacznik `polishforests.forest_frog` wyłącza despawn wanilii) | liczba encji w zapisie rośnie z odwiedzonymi terenami. Przy długiej grze to koszt zapisu i wczytywania | usuwać żaby ze znacznikiem przy wczytaniu encji (`ENTITY_LOAD`), gdy żaden gracz nie jest bliżej niż `DESPAWN` | 2–3 agent-h + `sound`/`fauna` testy (1 h maszyny) |
| S-2 | **DP-186:** `ForestAmbience.LISTENERS` rośnie o jeden wpis na każdego gracza, który kiedykolwiek wszedł na serwer dedykowany | wyciek pamięci na długo działającym serwerze (mały) | czyścić w `ServerPlayConnectionEvents.DISCONNECT` | 0,5–1 agent-h |
| S-3 | **DP-175:** `HELD_HABITATS` (ThreadLocal) zostaje na wątku po wyjątku w `spawnOriginalMobs` | przy błędzie generacji siedliska jednego chunka mogą trafić do innego (np. Netheru) | w HEAD zawsze ustawiać (siedliska albo null) | 0,5 agent-h |
| S-4 | **DP-213:** awaria klienta w Serene Seasons (`SeasonColorUtil.applySeasonalGrassColouring`, `level` null) przy budowie siatki tuż po zamknięciu świata, raz w karcie dzielonej | widziana w gametescie, który szybko zamyka światy. Gracz przy „Wyjdź do menu” może ją trafić rzadko [S]. Kod moda nie woła tej funkcji [Ź grep `src/`] | znane problemy plus zgłoszenie autorom SS; w gametestach czekać na pustą kolejkę siatek | 0,5 agent-h (opis), 1–2 agent-h (test) |
| S-5 | **Serwer dedykowany nigdy nie był uruchomiony** (żaden „Stan po …” go nie wymienia). `fabric.mod.json` ma `environment: "*"`, a opis Modrinth podaje „server Required” | ryzyko awarii przy starcie serwera. Kod jest podzielony na źródła main i client (`splitEnvironmentSourceSets`), a w `src/main` nie ma importów `net.minecraft.client` [Ź grep], więc ryzyko jest niskie [S] | **agent nie może zaakceptować EULA**, więc test robi użytkownik: start serwera, nowy świat „Polska” GAMEPLAY, wejście klientem, `find`, kilka minut gry (0,5 h). Wariant agentowy: serwerowy GameTestServer Fabric, jeśli nie wymaga EULA (do sprawdzenia, 2–3 agent-h) | 0,5 h gry użytkownika albo 2–3 agent-h |
| S-6 | **Stare światy.** Rejestr jest tylko dopisywany od CP-B (PW-11, `RegistrySnapshotTest`), brak pola w ustawieniach daje dawne zachowanie (caves, tatra, loose_cover). Nowe chunki starych światów mają szew drzewostanu (TT5-k, M3-9) | gracze alpha.2 i paczek dev. Nikt nie wczytał świata 0.2.0-alpha.2 w obecnym buildzie | punkt listy wieczoru gry: świat z alpha.2 (worktree `release-a2` istnieje) i z dev.37; zdanie o szwie w CHANGELOG | 0,3 h gry, 0,5 agent-h |
| S-7 | Ostrzeżenia w logu przy zwykłej grze | `[wood]` tylko przy błędzie rejestracji (DR0-j). Do sprawdzenia: `Poland biome source bound again …` (`PolandBiomeSource` l. 135), ostrzeżenia SS (`SereneSeasonsProvider`), `[planks]` przy paczkach zasobów bez desek wanilii | jeden przebieg `ui` z grepem `WARN\|ERROR` w `latest.log` i lista dozwolonych linii | 1 agent-h + 0,3 h maszyny |
| S-8 | Właściwości systemowe deweloperskie (`polishforests.caveBiomes`, `FloorCulling`, `SculkFastPath`, `DecorationRandom`, `RootPlan` dirt share, `skipSeasonWave`, `unitTests`) | domyślne wartości są poprawne dla gracza | bez zmian; ewentualnie zdanie w README dla deweloperów | 0 |
| S-9 | Gametesty (`src/gametest`, osobny mod `polishforests-gametest`) | nie powinny trafić do jaru wydania | sprawdzić listę plików jaru `build/libs` | 0,2 agent-h |

### 2.3 Wersja i materiały wydania

| # | Rzecz | Stan [Ź] | Co zrobić | Koszt [S] |
|---|---|---|---|---|
| M-1 | `gradle.properties` | `mod_version=0.1.0`; paczki dev mają numer z `-Pmod_version` | `1.0.0`, sekcja `## [1.0.0]` w CHANGELOG (workflow `Release` jej wymaga) | 0,2 agent-h |
| M-2 | `CHANGELOG.md` `[Unreleased]` | opisuje jaskinie, start w LATE_SPRING, Z1, K1, nabiegi, P1, ekran „Dostosuj”; brakuje ok. 40 kroków [S] (V11–V13 częściowo, P2, W1, F1–F7, TT1–TT7, C1–C3, S1, Z2, G1, L1, FA1–FA10, OP1–OP2, PD1, DR0–DR1) | jedna sekcja 1.0.0 po angielsku, z „Known issues” (FPS bez Sodium, szew starych światów, różnice terenu z C2ME pod ziemią, DP-213) | 3–4 agent-h (Sonnet) |
| M-3 | `docs/modrinth/description.md` i krótki opis | mówi „Alpha”, „36 habitat biomes”, „other forests still use vanilla stand-ins”, „ground flora, deadwood and animals come next”, „trees grown from the mod's saplings give no logs” (nieaktualne od S1) | przepisać po angielsku według §1; lista galerii do wyboru przez użytkownika (agenci nie oceniają zrzutów, G.36) | 2–3 agent-h |
| M-4 | `README.md` (po polsku) | do sprawdzenia, czy pokrywa W1, Tatry i faunę | uzupełnić | 1–2 agent-h |
| M-5 | `fabric.mod.json` | opis z Serene Seasons; zależności geckolib i smartbrainlib wymagane, SS zalecany, FallingTree sugerowany | dopisać Tree Harvester do `suggests` (opcjonalnie) | 0,2 agent-h |
| M-6 | `.github/workflows/release.yml` | `fastTest build`, wydanie na Modrinth i GitHub, typ `alpha` albo `release` | uruchamia **tylko użytkownik** (publikacja za wyraźną zgodą); kanał `release` | 0,5 h użytkownika |
| M-7 | Paczka `.mrpack` 1.0.0 (Sodium, C2ME, SS z konfiguracją, FallingTree z konfiguracją) | `tools/build_mrpack.py` | zbudować; publikacja paczki jako osobnego projektu Modrinth to decyzja użytkownika (poza 1.0 [S]) | 0,5 agent-h |

---

## 3. Kamień M3: co zostało w DR1–DR4, zależności i równoległość

### 3.1 Co zostało w każdym kroku

| Krok | Zrobione | Zostało | Agent-h [S] | Maszyna h [S] |
|---|---|---|---|---|
| **DR1** mozaika lasu gospodarczego | etap 1 (`fe88fd8`): `StandComposition`, palety typów i modrzewia, martwe drewno brzezin, `find stand`, 3 kolumny karty, testy JUnit [Ź „Projekt DR1”] | etap 2: `determinism` z C2ME (trwa), karta pełna i karta lasów kroku, `habitats`, `ecotones`, `present_day`, `vanilla_forests`, `ui`, `tatra` (skrypt `drive_a.sh`), bramka `StandCostTest` ABBA ≤ 1,02 (spokojna maszyna), `checkDatagen`, pełny `run-tests`, „Stan po DR1”, H.4, paczka dev, recenzja (tier high: 2 recenzentów, do 2 rund), poprawki | 5–8 | 3–4 (reszta przebiegów) + 0,5 bramka + 0,7 `run-tests` |
| **DR2** osika i dąb bezszypułkowy | nic (stała `SESSILE_OAK` i zasięg `SpeciesRanges.sessileOak` są) | całość: `SpeciesTraits`, wpis gatunku w `tools/art`, usunięcie martwego kodu M2 (M3-26), `ASPEN` z pełnym zestawem bloków (ok. +24 bloki w migawce), Dbb z korą i liśćmi, grupy klonalne osiki, palety BMśw, LMśw, grądu, buczyny; tablice `slice -Psites=samples,leaves,saplings,axe,planks`, karta, `determinism`, bramka ≤ 1,02 | 16–20 (2–2,5 dnia) | 5–7 |
| **DR3** zręby, uprawy, młodniki | nic | całość: 3 stałe `AgeClass` na końcu, sól `feature.stand.young` (12% wydzieleń), zręby z pniakami i biogrupami, `PlantationPlan`, młodniki, DP-16, DP-31, DP-32, DP-131; nowe kolumny karty; bramka ≤ 1,00 i przebieg kontrolny `load` | 20–28 (2,5–3,5 dnia) | 6–8 (+1 `load`) |
| **DR4** W1: wszystkie lasy i drzewa planera na równinach | nic (okno W1 w `determinism` też nie, DP-208) | okno W1 z referencją na kodzie przed zmianą, 10 brakujących lasów z map wanilii, mixin filtrujący drzewa wanilii w `plains`, `sunflower_plains`, `meadow`, decyzja `grove`, DP-120, DP-125, przebieg kontrolny 2 miejsc W1; H modrzewia i Dbb w W1 (DR1-c, M3-11) | 20–24 (2,5–3 dnia) | 5–7 (+1 kontrolny W1) |
| **A/B nr 1** po DR4 | — | dwie sesje: `load` 6 rund, jaskinie 4, `stages` 4, nowe miejsca (raport); przed tym DP-211, DP-212 (próbnik) | 2–3 (+2 poprawki próbnika) | 9–10 (1–2 noce) [Ź `docs/05` §5.4] |
| **DR-R** (OP3) | — | według reguły §5.3; „najpewniej się włączy” już na kodzie bez zmian kosztu [Ź `docs/05` §5.3] | 16–24 (2–3 dni) | ok. 4 |

Czasy maszyny etapu 2 kroku drzewostanu [S] złożone z przebiegów DR0/DR1: `determinism` bez paczki 31 min, z C2ME 19–33 min, karta ok. 22 min, karta jednego lasu 210 s, pełny `run-tests` 2316 s [Ź „Stan po DR0”, `drive_a.log`], do tego `habitats`, `ecotones`, `present_day`, `vanilla_forests`, `ui`, `tatra` po ok. 10–25 min [S] i bramka ok. 0,5 h [Ź `docs/05` §5.4].

### 3.2 Zależności logiczne

```
DR1 (zamknięty) ──► DR2 ──► DR3 ──► A/B nr 1 ──► CP-M3-1 ──► (DR-R) ──► DR5 … DR9
      │               ╲
      └──────────────► DR4 (okno W1 można dodać od razu; H modrzewia i Dbb w W1 po DR1 i DR2)
```

- **DR3 po DR1:** uprawy i młodniki biorą gatunki z typu składu (DR1). Oba kroki zmieniają mapę wydzieleń `ForestStandMap` i `StandProfile`.
- **DR3 po DR2 (miękko):** odnowienia ZHL w uprawach powinny znać osikę i Dbb. Ważniejsze jest to, że bramka DR3 (≤ 1,00) mierzy się na kodzie z DR2.
- **DR4 po DR1 (miękko):** DR1-c obiecuje zasięg H modrzewia w W1 dopiero w DR4. **DR4 po DR2 (miękko):** zasięg Dbb w W1 też zależy od H. DR4 może zrobić H dla obu gatunków, a Dbb zacznie działać, gdy dojdzie DR2.
- **A/B nr 1 po DR4** i po poprawkach próbnika DP-211, DP-212. W czasie sesji żadnych gametestów.

### 3.3 Nakładanie się plików (z „Pliki:” w `docs/05` §3 i rzeczywistych plików DR1)

| Plik / obszar | DR1 | DR2 | DR3 | DR4 |
|---|---|---|---|---|
| `tree/ForestStandMap`, `StandProfile`, `StandMap` | ✔ | | ✔ | |
| `feature/plan/TreeStandPlan` | ✔ | ✔ (grupy klonalne) | ✔ (klasy wieku) | |
| `feature/TreeStandFeature` | ✔ | | ✔ | |
| `tree/DeadwoodPlan`, `DeadwoodFeature` | ✔ | ✔ (`DeadwoodPlan`) | ✔ | |
| `habitat/Species`, `SpeciesRanges`, `SpeciesRamp` | ✔ (`SpeciesRanges`, `SpeciesRamp`) | ✔ | | (H w W1) |
| `tree/SpeciesShape`, `TreeShapePlan`, `CrownTerritories` | | ✔ (`SpeciesShape`) | ✔ (`TreeShapePlan`, `CrownTerritories`) | |
| `block/*`, `ModBlocks`, `season/FoliageCurve`, `tools/art`, migawka rejestru | | ✔ | | |
| `tree/AgeClass`, nowy `PlantationPlan` | | | ✔ | |
| `norms/ForestNorms`, `stand_census_verdicts.txt`, hasze `StandPlanHashTest` | ✔ | ✔ (werdykty, hasze) | ✔ | |
| datagen `ModVegetation` → `src/main/generated` (`tree_stand.json`) | ✔ | ✔ | ✔ | ✔ |
| `ModLanguageProvider`, `HabitatTargets`, `PolishForestsCommands` | ✔ | ✔ (lang) | ✔ (`HabitatTargets`) | |
| `worldgen/vanilla/*`, mixiny W1, `VanillaForestsClientGameTest`, `ForestPerformance` | (`ForestWorld`) | | | ✔ |
| `DeterminismClientGameTest` | | | | ✔ (okno W1) |
| referencja `determinism` (`plain.txt`) | nowa | nowa | nowa | nowa (okno W1) |

**Wnioski:**
- **DR4 ∥ DR2 albo DR3 — tak, w osobnym worktree.** Kod DR4 leży w `worldgen/vanilla/` i w mixinach. Wspólny jest tylko datagen `ModVegetation` i wynik w `src/main/generated`, który przy scalaniu przegenerowuje się mechanicznie (`runDatagen`, `checkDatagen`). Referencję `determinism` przelicza ten krok, który scala się później. Okno W1 (DP-208) jest pierwszym podkrokiem DR4 i można je dodać od razu na `main` po DR1, bo referencja jest na kodzie przed zmianą.
- **DR2 etap 1 ∥ DR3 etap 1 — tak, z zastrzeżeniem.** DR2 etap 1 to bloki, `SpeciesTraits`, `tools/art` i datagen gatunku. DR3 etap 1 to `AgeClass`, wybór wydzieleń w `ForestStandMap` i zręby. Pliki są prawie rozłączne. Konflikt dotyczy tylko `DeadwoodPlan` (DR2: złomy osiki; DR3: pniaki zrębów) i datagenu.
- **DR2 etap 2 ∥ DR3 etap 2 — nie.** Oba zmieniają `TreeStandPlan` (grupy klonalne i klasy wieku w tym samym planie drzewostanu), plik werdyktów, hasze planów i referencję `determinism`. Bramka DR3 ≤ 1,00 musi mierzyć kod z DR2, bo inaczej zysk lub strata DR2 trafi w rozrzut. Etapy 2 idą kolejno.
- **DR1 ∥ cokolwiek drzewostanu — nie przed zamknięciem DR1.** Poprawki z recenzji DR1 mogą dotknąć `ForestStandMap` i `TreeStandPlan`. Worktree DR2 i DR3 zakładamy od commitu końcowego DR1 albo przebudowujemy (rebase) po nim.
- **Maszyna jest jedna.** Gametesty wszystkich torów idą kolejno (nigdy dwa klienty gry). Równolegle może iść najwyżej jeden przebieg JUnit innego worktree [S]: CPU 6 rdzeni, sterta Gradle 3 GB + 3 procesy testów × 3 GB + klient gry, razem ok. 16–18 GB z 32 GB. Pod obciążeniem zdarzały się fałszywe zawieszenia strażnika (DP-212). W czasie bramki kosztu i A/B nic innego nie biegnie.

### 3.4 DR5–DR9 i opcje (poza 1.0 w obu wariantach)

| Krok | Treść | Dni planu [Ź `docs/05` §3] | Agent-h [S] |
|---|---|---|---|
| DR5 | grusza polna (pełne drewno, możliwy nowy archetyp), czereśnia, kwitnienie w kliencie | 2–2,5 | 16–20 |
| DR6 | drzewa trybu D: pola, kępy, wierzby głowiaste `POLLARD`, torfowiska | 2–2,5 | 16–20 |
| DR7 | puszcze NE ze świerkiem, kwaśne dąbrowy (3 nowe `Association`), brzoza omszona | 2,5–3 | 20–24 |
| DR8 | topola biała, klon polny, wiąz z nabiegami deskowatymi, grąd zboczowy | 1,5–2 | 12–16 |
| DR9 | zamknięcie M3, karta całości, spis gatunków panujących, A/B nr 2 | 1,5–2 + 1–2 noce | 12–16 + 10–12 h maszyny |
| DR-O1 … DR-O3 | drzewa pomnikowe 2 × 2, gatunki rzadkie, własne krzewy | 5,5–8 | 44–64 |

---

## 4. Sprawy otwarte: co ma znaczenie dla wydania

### 4.1 Decyzje użytkownika (`docs/00` G i H)

| Sprawa | Stan | Znaczenie dla 1.0 |
|---|---|---|
| G.72 (B3-1 … B3-8, P-1 … P-6), G.73–G.80 | zamknięte w G.78, G.79, G.81 | brak |
| FA10-j, M3-8: usunięcie worktree `pl-m2-baseline` | czeka; zgodnie z planem M3 zostaje do CP-M3-2 | brak dla wydania. Jeśli A/B nr 1 nie wchodzi do 1.0, worktree i tak zostaje na M3 |
| H.3 DR0-a … DR0-m | domyślne, do CP-M3-1 | tylko testy. DR0-l to tolerancja jaskini z C2ME (świat bez zmian) |
| H.4 DR1-a … DR1-m | domyślne, do CP-M3-1 | **zmieniają świat 1.0**, jeśli DR1 wchodzi. DR1-c (W1 bez naturalnego modrzewia) i DR1-d (`find stand` w W1 niedostępne) są widoczne dla gracza; do znanych ograniczeń. Potwierdzenie przy CP-1.0-0 albo wieczorze gry zastępuje CP-M3-1 dla tych punktów [S] |
| M3-9: szew drzewostanu w nowych chunkach starych światów | domyślne „przyjąć szew”, do CP-M3-1 | **nowa waga po 1.0.** Każde wydanie 1.x z DR2–DR9 zmienia nowe chunki starych światów 1.0. Warianty: (a) przyjąć szew i pisać to w CHANGELOG (0 dni); (b) ustawienie świata `forest_version`, które zamraża las starego świata (+1–1,5 dnia [Ź `docs/05` M3-9]). Rekomendacja [S]: (a) i jasna zapowiedź w opisie 1.0 |
| M3-19, progi nowych miejsc pomiaru | do CP-M3-2 | brak |
| Publikacja (Modrinth, GitHub Release) | tylko za wyraźną zgodą użytkownika | warunek wydania; workflow uruchamia użytkownik |

### 4.2 Lista „Do kroku porządkowego” (`docs/04`)

Stan: 213 wpisów, z nich **197 otwartych** [Ź skan tabeli `docs/04` l. 5940–6448; wcześniej ok. 187, `docs/05` §1.4]. Podział według znaczenia dla wydania [S]:

| Grupa | Wpisy | W 1.0? |
|---|---|---|
| **Awarie i zapis** | DP-185 (żaby w zapisie), DP-186 (wyciek na serwerze), DP-175 (ThreadLocal po wyjątku), DP-213 (awaria SS przy zamykaniu świata) | **tak**: S-1 … S-4 z §2.2, razem 4–7 agent-h |
| **Gracz widzi tekst lub zachowanie** | DP-196 (tłumaczenie), DP-169 (`find` odrzuconych miejsc), DP-147 (jarząb bez owoców na gałązkach: opis zamiast kodu), DP-20 (dzień 0) | tak, tanio (U-4, U-5, U-7), razem 1–3 agent-h |
| **Stare światy i zgodność** | DP-208 (brak okna W1 w `determinism`; robi to DR4), DP-103, DP-173 (stare luki C2ME, zamknięte przebiegami PD1/DR0) | DP-208 tylko z DR4. W minimum ryzyko niskie (hasz planów W1 w `StandPlanHashTest`) |
| **Wydajność** | DP-8, DP-108, DP-110 (FPS i LIGHT tylko opisane), DP-32 (podwójna `ForestStandMap`, ok. 3 MB), DP-16, DP-38 (koszt korzeni podziemnych niezmierzony) | nie; opis w znanych problemach (FPS bez Sodium). DP-32 i DP-16 robi DR3 |
| **Drobny wygląd z bliska** (render 0,1 px, płyty bielicy, wiszące kłody r 2–4, talerze wykrotów, marcescencja) | DP-1, 3, 4, 26, 28, 37, 60, 116 i inne render z `docs/05` §1.4 „poza M3” | nie (M9) |
| **Tylko testy, uprząż, dokumentacja** | ok. 140 wpisów (np. DP-70, 83, 114, 133, 141, 179, 203, 205, 212, 214–217) | nie; DP-212 (dłuższy próg strażnika w `vanilla_forests`) i DP-211 tylko przed A/B |

---

## 5. Propozycja podziału W 1.0 / PO 1.0

### 5.1 Wariant „minimum” (rekomendacja [S])

**W 1.0:** wszystko z §1 (stan po DR1), pakiety A–G poniżej. **Nie wchodzi:** DR2–DR9, A/B nr 1, render z listy porządkowej.

| Pakiet | Treść | Agent-h [S] | Maszyna h [S] | Gra użytkownika h [S] | Tor |
|---|---|---|---|---|---|
| A | dokończenie DR1 (przebiegi etapu 2, bramka, recenzja, poprawki, „Stan po DR1”, paczka dev). Zapas: przy B3 po 2 rundach wydanie z `d9bb7c2` (DR0) | 5–8 | 4–6 | 0 | świat |
| B | higiena kodu: U-1 … U-5, S-1 … S-3, S-7, S-9, M-1, M-5 (jeden krok „RC1”, tier high przez mixin/spawner, 1 runda) | 6–10 | 1,5–2,5 (`fastTest`, klasy, `ui`, `fauna -Psites=census`, `sound`) | 0 | kod (worktree), potem świat |
| C | materiały: CHANGELOG 1.0.0 ze znanymi problemami, opis i krótki opis Modrinth, README, lista galerii do wyboru (M-2 … M-4) | 6–9 | 0 | 0,3 (wybór galerii) | dokumentacja (Sonnet), od dnia 1 |
| D | zgodność: stary świat alpha.2 i dev.37 (punkt listy), serwer dedykowany (S-5, użytkownik albo GameTestServer) | 1–3 | 0–0,5 | 0,5–0,8 | użytkownik |
| E | przebieg końcowy RC: `test_plan.py <commit przed RC1> --end`, jeden pełny `run-tests`, `determinism` bez paczki i z C2ME, `vanilla_forests`, `caves`, `cave_biomes`, `tatra`, `ui`, `fauna -Psites=census`, `slice -Psites=saplings,axe` (bez zrzutów do oceny), paczka `.mrpack` 1.0.0-rc | 2–4 | 6–8 (noc) | 0 | świat |
| F | wieczór gry z listą ≤ 10 punktów (na bazie `docs/wycinek/v17/do-sprawdzenia-w-grze.md`), poprawki RC2 i przebiegi tylko dla zmienionych obszarów | 3–6 | 1–3 | 2–3 | użytkownik, potem kod |
| G | wydanie: `mod_version 1.0.0`, gałąź `release/1.0.0`, workflow `Release` (uruchamia użytkownik), wpis w BRIEF i `docs/01` §8 | 1–2 | 0,5 (`fastTest` w CI) | 0,5 | użytkownik |
| **Razem** | | **24–42** | **13–21** | **3,3–5** | |

**Kalendarz [S]:**
- dzień 1: A (przebiegi trwają) i równolegle C oraz kod B w worktree;
- dzień 2: B na `main`, jego testy, D;
- noc 2/3: E;
- wieczór 3: F (gra);
- dzień 4: poprawki RC2;
- dzień 5: G.

Dni 6–7 to zapas na B3, czekanie na grę użytkownika (DR0: 62 min na krok [Ź]) i decyzję o publikacji. Wariant działa przy dwóch torach naraz (świat i dokumentacja), więc wytrzyma niższe limity zużycia.

### 5.2 Wariant „rozszerzony” (minimum + DR2, DR3, DR4)

**W 1.0 dodatkowo:** osika i dąb bezszypułkowy, zręby, uprawy i młodniki, wszystkie 18 lasów w W1 i drzewa planera na równinach. A/B nr 1 przed wydaniem jest potrzebne, bo DR3 może przesunąć normę 0,70 (R-M3-1).

| Pakiet | Agent-h [S] | Maszyna h [S] | Gra h [S] |
|---|---|---|---|
| minimum A–G | 24–42 | 13–21 | 3,3–5 |
| DR2 | 16–20 | 5–7 | 0 |
| DR3 | 20–28 | 7–9 | 0 |
| DR4 | 20–24 | 6–8 | 0 |
| poprawki próbnika DP-211, DP-212 i A/B nr 1 (dwie sesje, G.78) | 4–5 | 9–10 | 0 |
| decyzje CP-M3-1 (gęstość upraw, częstość zrębów, H.3, H.4) połączone z wieczorem gry | 1–2 | 0 | +1 |
| **Razem bez DR-R** | **85–121** | **40–55** | **4,3–6** |
| DR-R, jeśli reguła §5.3 się włączy (według `docs/05` „najpewniej”) | +16–24 | +4 | 0 |

**Kalendarz [S], ścieżka krytyczna przez maszynę:**
- dzień 1: DR1;
- dni 2–3: DR2 etap 1 ∥ DR3 etap 1 ∥ DR4 (worktree), materiały C;
- dzień 3: etap 2 DR2;
- dni 4–5: etap 2 DR3, etap 2 DR4 i RC1;
- noce 5 i 6: A/B nr 1;
- dzień 6: przebieg końcowy E;
- wieczór 6: gra;
- dzień 7: poprawki i wydanie.

Zapas wynosi zero. Maszyna ma ok. 40–55 h pracy w 7 dniach, a wieczory z grą użytkownika i bramki na spokojnej maszynie wyłączają część godzin. Każda runda B3 w DR2–DR4, włączenie DR-R albo norma pod 0,70 w A/B przesuwa wydanie poza 7 dni. Kroki F i FA kończyły się często „z odstępstwem” (BRIEF). Ocena [S]: szansa zmieszczenia się w 7 dniach ok. 25–40%.

**Wariant pośredni (do rozważenia przy CP-1.0-0) [S]:** minimum + **DR4** (ok. +24–31 agent-h, +7–9 h maszyny). DR4 ma najmniej wspólnych plików z resztą M3. Zmienia świat, który najwięcej graczy wybierze, bo zostawia teren wanilii. Nie zmienia normy 0,70 („Polska” 0 różnic), więc nie wymaga A/B nr 1 przed wydaniem, tylko przebiegu kontrolnego W1 (raport). Ryzyko: mixin dekoracji wanilii i brak złotego testu W1 (DR4 jest tier high).

### 5.3 Po 1.0 (dla obu wariantów; zakres moda bez zmian)

| Wersja | Zakres | Uwagi |
|---|---|---|
| 1.0.x | poprawki po zgłoszeniach, tanie wpisy listy porządkowej | bez zmian generacji, jeśli się da |
| **1.1** | DR2, DR3 (+ DR4, jeśli nie weszło), A/B nr 1, CP-M3-1, ewentualnie DR-R | nowe chunki starych światów z szwem (M3-9) |
| **1.2** | DR5 (grusza, czereśnia, kwitnienie), DR6 (drzewa pól trybu D) | nowe bloki tylko dopisywane (PW-11) |
| **1.3** | DR7, DR8, DR9: zamknięcie M3, A/B nr 2, CP-M3-2, usunięcie `pl-m2-baseline` | |
| 1.4+ | M4 piętra lasu (podszyt, krzewy, owoce, grzyby), M5 krajobrazy (Sudety, Bieszczady, Jura), M6/M7 fauna, M8 tryby i dynamika (gatunki obce: tu wraca opcja U-1), M9 dopracowanie (render z listy porządkowej, Distant Horizons) | według `docs/01` §8 |

### 5.4 Co jest wspólne dla obu wariantów (warunki wydania)

1. Commit wydania jest zamkniętym krokiem z pełnym `run-tests` PASS (zasada `docs/modrinth/README.md`), nie commitem WIP.
2. Jeden wieczór gry użytkownika na paczce RC z listą ≤ 10 punktów, w tym stary świat i (jeśli użytkownik zgodzi się na EULA serwera) serwer dedykowany.
3. Znane problemy w CHANGELOG i opisie: FPS bez Sodium, norma generacji „na progu” z C2ME, szew w nowych chunkach starych światów, różnice terenu z C2ME pod ziemią, rzadka awaria SS przy wyjściu z gry.
4. Publikacja tylko za wyraźną zgodą użytkownika (workflow `Release` uruchamia użytkownik).
5. Bez zmian zasad stałych: sole i enumy tylko dopisywane, rejestr tylko dopisywany, `landscape/m1` nietknięte, strażnik gry przed każdym przebiegiem, bez recenzji wizualnej agentów.
