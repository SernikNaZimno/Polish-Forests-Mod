# Port Polish Forests do Rust dla Horizon: plan

Stan: 2026-12-08. Gałąź `claude/rust-horizon-port-b59662`. Zadanie użytkownika (2026-12-08): „zapuść odrębny czat, który
będzie przepisywał całego moda na rust po to, aby działał w horizon minecraft”. Port żyje obok wydania 1.0 i go nie
blokuje: nie zmienia plików Java moda ani dokumentów 1.0.

## 1. Czym jest Horizon (rozpoznanie 2026-12-08)

**Horizon** (`github.com/horizon-rust/horizon`, strona playhorizon.dev) to Minecraft: Java Edition 26.3 napisany od
nowa w Rust: klient (Vulkan), serwer i launcher, bez Javy w czasie gry. Autor: Ludovic Marie, ok. 12 tys. gwiazdek,
licencja LGPL-3.0 (organizacja `horizon-rust`). Wersja gry: 26.3, protokół 777. Ta sama wersja co nasz mod, więc
wersja gry nie wymaga zmian. Gra wymaga własnej kopii Minecrafta: launcher jednorazowo przygotowuje z niej zasoby i
dane. Repozytorium nie zawiera zasobów Mojanga.

Inne projekty o tej nazwie nie pasują do zadania. Far-Beyond-Dev/Horizon to ogólny serwer gier, a nie Minecraft.
„Horizon” w CanvasMC to rzecz w Javie.

**Klient gracza.** Gracz gra w kliencie Horizon, a nie w kliencie wanilii. To ważne: Horizon czyta zasoby modów
(tekstury, modele, `sounds.json` z plikami `.ogg`), więc **własne bloki moda mogą mieć własne tekstury**. Bloki
zastępcze z wanilii nie są potrzebne. Osobny `horizon-server` (MIT) przyjmuje graczy z tymi samymi modami. Klient z
innym zestawem treści zostaje odrzucony przy dołączaniu.

**Dwa rodzaje modów** (dokumentacja `docs/mods.md`, `docs/native-mods.md`, `docs/modpacks.md` w repozytorium Horizon):

| Rodzaj | Plik | Co daje | Co to znaczy dla nas |
|---|---|---|---|
| Mod treści (API 0.2) | `.hmod` | dane i zasoby, bez kodu: bloki i przedmioty jako JSON kopiujące szablon wanilii (`data/<id>/horizon/block/*.json`), modele, tekstury, loot, receptury, tagi, typy bytów, efekty, struktury, dźwięki | 15 gatunków drewna, liście, sadzonki, runo, mchy, bloki martwego drewna i korzeni, przedmioty, receptury, tagi, dźwięki |
| Mod natywny | `.hnmod` | paczka `horizon-mixins`: kod Rust wstrzykiwany w źródła gry przed kompilacją (HEAD, RETURN, OVERWRITE…) oraz „trait mod” z numerowanym API haków (`Hooks::…`, ponad 400 wersji) | generator świata, rozmieszczanie drzew i runa, fauna, pory roku, komendy |

Mod natywny buduje się dla **jednego dokładnego commita Horizon** (`[compatibility] horizon_revision` w
`horizon-mixin.toml`). Launcher kompiluje grę razem z modem na maszynie gracza (`horizon-launcher native-build
--trust-native-code`). Mody natywne nie mają piaskownicy.

**Generacja świata.** Stabilnego haka do własnego generatora nie ma. Dokumentacja Horizon w sekcji „Pinned to a
Nightly” opisuje wstrzyknięcie HEAD z możliwością anulowania w
`horizon_world::worldgen::generator::OverworldGenerator::for_world_with_settings`. Zamiennik musi sam sprawdzić
wymiar i ziarno oraz dostarczyć spójny teren, biomy, powierzchnię i próbkowanie odległe (LOD). Niezależny precedens to
port TerraForged (`TheApple05/TerraForged-Horizon`, MIT): moda generacji świata z Javy przeniesiono na Horizon
właśnie tak. Ma trzy warstwy: `native-core` (czysty Rust, testy przeciw zamrożonym wynikom Javy), `native-adapter`
(tłumaczenie na typy Horizon) i paczkę mixinów. Własny typ świata na liście „World Type” wymagał tam haka selektora
presetów dodanego do forka Horizon. Własne biomy przeszły przez nadpisania danych worldgen ładowane przez kod
natywny. Przy przenoszeniu paczek modów Horizon nie przenosi jeszcze cudzych biomów ani density functions.

**Inne haki, które przydadzą się nam:**

- `native_biome_colors` i `native_refresh_biome_colors` (API 107) zmieniają kolor trawy, liści i wody biomu. Napisano
  je z myślą o porach roku.
- `native_play_sound` z własnymi zdarzeniami dźwiękowymi moda (API 25, 61) i `native_play_local_sound` (API 83).
- Własne stworzenie to zwykły mob wanilii jako baza (ruch, dźwięki, zapis). Model i animacje mod rysuje sam przez
  `native_draw_cube` w haku rysowania (API 37, 40).
- `native_random_tick`, `native_tick_block` (wzrost sadzonek planera, opadanie liści), `native_surface_heights` i
  `native_read_columns` (API 127).

**Ryzyka:**

1. Horizon szybko się zmienia (setki wersji API w dwa miesiące). Wstrzyknięcie generatora nie jest stabilnym hakiem,
   więc każde podbicie commita Horizon wymaga sprawdzenia adaptera. Dlatego rdzeń jest osobnym crate'em bez typów
   gry, a cienki adapter przypinamy do commita.
2. 2026-12-08 API GitHuba raz zwróciło 404 dla `horizon-rust/horizon`, choć repozytorium widać na liście
   organizacji. Źródła da się też czytać z forków. Rdzeń nie zależy od Horizon wcale.
3. Licencja: Horizon jest na LGPL-3.0, a mod natywny kompiluje się razem z grą. Nasz kod zostaje na MIT, a zasoby na
   `LICENSE-assets`. Do sprawdzenia przy pierwszym wydaniu.
4. Duża część kodu Horizon powstała z pomocą agentów AI i nie wszystko przejrzał człowiek. Zgodność generacji z
   wanilią jest deklaracją autorów.

## 2. Architektura portu

Workspace Cargo w `rust/` (Rust 2024, stabilny toolchain):

| Crate | Zawartość | Zależy od Horizon? |
|---|---|---|
| `pf-core` | deterministyczny rdzeń: szum, hashe, `derive()`, model krajobrazu, klasyfikator siedlisk, planer drzewostanu, plany drzew, runa, martwego drewna i korzeni, normy | nie |
| `pf-golden` (w `rust/golden/`) | narzędzie do złotych wartości: mały program Java `GoldenDump` kompilowany `javac` z kopii źródeł moda (tylko odczyt, bez Gradle) wypisuje wyniki do plików tekstowych w repozytorium; testy Rust czytają te pliki | nie |
| `pf-content` (później) | generator moda treści `.hmod`: JSON bloków i przedmiotów, modele, tekstury i dźwięki kopiowane z `src/main/resources` moda, tagi, receptury | nie (format plików) |
| `pf-horizon` (później) | adapter: generator chunków na `OverworldGenerator`, biomy, powierzchnia, cechy, byty, pory roku | tak, przypięty do commita |
| `horizon-mixin.toml` + helpery (później) | paczka moda natywnego | tak |

**Zasada determinizmu.** Rust daje te same plany co Java dla tego samego ziarna:

- `Noise.derive(salt)` używa `String.hashCode()` z Javy. Odtwarzamy go dokładnie (UTF-16, `i32` z zawijaniem).
- Arytmetyka `long` to `i64` z `wrapping_*`, a `>>>` to przesunięcie na `u64`.
- `(long) Math.floor` daje `floor() as i64` (oba nasycają, NaN daje 0).
- Funkcje `Math.sin`, `cos`, `pow`, `exp`, `log`, `atan2` w Javie mogą różnić się od libm o 1 ulp. Tablice zależne
  od nich (gradienty szumu) bierzemy z Javy jako wzorce bitowe. Tam, gdzie wynik idzie do porównań progowych, testy
  porównują kody siedlisk dokładnie, a liczby z tolerancją, i zapisują rzadkie rozbieżności na granicy progu.
- Sole `derive()` i kolejność enumów (`HabitatBiome`, `Species` itd.) są zamrożone tak jak w Javie.

## 3. Mapa modułów Java → Rust i Horizon

Rozmiary to linie Javy 2026-12-08 (cały mod ok. 66 tys. linii).

| Moduł Java | Linie | Odpowiednik | Przeniesienie |
|---|---|---|---|
| `worldgen/landscape` (`Noise`, `LandscapeModel`, `RiverNetwork`, `TatraField`, `MeanderField`…) | 11 900 | `pf-core::landscape` | 1:1, czysta Java bez Minecrafta |
| `worldgen/habitat` (klasyfikator, piętra, strefy nadwodne, lesistość, kalibracja) | 4 300 | `pf-core::habitat` | 1:1 |
| `worldgen/feature/plan` (`TreeStandPlan`, `ForestBlend`, `Ecotone`, `ColumnPlan`…) i `worldgen/tree` (`ForestStandMap`, `CrownTerritories`, `TreeShapePlan`, `DeadwoodPlan`, `RootPlan`…) | 12 800 | `pf-core::stand`, `pf-core::tree` | 1:1 dla planów. `TreeForm` i `TreeSize` mają zależności od Minecrafta, które trzeba odciąć |
| `worldgen/norms` (karta norm, spis lasu) | 3 100 | `pf-core::norms` (narzędzie testowe) | 1:1, przydatne do sprawdzania portu |
| `worldgen/memo` | 150 | `pf-core::memo` | 1:1 (w Rust prościej) |
| `worldgen/surface` (gleby, mikrorzeźba, brzegi) | 2 000 | `pf-core::surface` + adapter stanów bloków | logika 1:1, stany bloków przez tabelę |
| `worldgen/cave` | 1 400 | `pf-horizon::cave` | do zmiany: opiera się na density functions i stanach z Minecrafta |
| `worldgen/chunk` (`PolandChunkGenerator`, `PolandBiomeSource`, presety) | 2 300 | `pf-horizon::generator` przez wstrzyknięcie w `OverworldGenerator` | **do zmiany**: inne API. Kontrakt generatora Horizon (teren, biomy w ćwiartkach, powierzchnia, LOD) |
| `worldgen/feature` (cechy drzew, runa, martwego drewna, mrowisk, Tatr) | 5 100 | `pf-horizon::features` na danych z planów `pf-core` | do zmiany: zapis bloków przez API regionu Horizon |
| `worldgen/vanilla` + mixiny wanilii (typ świata „Default + Polish Forests”) | 1 200 + mixiny | mixiny Horizon na dekoracji wanilii | do zmiany, późny etap (w Javie pełna zamiana czeka na 1.1) |
| `block` (15 gatunków drewna, liście z fazami, runo, mchy, korzenie, martwe drewno) | 4 500 | `pf-content` (`.hmod`) + zachowania w `pf-horizon` | bloki i tekstury przez mod treści. Własne zachowania (fazy liści, wzrost sadzonek, zarastanie) przez haki ticków |
| `entity` (4 zwierzęta: wiewiórka, sójka, dzik, …, z AI i spawnem) | 8 900 | `pf-horizon::fauna` | **najtrudniejsze**: baza z moba wanilii + własny model rysowany hakiem, AI od nowa na hakach ticków. Bez gwarancji 1:1 zachowania |
| `sound` (otoczenie lasu, głosy) | 700 | `pf-content` (`sounds.json`, `.ogg`) + `native_play_local_sound` | da się, logika reguł otoczenia 1:1 |
| `season` (pory roku, krzywe koloru liści, opadanie liści, owoce) | 1 500 | `pf-core::season` + `native_biome_colors` | logika 1:1. Integracji z Serene Seasons nie ma (to mod Javy), więc tylko kalendarz zastępczy |
| `climate` | 760 | `pf-core::climate` + mixin temperatury biomu | do zmiany |
| `command` (`/pf` itp.) | 2 200 | `pf-horizon::command` | zależy od haków komend Horizon (do sprawdzenia). Na początek wystarczą narzędzia CLI na rdzeniu (podglądy PNG, sondy) |
| `compat` (Serene Seasons, inne) | 670 | brak | nie do przeniesienia: mody Javy nie działają w Horizon |
| `mixin` (Fabric) | ok. 25 klas | mixiny `horizon-mixins` | punkt po punkcie, gdy trzeba |

**Dane z datagenu.** `src/main/generated` ma już większość treści moda treści: 450 stanów bloków, ok. 2200 modeli
bloków, 433 opisy przedmiotów, 420 tabel łupów, 240 receptur, tagi bloków i przedmiotów, 38 biomów
(`worldgen/biome`) i cechy z paletami drzewostanu (`worldgen/feature`, `placed_feature`). `pf-content` przepisze je do
układu `.hmod` (deklaracje `horizon/block/*.json` jako szablony wanilii plus te same modele i tekstury), więc
zasobów nie trzeba robić od nowa. Planer w Rust czyta palety z tych samych plików JSON.

**Czego nie da się zrobić (dziś):** zgodności z Serene Seasons i innymi modami Javy. Kodu klienta Fabric (shadery,
ekrany) nie przeniesiemy 1:1. Gwarancji, że adapter zbuduje się na każdym nowym Nightly Horizon, też nie ma.

## 4. Etapy (od najważniejszego dla gracza)

| Etap | Zakres | Gotowe, gdy | Szacunek* |
|---|---|---|---|
| R0 | rozpoznanie, plan, workspace, narzędzie złotych wartości | ten dokument, `cargo test` zielone | zrobione w pierwszej turze |
| R1 | rdzeń: `Noise` (+ `derive`, hashe, fBm, erozja, grzbiety), klasyfikator siedlisk (na próbkach `ColumnSample` z Javy), planer drzewostanu (`ForestStandMap`, `TreeStandPlan`, `ForestBlend`, `Ecotone`) | złote testy: te same kody siedlisk i te same plany dla zestawu ziaren i punktów | 1–2 tyg. |
| R2 | model krajobrazu: `LandscapeModel`, `RiverNetwork`, `MeanderField`, `TatraField`, `TatraWaters`, pola regionalne | `ColumnSample` z Rust równe Javie (złoty test terenu M1 + pola M2) | 2–3 tyg. |
| R3 | plany obiektów: `TreeShapePlan`, `CrownTerritories`, `DeadwoodPlan`, `RootPlan`, `CreepingShrubPlan`, runo (`PlantLayer`), mrowiska, powierzchnia i gleby | te same woksele i bloki na złotych chunkach | 2–3 tyg. |
| R4 | mod treści `.hmod`: bloki, przedmioty, tekstury, modele, tagi, receptury, dźwięki | gra startuje z modem, bloki są w kreatywnym | 1 tydz. |
| R5 | adapter Horizon: generator świata „Poland” (teren, biomy, powierzchnia, LOD), dekoracja drzewami i runem, typ świata w selektorze; podetapy R5a–R5e w `02-adapter.md` (R5a: projekt, `pf-horizon-place`, `pf-horizon`, szkielet pakietu natywnego, sprawdzone typami) | nowy świat „Poland” w kliencie Horizon wygląda jak w Javie (sprawdza użytkownik) | 2–4 tyg. |
| R6 | pory roku (kolory biomów, fazy liści, opadanie), dźwięki otoczenia | jak w Javie bez Serene Seasons | 1–2 tyg. |
| logika (R7-1, testy); ciała zwierząt w świecie R7-2 | fauna: 4 zwierzęta z modelem, AI i spawnem | zwierzęta w lesie, zachowania zbliżone | 3–4 tyg. |
| R8 | komendy, typ świata „Default + Polish Forests”, Tatry w szczegółach, jaskinie | zestaw funkcji 1.0 | 2–3 tyg. |
| R9 | przejście na oficjalny Nightly 2026-12-06 (`11cd443`): warstwa po stronie gry od nowa na publicznym API modów, jeden pakiet z treścią i kodem (`04-nightly-nowy-model.md`) | pakiet, który launcher gracza buduje i uruchamia | w toku od 2026-12-23 |

\* Czas pracy agentów obok 1.0, przy ograniczeniach maszyny (pomiary nocne, gametesty). Razem ok. 3–5 miesięcy. Po
R5 port daje się grać: las, teren i biomy już działają, bez fauny i pór roku.

## 5. Złote wartości z Javy

Bez Gradle i bez klienta gry. `rust/golden/java/GoldenDump.java` kompiluje się `javac` (JDK 26 z `gradle.properties`)
razem z czystymi pakietami moda (`worldgen/landscape`, `habitat`, `memo`, a później `tree`, `feature/plan`)
skopiowanymi do katalogu tymczasowego. Pliki w `src/` zostają nietknięte. Wynik trafia do
`rust/crates/pf-core/tests/golden/*.txt` i jest commitowany. Testy Rust czytają tylko te pliki, więc `cargo test` nie
potrzebuje Javy. Skrypt `rust/golden/regen.sh` odtwarza pliki, gdy zmieni się Java (po 1.0 rdzeń Javy się zamraża
razem z solami).

## 6. Decyzje dla użytkownika

- **D-RH1 (duża): sposób przedstawienia własnych bloków. Przyjęta 2026-12-09: mod treści `.hmod` z naszymi
  teksturami i modelami** (decyzja użytkownika). Klient Horizon je czyta; bloki deklarujemy jako szablony wanilii w
  `data/polishforests/horizon/block/*.json`, zasoby i dane bierzemy z `src/main/generated` i `src/main/resources`.
  Skutek: gracz potrzebuje klienta Horizon z modem, a serwer `horizon-server` musi mieć ten sam zestaw modów.
- **D-RH2 (średnia): typ świata w selektorze.** Własny wpis „World Type: Poland” wymaga haka, którego w oficjalnym
  Horizon może nie być (TerraForged dodał go w forku). Domyślnie: na początek tryb przez ustawienie generatora w
  zapisie świata lub flagę, a PR do Horizon z hakiem selektora rozważymy później. Wysłanie PR to publikacja, więc
  tylko za zgodą użytkownika. **Aktualizacja 2026-12-09 (R5):** przypięta wersja forka ma
  `horizon_client::save::custom_presets` (`CustomPreset`: id, etykieta, pień overworldu jako NBT, rozpoznanie
  zapisu), więc pakiet natywny dodaje typ świata „Poland” sam, bez PR do Horizon (szczegóły w `02-adapter.md`).
- **D-RH3 (mała, przyjęta domyślnie): kolejność etapów** jak w §4.
- **D-RH4 (przyjęta domyślnie, 2026-12-09): tekstury pochodne drewna liczone lokalnie przy budowie moda.** Klient
  Javy wylicza tekstury drzwi, klap, znaków, wiszących znaków, półek, łodzi i teł edytora znaków z tekstur wanilii
  gracza. W Horizon ten kod nie działa, więc `pf-content build --vanilla-jar <jar>` (albo `--vanilla-assets
  <folder>`) czyta tekstury drewna bazowego z własnego jara Minecrafta 26.3 gracza (lub z przygotowanych zasobów
  Horizon) i liczy je portem `WoodPartTexture` w Rust, zgodnym z Javą bit w bit. Wynik trafia tylko do lokalnego
  wyjścia budowy, które jest oznaczone jako lokalne („zawiera tekstury wyliczone z Twoich plików Minecrafta — nie
  rozpowszechniaj”). Wyliczonych plików nigdy nie zapisujemy w repozytorium, nie commitujemy ani nie publikujemy.
  Bez flagi budowa zostaje jak wcześniej (brakujące tekstury, lista w raporcie). Szczegóły w `01-mod-tresci.md`.
- **D-RH5 (duża): wersja Horizon. Przyjęta 2026-12-09 przez użytkownika: przypinamy fork `TheApple05/horizon` w
  wersji `62e533e009eb2fa58cbe10948f2e453fa00b94f2`** (oficjalne `horizon-rust/horizon` nie daje się sklonować bez
  logowania). Pakiet natywny ma `horizon_revision` równe tej wersji; Horizon gracza musi być zbudowany z niej.
  Przepięcie na nowszą wersję (np. oficjalny Nightly) to osobny krok z ponownym sprawdzeniem adaptera.
  Uwaga (2026-12-09): launcher buduje mody na commitach oficjalnych Nightly/wydań, a `62e533e` to scalenie z
  forka; przed pierwszą budową przepinamy na Nightly zainstalowany przez użytkownika (`03-pierwsza-gra.md` §2).
  **Zastąpiona 2026-12-23:** użytkownik zainstalował `nightly-2026-12-06-11cd443` (commit
  `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`, oficjalne repozytorium) i na niego przypięty jest pakiet. W tej
  wersji mody natywne działają inaczej (osobny crate na API modów zamiast wstrzyknięć w źródła gry), więc warstwa
  po stronie gry powstaje od nowa: etap R9, decyzje D-RH6–D-RH9 w `04-nightly-nowy-model.md`.

## 6a. Droga do pełnego 1.0 (lista kontrolna)

Polecenie użytkownika (2026-12-11): „Rób wszystko do końca bez gry, kiedy dojdziesz do wszystkiego w 1.0 daj znać”.
Zakres 1.0 według `CHANGELOG.md` (1.0.0, „What is in this version” i „Changes since 0.2.0-alpha.2”). Kolejność:
najpierw świat, potem zachowania bloków, pory roku, fauna, komendy. Każda pozycja kończy się testami i commitem;
czego nie da się sprawdzić bez gry, trafia na listę dla użytkownika (`03-pierwsza-gra.md`).

| # | Funkcja 1.0 | Stan |
|---|---|---|
| 1 | Teren, siedliska, powierzchnia, gleby, cienka okrywa luźna, LOD | zrobione (R2–R5a); na Nightly `11cd443` bez dalekiego terenu (LOD): generator moda go nie dostaje (`04-nightly-nowy-model.md` §3) |
| 2 | Drzewostany, warstwy roślin, martwe drewno, korzenie i nabiegi, mrowiska | zrobione (R3, R5b) |
| 3 | Tatry: detale (wodospady, wywierzyska, wyloty jaskiń, szałasy, głazy) | zrobione (R5c-1) |
| 4 | Wysoki świat (Y do 2031 i 767) i dwa typy świata „Poland” (1:1, Gameplay) | zrobione (R5d-1), niesprawdzone w grze |
| 5 | 38 biomów siedlisk moda zamiast zastępczych biomów wanilii (nazwy, kolory, klimat) | zrobione (R5c-2, paczka danych świata), niesprawdzone w grze |
| 6 | Dekoracja wanilii z ziarnami Javy: rudy, geody, głazy narzutowe, porost jaskiń; `freeze_top_layer` z klimatem moda | zamarzanie (R5c-3a), rudy, geody, lochy i jeziora lawy (R5c-2), głazy narzutowe (R5c-3b); cechy jaskiń z jaskiniami (R5d-2) |
| 7 | Jaskinie wanilii pod lądem z dnem skalnym pod wodą, opcja *Caves*; biomy jaskiniowe i pasma siarki | na forku zrobione (R5d-2a, R5d-2b); na Nightly `11cd443` własne jaskinie moda zamiast wanilii (R9-8, decyzja użytkownika z 2026-12-24, `04-nightly-nowy-model.md` §11): tunele i komory, suche, z lawą na dnie, opcja *Caves* działa; biomów jaskiniowych i pasm siarki **brak**; niesprawdzone w grze |
| 8 | Struktury wanilii na naszym terenie | zrobione (R5d-3; wysokości startów i reguła wiosek *present day* w 02-adapter.md sekcja 29); na Nightly struktury naziemne tylko w biomach otwartych i bez wyrównania gruntu (`04-nightly-nowy-model.md` §3); niesprawdzone w grze |
| 9 | Opcje ekranu *Customize* (skala, Tatry, jaskinie, okrywa luźna, rolnictwo…) | zrobione jako plik konfiguracji (R5d-4): Horizon nie ma edytora typu świata moda |
| 10 | Bloki: cienkie pnie (kształt, kolizja, obrys), ścieranie i ścienianie siekierą, sadzonki rosnące w drzewa moda | zrobione (R6a-1, R6a-2): wzrost, siekiera, liście, borówki; pień bez ramion do sąsiadów; niesprawdzone w grze |
| 11 | Pory roku: kalendarz od maja, kolory biomów, fazy liści, opadanie liści, owoce | kalendarz i owoce (R6b-1), barwy liści na gatunek z fazami drzew, sezonowe barwy runa, gołe gałązki, grona jarzębiny i sezonowe opadanie liści (R9-7); bez sezonowych modeli runa (API nie ma modelu zależnego od miejsca); niesprawdzone w grze |
| 12 | Dźwięk lasu według biomu, pory roku i doby, reguła `polishforests:forest_ambience` | zrobione (R6c-1, R6c-2), reguła jako przełącznik w pliku konfiguracji; niesprawdzone w grze |
| 13 | Fauna: sarna, dzik, wiewiórka, sójka, żaba trawna; rytm doby, pory roku, reakcje; reguły `forest_fauna`, `boar_rooting` | logika (R7-1); w świecie (R7-2): ciała wanilii z modelami GeckoLib, spawn przy generacji i spawner, ucieczka, alarmy, głosy, buchtowanie, reguły jako przełączniki w pliku konfiguracji; sarna i dzik z własnym umysłem na ścieżkach Horizon (R7-3a, 02-adapter.md sekcja 30): ucieczka i panika, rytm doby z gęstwiną, stada i szyk watahy, babranie w błocie, szarża lochy; sójka z własnym umysłem i lotem Javy (R7-3b, 02-adapter.md sekcja 32): trasy pod koronami między gałęziami, ucieczka lotem, żer skokami po ziemi, chowanie żołędzi jesienią, skrzek na widok biegnącego gracza; wiewiórka z własnym umysłem i trybem drzewa Javy (R7-3c, 02-adapter.md sekcja 34): ucieczka na pień i na jego drugą stronę, wspinaczka i zejście głową w dół, skoki z drzewa na drzewo, żer na ziemi i w koronie, na ziemi chód królika (skokami); żaba trawna i spawner żab (R7-3d, 02-adapter.md sekcja 35): wariant jako ukryta nazwa żaby wanilii, tekstura i rechot moda, do 6 żab przy graczu w mokrych lasach od marca do października; niesprawdzone w grze |
| 14 | Komendy `/polishforests` (find, elevation, highest, fauna, list, here) i siedlisko w F3 | zrobione (R8a-1–R8a-3); `fauna` liczy zwierzęta moda jako ich gatunki (R8b-2) |
| 15 | Typ świata *Default + Polish Forests* | na Nightly `11cd443` zastąpiony regionem biomów (R9-5, `04-nightly-nowy-model.md` §8): siedliska moda obok biomów wanilii w każdym nowym zwykłym świecie, z fauną i komendami w biomach moda; sprawdzone kontrolą typów i testami, nie w grze. Wersja dla forka `62e533e` (R8b) jest w historii gałęzi |

## 7. Dziennik

- 2026-12-08: rozpoznanie, ten plan, workspace `rust/`, start R1.
- 2026-12-08: R1 część 1: `Noise` zgodny z Javą bit w bit (tablica gradientów skopiowana z Javy, bo `cos` libm różni
  się na ostatnim bicie), klasyfikator siedlisk w trybie NATURAL zgodny bit w bit na 3960 kolumnach z czterech
  zestawów (obie skale, ziarna A i B, z Tatrami): kody siedlisk i DGW. Tryb PRESENT_DAY czeka na model krajobrazu (R2);
  w Rust czyta go przez cechę `ReliefSource`. Złote pliki: `rust/golden/regen.sh` (javac z kopii pakietów, biblioteki
  adnotacji z pamięci podręcznej Gradle, bez uruchamiania Gradle).
- 2026-12-08: R1 część 2: planer drzewostanu (`TreeStandPlan`, `ForestStandMap`, `CrownTerritories`, `ForestBlend`, paleta z `tree_stand.json`) zgodny z Javą bit w bit na 117 fragmentach czterech światów (1248 drzew, plany, mapa drzewostanów, korony); głębokość luki różni się na ostatnich bitach (`Math.sin/cos/atan2` HotSpota), bez wpływu na decyzje.
- 2026-12-08: R2: model krajobrazu (`LandscapeModel`, sieć rzek, meandry, pola Tatr i wody Tatr, pola zgrubne) w `pf-core::landscape`; `sample` zgodny z Javą na 3960 kolumnach (pola dyskretne i kody PRESENT_DAY równe, pola ciągłe w 98–100 % bit w bit, reszta do 1,8e-12 względnie przez `Math.exp/tanh/sin/cos` HotSpota), a skróty SHA-256 z `golden_terrain_m2.txt` (bez Tatr, także suwak 0,5) i `golden_terrain_tatra.txt` równe na 133 z 133 łat.
- 2026-12-09: R4: generator moda treści `pf-content` (`cargo run -p pf-content -- build --repo ..`): 450 deklaracji bloków na 38 szablonach wanilii (właściwości spoza szablonu jako `state_properties`), 31 przedmiotów, nasze modele, tekstury, dźwięki, łupy, receptury i tagi, sprawdzenie odwołań i `polishforests.hmod`; luka: 165 tekstur pochodnych z wanilii (drzwi, klapy, znaki, półki, łodzie), opis w `01-mod-tresci.md`.
- 2026-12-09: R3a: planery obiektów drzewa (`TreeShapePlan`, `SpeciesShape`, `TreeForm`/`TreeSize`, `TreeRequest`, `TreeVoxels`, `CrownCover`, `SplitMemo`, `DeadwoodPlan`, `RootPlan`, `CreepingShrubPlan`, widok `Session.trunks()/rootKinds()`) w `pf-core::tree`, `StrictMath` przez nowy port fdlibm (`pf-core::fdlibm`); zgodne z Javą bit w bit na 859 drzewach (39 094 bloki drewna, 131 425 liści, w tym 99 drzew drzewostanu z terytoriami), 380 obiektach martwego drewna, 411 systemach korzeni i 96 krzewach płożących (`tests/golden/tree.txt`, sekcja `tree` w `GoldenDump`); `Math.sin/cos` HotSpota w korzeniach, wykrotach i krzewach liczone fdlibm, bez różnic na tym zestawie.
- 2026-12-09: R4, D-RH4: `pf-content` liczy lokalnie tekstury pochodne drewna (`--vanilla-jar`/`--vanilla-assets`, port `WoodPartTexture` w `pf-content::wood`): 195 z 225 (165 tekstur modeli + 30 teł edytora znaków, znaki dostają `wood_type`); 30 tekstur bytów łodzi nie ma gdzie trafić (mod treści nie deklaruje typów łodzi). Złoty test na obrazach syntetycznych (`rust/golden/regen-wood.sh`, `wood_parts.txt`): 225 wyników, wszystkie 2^24 kolorów i przebiegi `wood`/`luminance`/`tone`/`ramp` równe Javie bit w bit.
- 2026-12-09: R3b: `Ecotone`, `StandVacancies`, `TransectPalettes` (z `ForestCensus.fitLogistic` w `pf-core::norms`), `ColumnPlan`, `AnthillPlan`, decyzje warstw roślin (`stand::plant_layer`: `Dispatcher`, sole, `DecorationRandom`, `ChunkEcotones`, `VegetationColumns` na abstrakcyjnych danych) i czysta część `surface` (`SoilBlocks`, `Material`, `BankShelf`, `Microrelief`, `SoilBlend`, `ColumnCache`, `SurfaceBuilder`/`ChunkSurface`, `VerticalScale`/`PolandDimension`/`LooseCover`) zgodne z Javą bit w bit (sekcje `ecotone` i `surface` w `GoldenDump`: 92 fragmenty ekotonów z krawędziami, kodami dowodliwymi, wakatami i transektem, 32 plany powierzchni z 13 materiałami na kolumnę, 2291 roślin, 356 mrowisk); tablica kątów ekotonów niesie 75 wartości `Math.sin/cos` HotSpota, `log1p` przez fdlibm; pętla ziarno → kody drzew zamknięta w `golden_stand.rs` (117 fragmentów, kody i głębokości wody równe); `golden_terrain.rs` tylko z `PF_SLOW_TESTS=1`.
- 2026-12-09: R5a: projekt adaptera `02-adapter.md`; crate `pf-horizon-place` (czysta część: klucze bloków materiałów, drzew i liści, biomy zastępcze wanilii, ustawienia i pień presetu z bramką, `PolandWorld` z planem chunka i pamięcią biomów kwartów, przebiegi kolumn, zapis `TreeVoxels`; 21 testów) i `pf-horizon` poza workspace (bloki przez rejestr, `BiomeMapper`, `ExternalFeature` z dekoderem, teren w `TerrainChunk`, próbki LOD, NBT presetu) sprawdzone `cargo check` z Horizon 62e533e; szkielet pakietu `rust/horizon-bundle` (wstrzyknięcie HEAD konstruktora generatora, rejestracja typu świata, `pipeline.rs` z `PolandPipeline`) sprawdzony w kopii `horizon-world` (`stage-check.sh`); plan obiektów chunka (R5b) jeszcze pusty.
- 2026-12-09: R5b: `ChunkObjects::decorate` w `pf-horizon-place`: mieszanie gleb i pełny `TreeStandFeature` (plan z kodami ekotonów i głębokościami wody z `ChunkSurface`, terytoria koron, wakaty, drzewa proceduralne z korzeniami, nabiegami, mchem, kępą i chmielem, krzewy `FastTreeFeature` z `WorldgenRandom`/Xoroshiro128++, kosodrzewina); plan drzew równy złotym danym Javy w 111 ze 117 chunków (reszta tylko przez głębokości wody zrzutu, plan z głębokościami zrzutu równy wszędzie); każdy zapisany blok w migawce rejestru; `pf-core` czyta JSON przez `RawValue` (bez `arbitrary_precision`); warstwy roślin, martwe drewno i mrowiska zostają na R5b-2.
- 2026-12-09: R5b-2: warstwy kolumn w `ChunkObjects::decorate` po drzewostanie, w kolejności Javy (martwe drewno, podszyt, strefy nadwodne, runo, rośliny wodne: palety `PlantLayerFeature` czytane jak w Javie, `ColumnPlan.of` z solą warstwy, losowanie rośliny z ziarna kolumny, `canSurvive` z tablic Horizon 26.3, kierunki, połowy, woda, forma jednoblokowa, grunt rośliny i krok V13; 61 cech-roślin: `DeadwoodFeature` z brzozą DR1, dołem wywrotu, glebą i okrywą, samotne drzewa, krzewy, kosodrzewina), potem `AnthillFeature`; każdy stan palet i każdy zapisany blok w migawce rejestru albo na liście wanilii; w 29 chunkach złotych każda warstwa stawia rośliny (runo 5173, martwe drewno 45, 1 mrowisko); bez porównania całych chunków z Javą (decyzje po planie zależą od świata gry), planery `pf-core` złote od R3; luki: `cave/glow_lichen`, `tatra/details`, zamarzanie, przetwarzanie końcowe chunka.
- 2026-12-11: R5c-1: detale Tatr. Planery `feature/tatra` w `pf-core::tatra` (`TatraSites` z `find`/`nearest`, `WaterPlan` z `FluidSim`, `MouthPlan`, `HutPlan`, `BoulderPlan`, `Fit`) zgodne z Javą bit w bit (`golden_tatra.rs`: 60 gruntów syntetycznych, 954 kandydatów wodospadu, 300 głazów, kotwice świata gameplay i realistycznego); cecha `place::tatra` (Java `TatraDetailsFeature`) po warstwach roślin, przed mrowiskami. W teście o pełnej wysokości gameplay 32 chunki dają 11 wodospadów, 12 wywierzysk, wylot jaskini i 4 głazy. Odkrycie: w świecie Horizon -64..319 Tatry ponad Y 319 są ścięte do płaskiego płaskowyżu i wodospady się nie budują, więc wysoki świat (R5d) jest warunkiem Tatr w grze. Kopia robocza przeniesiona na D: (`D:/MyProjects/Polish Forests/...`).
- 2026-12-11: R5d-1: wysoki świat. Generator i kształt poziomu klienta (nowe wstrzyknięcie `shape` na `level_shapes`) biorą zakres skali jak typy wymiaru Javy (-64 + 2096, -64 + 832), bez paczki danych od gracza; drugi typ świata „Poland (Gameplay Scale)”. Lista kontrolna drogi do 1.0 w §6a. `PolandClimate` w `pf-core::climate` zgodny z Javą bit w bit.
- 2026-12-11: R5c-3a: zamarzanie wierzchu z klimatem moda (`place::freeze`, krok 10 przed mrowiskami), biom bloku przez zoom biomów wanilii; szczyt Tatr gameplay dostaje śnieg, nizina nie.
- 2026-12-11: R5c-2: 38 biomów moda w Horizon przez paczkę danych świata zapisywaną przez wstrzyknięcie `shape`; generator na szachownicy własnych biomów (kolejność cech jak w Javie), dekoracja wanilii z rudami, geodami, lochami i jeziorami lawy.
- 2026-12-11: R5c-3b: głazy narzutowe z ziarnem dekoracji Javy (losowanie równe Horizon); sprawdzanie typów całego klienta Horizon z wstrzyknięciami pakietu (`stage-check-client.sh`).
- 2026-12-11: R5d-2a: jaskinie wanilii (gęstość 26.3 w rejestrze świata, akwifer, carvery) w potoku; R8a-1: logika komend `/polishforests` z testami.
- 2026-12-11: R8a-2: komendy w hookach Horizon; R5d-2b: biomy jaskiniowe w mapperze biomów, pasma siarki.
- 2026-12-11: R5d-3: struktury wanilii na naszym terenie (broda, maska roślin, kolumny otwarte przez jaskinie w siedliskach).
- 2026-12-11: R5d-4: opcje nowego świata w pliku konfiguracji moda; R6b/R6c-1: logika pór roku i dźwięku lasu z danymi złotymi Javy.
- 2026-12-11: R6a-1: logika zachowań bloków (pnie, siekiera, sadzonki, liście, rośliny) z testami.
- 2026-12-11: R6a-2, R6b-2, R6c-2: bloki, pory roku i dźwięk lasu wpięte w hooki; R8a-3: siedlisko w F3; komenda `fauna`.
- 2026-12-23: R9: przejście na oficjalny Horizon Nightly 2026-12-06 (`11cd443`), w którym mod natywny jest osobnym
  crate'em na publicznym API. Warstwa po stronie gry napisana od nowa w `rust/crates/pf-horizon-mod`: generator
  „Poland”, typy świata, punkt startu, bloki, pory roku, dźwięk lasu, komendy, F3, konfiguracja, fauna. Pakiet dla
  launchera buduje `pf-content build --native`. Otwarte: typ „Default + Polish Forests”. Straty i stan:
  `04-nightly-nowy-model.md` §3, §9, §10. Nic nie było uruchomione w grze.
- 2026-12-24: R9-8: własne jaskinie moda w świecie „Poland” (decyzja użytkownika): `own_caves.rs` (szum 3D, tunele,
  komory, okrywa z rzadkimi wejściami, strop pod wodą, lawa na dnie, kras Tatr), wpięte w `build_terrain` i w plan
  chunka (kolumny otwarte dla dekoracji); porost świecący i źródła wanilii w paczce bez bramki moda. Opis i braki:
  `04-nightly-nowy-model.md` §11. Nic nie było uruchomione w grze.
- 2026-12-23: R9-7: odzyskane na Nightly: stada zwierząt wanilii przy generacji chunka w świecie „Poland” (mod
  losuje je sam z listy biomu), barwy liści na gatunek według krzywych Javy i sezonowe barwy borówki i orlicy
  (źródła barw bloków), gołe gałązki bezlistnych koron i grona jarzębiny (ukryty stan liści i własna geometria sekcji), sezonowe
  opadanie liści (własny próbnik wokół gracza), teksty komend nazywające region biomów. Jaskinie: brak drogi publicznej, opcje do decyzji
  w `04-nightly-nowy-model.md` §11. Nic nie było uruchomione w grze.
- 2026-12-23: R9-5: zamiast typu świata „Default + Polish Forests” region biomów (decyzja użytkownika). Osiem
  siedlisk leśnych moda pojawia się na lądzie w około połowie obszarów każdego nowego zwykłego świata; mod sadzi
  drzewostany po wygenerowaniu chunka (odczyty i zapis hurtowy na takcie serwera). Fauna i komendy
  `/polishforests` działają w biomach regionu. Opis, różnice względem Javy
  i braki: `04-nightly-nowy-model.md` §8; lista do sprawdzenia w grze: `03-pierwsza-gra.md` punkt G. Nic nie było
  uruchomione w grze.
