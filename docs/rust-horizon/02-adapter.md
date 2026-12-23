# Port do Rust: adapter Horizon (etap R5)

Stan na 2026-12-09 (R5a). Plan całości: `00-plan.md`. Mod treści: `01-mod-tresci.md`.

**Uwaga (2026-12-23):** ten dokument opisuje warstwę po stronie gry dla forka Horizon `62e533e` (wstrzykiwanie kodu
do klienta: `rust/horizon-bundle`, `rust/crates/pf-horizon`). W oficjalnym Horizon `11cd443` tej drogi nie ma i ta
warstwa została usunięta z gałęzi; obowiązuje `04-nightly-nowy-model.md`. Opisy zachowań (co robi blok, zwierzę,
komenda) pozostają aktualne, ścieżki plików i nazwy haków już nie.

## 1. Cel

Świat „Poland” liczony naszym kodem Rust (`pf-core`) wewnątrz Horizon: teren, woda, biomy, gleby, drzewa,
martwe drewno, korzenie, runo, mrowiska i typ świata w selektorze. Dekorację wanilii (rudy, lochy, geody) i
struktury dalej robi Horizon.

## 2. Co jest przypięte, a co stabilne

| Mechanizm Horizon | Status | Nasze użycie |
|---|---|---|
| `OverworldGenerator::for_world_with_settings`, wstrzyknięcie HEAD z `cancellable = true` | **przypięte do wersji** (nie jest numerowanym hakiem) | podmiana potoku generatora dla „Poland” |
| prywatne typy generatora (`Pipeline`, `SeededPipeline`, `WorkerState`, `ProtoChunk`) przez `[[module]]` w `generator.rs` | **przypięte** | `PolandPipeline` |
| `BiomeMapper` (biomy mapowane przez świat) | publiczne API `horizon-world`, w dokumentacji opisane jako zależne od wersji | biom kolumny z siedliska |
| `ExternalFeature`, `ExternalFeatureDecoder`, `ExternalFeatureWorld` | publiczne API | zapis obiektów chunka |
| `horizon_client::save::custom_presets::CustomPreset` | publiczne API klienta | typ świata „Poland” |
| hak `frame` v1 (`native-hooks.json`) | **stabilny**, numerowany | jednorazowa rejestracja typu świata |
| `BlockRegistry::resolve`, `TerrainChunk`, `TerrainRegion`, `SurfaceSample`, `LodColumn`, NBT | publiczne API | bloki, teren, LOD |

Wersja: fork TheApple05/horizon, `62e533e009eb2fa58cbe10948f2e453fa00b94f2`, zapisana w
`rust/horizon-bundle/horizon-mixin.toml` (`[compatibility] horizon_revision`). Klient Horizon gracza musi być
zbudowany dokładnie z tej wersji, inaczej pakiet się nie nałoży (albo, gorzej, nałoży się na zmienione typy).

## 3. Części potoku Java → mechanizm Horizon

| Część (Java) | Horizon (R5a) | Kod |
|---|---|---|
| typ świata (`world_preset/poland.json`, `PolandSettings`) | `CustomPreset` rejestrowany w haku `frame`. Pień overworldu w NBT ma `type: minecraft:overworld`, generator `minecraft:noise` z ustawieniami `minecraft:overworld`, źródło biomów multi-noise i nasze ustawienia pod kluczem `polishforests:poland` | `place::preset`, `place::settings`, `pf-horizon::preset`, `register_preset.rs` |
| bramka generatora | HEAD konstruktora wybiera pień jak wanilia (pakiet danych, potem zapis, potem preset). Tylko `minecraft:overworld` z kluczem `polishforests:poland` daje nasz generator. Złe ustawienia kończą się błędem, a nie terenem wanilii | `place::preset::gate`, `pipeline.rs::hook` |
| teren, wysokości (`LandscapeModel`) | `PolandPipeline::generate` buduje chunk jak gałąź płaska Horizon, czyli bez szumu, akwiferów, reguł materiałów i wycinaczy. Kolejność: biomy ze źródła mapowanego, struktury z potoku wanilii, bloki z planu chunka (`fill_solid_run`), wysokościomierze, etap TERRAIN | `place::world`, `place::columns`, `pf-horizon::terrain`, `pipeline.rs` |
| woda, akwifer | woda stojąca z planu (morze, jeziora, rzeki, potoki) jako bloki `minecraft:water`. Akwiferów i lawy brak | jak wyżej |
| biomy (`PolandBiomeSource`) | `BiomeMapper` owija multi-noise overworldu. Kwartowi odpowiada biom siedliska jego kolumny, klasyfikowanej w środku kwartu (`q*4+2`), na każdej wysokości. Wyniki trafiają do pamięci podręcznej bez blokad | `pf-horizon::biome_mapper`, `place::world::QuartBiomes` |
| powierzchnia (`SurfaceBuilder`, `MaterialStates`) | `ChunkSurface` → przebiegi bloków na kolumnę. Materiały są rozwiązywane raz na świat; brak bloku kończy konstruktor błędem z nazwą bloku | `place::columns`, `pf-horizon::blocks` |
| drzewa (`ProceduralTreeFeature.writeCounted`) | port 1:1 w `place::trees::write_tree` na `ObjectWorld`, a ten na `ExternalFeatureWorld` (zapis w chunku generacji, z wysokościomierzami) | `place::trees`, `place::decoration`, `pf-horizon::feature` |
| martwe drewno, korzenie, krzewy płożące, runo, mrowiska | ta sama droga (`ObjectWorld`): warstwy roślin z palet `PlantLayerFeature` (R5b-2), martwe drewno przez `DeadwoodFeature`, mrowiska przez `AnthillFeature` | `place::layers`, `place::deadwood`, `place::anthills` |
| kolejność dekoracji | dekoracja wanilii z `structures_only` (same kawałki struktur), potem nasze obiekty na regionie 3×3 (`TerrainRegion` z tagami i ziarnem świata) | `pipeline.rs::decorate` |
| dalekie próbkowanie, LOD | `surface_sample` i `lod_grid` z samej próbki modelu: wierzch, materiał gleby, woda, biom. Bez półki brzegowej i mikroreliefu | `pf-horizon::terrain` |
| spawn | pierwsza sucha kolumna na spirali wokół (0, 0), promień 64 chunków | `place::world::spawn_column` |
| struktury, `/locate`, szukanie biomu | potok wanilii (ten sam seed, mapowane źródło biomów) | `pipeline.rs` |
| rudy, lochy, geody | brak w R5a (biomy zastępcze nie niosą dekoracji, bo `structures_only`), od R5c | — |
| pory roku | R6: kolory biomów i fazy liści z modu treści | — |

## 4. Materiały i woksele → bloki

| Źródło | Blok |
|---|---|
| `Material` (powierzchnia) | `Material::id()`: `polishforests:<nazwa>` dla skał i piargów Tatr (`tatra_granite`, `gneiss`, `limestone`, `dolomite`, `granite_scree`, `limestone_scree`, `rendzina`), inaczej `minecraft:<nazwa>` w stanie domyślnym (gleby, skały, woda, bloki diagnostyczne) |
| pień, gałąź (`TreeVoxels`, promień < pełny) | `polishforests:<gatunek kory>[parent=<kierunek>,radius=<r>]` |
| pień pełny | `fullLog`: `polishforests:scots_pine_log`, `minecraft:spruce_log`/`birch_log`, `minecraft:oak_log` (dąb, lipa, jesion, klon), `minecraft:pale_oak_log` (grab, buk), `minecraft:poplar_log`, inne `polishforests:<x>_log`, z `axis` |
| korzeń | `polishforests:tree_root[parent,radius]` |
| liście | `polishforests:<gatunek>_leaves[distance,persistent=false,phase(,marcescent=true)]`. Faza i marcescencja liczone z soli Javy |
| powietrze i zastępowalne | `minecraft:air`/`cave_air`/`void_air`, tagi `minecraft:replaceable_by_trees` i `minecraft:leaves` |

| nabieg korzeniowy (R5b) | `polishforests:<gatunek>_root_flare[parent,radius=1..7]` dla 19 gatunków `RootFlare` (kosodrzewina bez) |
| korzeń w glebie, odsłonięty, ziemia przerośnięta (R5b) | `polishforests:tree_root[parent,radius]`, `minecraft:rooted_dirt`, pod spodem `minecraft:hanging_roots` |
| mech, bielica, kępa, chmiel (R5b) | `polishforests:forest_moss_carpet`, `polishforests:mossy_podzol`, `minecraft:rooted_dirt` + `polishforests:tussock_sedge`, `polishforests:hop[facing]` |
| krzewy waniliowego kształtu (R5b) | dostawcy z konfiguracji `shrub/*.json` (np. `polishforests:white_willow_trunk[parent,radius=1]`, `polishforests:osier_leaves[distance,persistent,phase,waterlogged]`, `minecraft:oak_log[axis=y]`), pod pniem `minecraft:dirt` |
| mieszanie gleb (R5b) | materiał na materiał (`SoilBlend.tops`), tylko gdy w świecie leży wciąż gleba własna kolumny |
| rośliny warstw (R5b-2) | stan bloku z palety (`"id"` albo `{"id","properties"}`), `facing` losowany, gdy blok go ma; rośliny dwuczęściowe `half=lower/upper` (z `waterlogged` z płynu, gdy blok je ma), duży liść przybrzeżnicy na łodygach `big_dripleaf_stem[facing]`, trzcina cukrowa słupem; pokrzywa i kosaciec pod drewnem jako forma jednoblokowa; grunt rośliny reguły (`polishforests:mossy_podzol`, `minecraft:grass_block`, `polishforests:sphagnum_block`) |
| martwe drewno (R5b-2) | drewno jak drzewa (`trees::wood`), gleba talerza `rooted_dirt`/`coarse_dirt`/`dirt`, dół wywrotu, okrywa `minecraft:moss_carpet`/`polishforests:sphagnum_carpet` albo `minecraft:leaf_litter[facing,segment_amount]` |
| mrowisko (R5b-2) | `polishforests:anthill[layers=1..8]` |

Klucze sprawdza test z migawką rejestru Javy (`src/test/resources/registry_snapshot.txt`). Test `decorate_chunk.rs`
dekoruje trzy całe chunki i sprawdza każdy zapisany blok: nasz musi mieć w migawce te właściwości i wartości,
waniliowy musi być na krótkiej liście z właściwościami wanilii. Kształt i płyny bloków (`isFaceSturdy(UP)`,
`isSolidRender`, stan płynu) liczy `blocks::shape` po nazwie i stanie. Tagi (`replaceable_by_trees`, `leaves`, `logs`,
`dirt`, `sand`, `supports_vegetation`, `cannot_replace_below_tree_trunk`, od R5b-2 też `supports_dry_vegetation`,
`supports_small_dripleaf`, `supports_big_dripleaf`, `supports_sugar_cane`, `supports_sugar_cane_adjacently`,
`supports_lily_pad`, `cannot_support_seagrass`, `saplings`) czyta świat Horizon (`block_matches_tag`); `MapWorld`
testów ma ich przybliżenie po nazwie. Test `every_palette_state_is_registered` sprawdza każdy stan, który palety
mogą zapisać (cztery kierunki, obie połowy, z wodą i bez, forma jednoblokowa, grunty roślin, osiem warstw mrowiska).

## 5. Biomy i wysokość

- **Biomy zastępcze (R5a).** Mod treści Horizon nie może dodać biomów: `WORLDGEN_BUNDLES` czyta z modów tylko
  struktury i cechy, a biomy z pakietów danych są filtrowane do tabeli `Biomes` klienta. Dlatego 36 biomów siedlisk
  mapujemy na 14 biomów wanilii, np. bory sosnowe → `old_growth_pine_taiga`, olsy, łęgi i torfowiska → `swamp`,
  buczyny → `dark_forest` (tabela w `place::biomes::vanilla_stand_in`). Skutek: kolory trawy i liści, muzyka i
  spawn mobów są wanilii. Własne biomy przyjdą w R5c, przez hak natywny na `Biomes::load` i rejestrację w
  `GeneratorData`. Kod ma już `BiomeIds::Own`.
- **Wysokość.** Kształt poziomu przychodzi w Horizon tylko z pakietów danych, a typ wpisany w pień zapisu klient
  pomija. Dlatego preset używa `minecraft:overworld` (-64..319), a plan chunka jest przycinany do poziomu. Wysoki
  świat (REALISTIC: -64, wysokość 2096; GAMEPLAY: -64, wysokość 832) wymaga pakietu danych, który zmienia kształt
  `minecraft:overworld`, albo haka natywnego (R5d).

## 6. Kod

- `rust/crates/pf-horizon-place` jest w workspace, bez typów Horizon, z testami. Zawiera klucze bloków, biomy,
  ustawienia, preset z bramką, `PolandWorld` (plan chunka, biomy kwartów, spawn, siedliska chunków z pamięcią,
  las świata), przebiegi kolumn i zapis drzew na `ObjectWorld`. Od R5b także: `habitats` (`ChunkHabitats`,
  `Around`), `forest` (paleta, mieszanie lasów, mapa drzewostanów, terytoria koron, szumy, rodzaje drzew palety),
  `stand` (`TreeStandFeature.plant`), `shrubs` (`FastTreeFeature`, `CreepingShrubFeature`), `tree_extras`
  (`TreeRoots`, `TreeMoss`, `TreeHop`), `soil` (`blendSoil`), `random` (`WorldgenRandom` na Xoroshiro128++) i `data`
  (dane moda przez `include_str!`; `pack.py` wkleja je jako surowe napisy, bo pakiet nie ma plików repozytorium).
- `rust/crates/pf-horizon` jest poza workspace (`exclude`, własny `[workspace]` i `Cargo.lock` skopiowany z Horizon).
  Zależy ścieżką od `rust/.horizon` (gitignore) i zawiera adapter na publicznym API Horizon.
- `rust/horizon-bundle/` to szkielet pakietu natywnego. Zawiera `horizon-mixin.toml`, `polish_forests/pipeline.rs`
  (`PolandPipeline`, kod na typach prywatnych), `generator_head.rs` i `register_preset.rs`.
- **Reguła źródeł:** moduły obu crate nie używają ścieżek `crate::` ani `horizon_world::`, tylko `super::hw::` i
  `super::place::`. `pack.py` wkleja je jako moduły zagnieżdżone do jednego pliku `module.rs` modułu
  `horizon_world::worldgen::generator::polish_forests`. Powód: crate pakietu nie może mieć zależności ścieżkowych,
  więc jedynym `[[crate]]` jest `pf-core` skopiowany do `engine/`.
- **Sprawdzanie** (z korzenia worktree, przez narzędzie slotów):
  - `cargo check --manifest-path rust/crates/pf-horizon/Cargo.toml --target-dir rust/.horizon-target` sprawdza adapter.
  - `bash rust/crates/pf-horizon/stage-check.sh` kopiuje `horizon-world/src` do `rust/.horizon-target/stage`, dokleja
    spakowany moduł i wpisuje ręcznie wstrzyknięcie HEAD (wywołanie `generator_head.rs`), potem uruchamia
    `cargo check --lib`. Sam `rust/.horizon` zostaje nietknięty.
  - Nie budujemy klienta ani całego workspace Horizon.

## 7. Ryzyka

1. **Wersja forka.** Wstrzyknięcie w konstruktor i `[[module]]` w `generator.rs` działają tylko na 62e533e. Każda
   nowa wersja Horizon wymaga ponownego `stage-check.sh` i często poprawek w `pipeline.rs` (sygnatury
   `SeededPipeline`, pola `ProtoChunk`).
2. **Format pakietu niesprawdzony.** Klucze `[[module]]` (`file`, `name`, `source`) i kontrakt pomocnika dla
   cancellable HEAD na funkcji zwracającej wartość (przyjęte `ControlFlow<Result<…>>`) pochodzą z dokumentacji, a
   nie z README horizon-mixins, którego nie ma w źródłach. Trzeba je sprawdzić przed pierwszą budową (R5e).
3. **Dalekie próbkowanie i LOD.** Próbka bez półki brzegowej, mikroreliefu i rozmycia gleb, więc daleki teren
   różni się w szczegółach od chunków. Woda w LOD to tylko lustro.
4. **Struktury.** Rozwiązane: dopasowanie terenu w sekcji 21, wysokości startów z naszego terenu w sekcji 29.
5. **Jaskinie.** Rozwiązane w sekcjach 17 i 20.
6. **Wydajność.** Plan chunka liczy próbkę modelu i klasyfikację dla 256 kolumn. `BlockKey` alokuje się przy
   każdym bloku obiektu, ale stany są w pamięci podręcznej. Biomy kwartów mają pamięć podręczną. Pomiar dopiero w
   grze.
7. **`arbitrary_precision`** (rozwiązane w R5b). `pf-core` czyta dane moda przez `pf_core::json` na `RawValue`
   (cecha `raw_value`, którą Horizon i tak włącza): liczby zachowują tekst i floaty liczy `str::parse::<f32>` jak
   `Float.parseFloat`. Złote testy `pf-core` są bit w bit jak przedtem.
8. **Serwer dedykowany.** Rozwiązane w sekcji 29 (rejestracja typów świata przed odczytem `level-type`), bez gry.
9. **Zapis bez modu.** Pień ma `settings: minecraft:overworld`, więc świat otwarty bez pakietu dostanie teren
   wanilii na nowych chunkach. Bez ostrzeżenia, ale też bez awarii.
10. **Etykieta presetu** to klucz tłumaczenia (`generator.polishforests.poland`), który musi być w plikach języków
    moda treści.

## 8. Podetapy R5

| Podetap | Zakres | Stan |
|---|---|---|
| R5a | ten projekt, `pf-horizon-place` (testy), `pf-horizon` (sprawdzony z Horizon), szkielet pakietu (sprawdzony w kopii `horizon-world`), teren, biomy zastępcze, LOD, zapis drzew, preset | **zrobione 2026-12-09** |
| R5b | `ChunkObjects::decorate`: mieszanie gleb, `TreeStandFeature` (plan, terytoria koron, wakaty, ekotony, drzewa proceduralne z korzeniami, mchem, kępą i chmielem, krzewy waniliowego kształtu, kosodrzewina); `serde_json` bez `arbitrary_precision`; złota kontrola planu drzew z Javą | **zrobione 2026-12-09** (sekcja 10) |
| R5b-2 | warstwy roślin (`PlantLayerFeature`: martwe drewno i pniaki przez `DeadwoodFeature`, podszyt, strefy nadwodne, runo, rośliny wodne), `AnthillFeature`, ich mapowanie bloków | **zrobione 2026-12-09** (sekcja 10) |
| R5c-1 | detale Tatr (`tatra/details`: wodospady, wywierzyska, wyloty jaskiń, szałasy, głazy z porostami i piargiem): planery w `pf-core::tatra` złote z Javą, cecha w `place::tatra` | **zrobione 2026-12-11** (sekcja 11) |
| R5c | własne biomy (hak `Biomes::load` i `GeneratorData`); rudy, lochy, geody i głazy narzutowe przez cechy wanilii z ziarnami Javy (`FeatureDecorationPlan` z listami kroków `BiomeDecoration`); `freeze_top_layer` | |
| R5d-1 | wysoki świat (wysokość skali dla generatora i kształtu poziomu klienta) i typ świata „Poland (Gameplay Scale)” | **zrobione 2026-12-11** (sekcja 13), niesprawdzone w grze |
| R5d | jaskinie, struktury na naszym terenie, pełniejsza próbka LOD | |
| R5e | pierwsza budowa `horizon-launcher` u użytkownika, sprawdzenie w grze, pomiar wydajności | wymaga użytkownika |

## 9. Do decyzji użytkownika

- Biomy zastępcze wanilii na czas R5a–R5b (domyślnie tak).
- Wysoki świat: pakiet danych ze zmienionym kształtem `minecraft:overworld` dołączony do pakietu, czy na razie
  -64..319.
- Zgoda na przypięcie do forka 62e533e (gracz buduje klienta z tej wersji).
- Czy zostawić zapasowy pień wanilii (`settings: minecraft:overworld`), czy wymagać modu (świat bez modu się nie
  otworzy).

## 10. R5b i R5b-2: co dostaje chunk i czego jeszcze nie ma

Każdy chunk dekoruje `ChunkObjects::decorate` (z `ExternalFeature` i z przebiegu potoku), w kolejności Javy:

1. **Mieszanie gleb** (`PolandChunkGenerator.blendSoil`): `SoilBlend.tops` z regionu ekotonów i mieszania lasów;
   wierzch suchej kolumny zmienia się tylko, gdy w świecie leży jeszcze materiał własny kolumny.
2. **Drzewostan** (`TreeStandFeature.plant`): kody ekotonów (`ChunkEcotones.trees`), głębokości wody z siedlisk
   (`ChunkSurface`: półka brzegowa i mikrorelief, nie przybliżenie z `StandDump`), rampa zasięgów z O i P środka
   chunka, luki, mapa drzewostanów, terytoria koron i pole zasięgu modrzewia z wysokości wierzchów. Potem po kolei
   każde drzewo planu:
   - **zastępcze** (`shrub/*`): losowanie `WorldgenRandom(Xoroshiro)` z ziarnem pozycji (`DecorationRandom.seed`,
     `TREE_SALT`), filtr `would_survive` sadzonki dębu (wierzba też na piasku i żwirze), wzrost `FastTreeFeature`
     (pień prosty albo kępa, liście fancy, bush albo spruce, odległości liści przeszukaniem od pni, dekorator
     chmielu); kosodrzewina przez `CreepingShrubFeature` z wierzchów siedlisk;
   - **proceduralne** (`tree/*`): pominięte nad wodą; terytorium z wakatami drzewostanu (`StandVacancies` z wodą i
     rampą sąsiadów); podstawa pnia sprawdzona w świecie (powietrze albo `replaceable_by_trees`, pod spodem pełna
     góra albo pole uprawne), więc drzewo widzi drzewa zapisane wcześniej, też z chunków sąsiednich; wiek (młodnik w
     luce, samotne co najmniej dojrzałe), forma (wiatrowa ku zawietrznej `leeAzimuth`), `TreeShapePlan`, zapis
     `writeCounted`, potem bielica omszona, korzenie i nabiegi (`RootPlan`, `TreeRoots`, torf na bagnie), kępa olszy
     w olsie naturalnym, mech (`TreeMoss`) i chmiel (`TreeHop`).
3. **Warstwy kolumn** (R5b-2, `PlantLayerFeature.plant`, `place::layers`), po kolei: martwe drewno, podszyt, strefy
   nadwodne, runo, rośliny wodne. Paleta warstwy (`worldgen/feature/<warstwa>.json`) jest czytana tak jak w Javie:
   reguły z dopasowaniem siedliska (`palette::matcher` z `pf-core`), środowiskiem, głębokościami, gruntami, pokryciem,
   kępą, krawędziami, kształtem kęp i roślinami rozproszonymi dopisanymi po skupionych; rośliny bez wag scalone jak
   `plants.indexOf(p.withWeight(1))`. Kolumny (`VegetationColumns.of`) biorą grunt z bloku wierzchu w świecie w chwili
   warstwy, kody ekotonów i krawędzie lasu (`ChunkEcotones`, wspólne z drzewostanem) dla martwego drewna, podszytu i
   runa. Plan `ColumnPlan.of` z solą warstwy, potem każda roślina z losowaniem `WorldgenRandom(Xoroshiro)` o ziarnie
   kolumny (`DecorationRandom.plantSeed`):
   - **roślina-blok** tylko na miejscu wolnym (powietrze, pnącze, chmiel; na dnie źródło wody), z `canSurvive` według
     tablic przeżycia roślin Horizon 26.3 (`plant_blocks::survival`: roślinność, sucha roślinność, rośliny
     dwuczęściowe, okrywy na pełnym bloku, dywany, trzcina, lilia wodna, trawa morska, przybrzeżnice); kierunek,
     wysokość, połowy, woda i forma jednoblokowa jak w Javie; potem grunt rośliny reguły pod nią (bielica → bielica
     omszona albo darń, mech torfowiska → torfowiec) i krok V13 (bielica każdej kolumny reguły z
     `plant_ground_columns`);
   - **roślina-cecha** (61 cech `deadwood/*`, `stump/*`, `shrub/*_thin`, kosodrzewina, `tree/birch/stunted`,
     `tree/rowan_understory`, `tree/scots_pine/stunted`) także na dywanie mchu, przez filtry swojej cechy
     umieszczonej (`would_survive` sadzonki dębu, piasek lub żwir pod spodem) i swoją cechę: `DeadwoodFeature`
     (`place::deadwood`: podstawa na wierzchu suchych siedlisk, brzoza drzewostanu brzozowego DR1,
     `DeadwoodPlan.request`/`plan`, zapis drewna w kolejności planu, dół wywrotu, gleba talerza, mech albo ściółka
     liściasta obok zapisanego drewna), samotne drzewo `ProceduralTreeFeature`, krzew `FastTreeFeature` z losowaniem
     rośliny albo kosodrzewina.
4. **Mrowiska** (R5b-2, `AnthillFeature`, `place::anthills`): kandydaci `AnthillPlan` z domem w chunku, osadzenie na
   kodach siedlisk chunka i sąsiadów (bez mieszania lasów) i mapie drzewostanów, próby po kolei, aż jedna się zmieści
   (sucha, równa najwyżej o blok, pełne góry, bez drewna w obrysie i pierścieniu, w drodze tylko powietrze, rośliny
   i śnieg); kopiec warstw `anthill[layers]`, górne połowy roślin nad nim usunięte.

**Co dostają chunki testowe** (`decorate_chunk.rs`, świat gameplay 20260927 bez rolnictwa, otoczenie 5×5 chunków
powierzchni, stan 2026-12-09): (440, -381): 10 drzew, martwe drewno 1 (pniak), podszyt 2 (krzewy), runo 198, 118
gruntów roślin (bielica omszona), 1836 zmienionych bloków; (159, -437): 16 drzew, podszyt 3, runo 144; (-55, 360):
13 drzew, martwe drewno 3 (1 kłoda, 2 pniaki), podszyt 8, runo 143. Strefy nadwodne i rośliny wodne nie trafiają do
tych trzech chunków. W 29 chunkach złotych danych `stand_gameplay_a`
każda warstwa coś stawia: 307 drzew, martwe drewno 45 (4 kłody, 3 złomy, 38 pniaków), podszyt 76, strefy nadwodne
142, runo 5173, rośliny wodne 14, 82 krzewy warstw, 7 samotnych drzew, 1071 gruntów roślin, 1 mrowisko.

**Zgodność warstw z Javą.** Decyzje `ColumnPlan.of`, `AnthillPlan` i `DeadwoodPlan` są w `pf-core` zgodne z Javą bit
w bit (złote testy R3a i R3b na paletach syntetycznych); sól warstw, ziarna roślin i kolejność cech w chunku są te
same co w Javie. Czytanie prawdziwych palet sprawdzają testy jednostkowe (liczby reguł 25/33/25/51/6, scalanie
roślin, filtry cech). Porównania całych chunków z Javą nie ma: decyzje rośliny po planie (miejsce wolne,
`canSurvive`, grunt) zależą od bloków świata Minecrafta, a zrzut złotych danych nie ma świata (sprawdzenie w grze).

**Zgodność z Javą.** `tests/stand_golden.rs` liczy plan drzew (kolumna, drzewo palety = pozycja, gatunek, forma,
warstwa korony) dla wszystkich 117 chunków czterech światów złotych danych `stand_*.txt` (dwa ziarna, obie skale) z
własnego świata adaptera. Kody ekotonów są równe we wszystkich chunkach. Plan liczony z głębokościami zrzutu jest
równy planowi Javy we wszystkich chunkach (sama orkiestracja). Plan z głębokościami siedlisk jest równy w 111 ze 117
chunków; 6 chunków różni się wyłącznie przez głębokości wody (zrzut brał `max(1, ceil(woda - powierzchnia))` z
próbki modelu, gra i adapter biorą wodę planu powierzchni). Rozmiary drzew to wynik `TreeShapePlan` z `pf-core`
(złote testy kształtu w R3a); zapis do świata zależy od bloków już leżących w świecie, tak jak w Javie.

**Luki i przybliżenia.**

- **Reszta kroku 9.** `cave/glow_lichen` czeka na jaskinie (filtr `polishforests:caves`). Zamarzanie wierzchu od
  R5c-3a (sekcja 14). `tatra/details` od R5c-1 (sekcja 11). Nośnik mączki kostnej (`bone_meal/*`) ma `count: 0`
  i niczego nie stawia.
- **Brak przetwarzania końcowego chunka.** Java znaczy rośliny do `markPosForPostProcessing` (roślina, która po
  zmianie podłoża przez późniejszy chunk nie może stać, znika; górna połowa bez dolnej też). Adapter tego nie robi:
  dekoracja idzie w kolejności przebiegu Horizon i podłoże pod rośliną zmienia tylko późniejsza warstwa tego samego
  regionu.
- **Przeżycie roślin z tablic Horizon** (`block_survival.rs`, `survival.rs` 26.3), nie z kodu gry; nasze rośliny
  według rodzin bloków moda (sezonowe, okrywy, krzewinki, zioła, wysokie). Kierunek i wysokość losuje
  `WorldgenRandom` adaptera (patrz niżej), nie bity gry.
- **Liczniki i plany Javy** (`ModFeatures.STATS`, `HERB_PLANS`, `ANTHILL_PLANS`, `woodyPlaced`, liczniki
  `DeadwoodFeature`) nie mają odpowiednika; `DecorationStats` liczy rośliny warstw, rodzaje martwego drewna, krzewy,
  samotne drzewa, grunty roślin i mrowiska.
- **Losowość Minecrafta.** `WorldgenRandom` nad `XoroshiroRandomSource` (`random.rs`) jest napisany ze
  standardowego algorytmu Xoroshiro128++ i `next(bits)`/`nextInt(bound)` w stylu `java.util.Random`, sprawdzony
  wektorami referencyjnymi i z implementacją Horizon (`horizon-core/src/random*.rs`), nie z bitami gry. Używają go
  krzewy zastępcze (wysokość, kępy, rogi liści bush, spruce) i od R5b-2 rośliny warstw (kierunek, wysokość,
  krzewy warstw).
- **Kawałki wanilii krzewów** (wysokość pnia, `maxFreeTreeHeight`, pień prosty, trzy placery liści,
  `tryPlaceLeaf`) idą za algorytmami z drzew Horizon; reguła `minecraft:soil_beneath_tree` (ziemia pod pniem, chyba
  że blok jest w `#cannot_replace_below_tree_trunk`) jest odtworzona z pamięci, nie z danych gry. Kolejność bloków
  dekoratora chmielu krzewów: Java iteruje `HashSet`, adapter posortowane pozycje (różnica tylko, gdy dwie podpory
  dzielą ten sam blok powietrza).
- **Kształt bloków po nazwie.** `blocks::shape` zna gleby, skały, nasze bloki i rośliny wanilii, które piszą cechy;
  blok spoza tej listy liczy się jako pełny. Bloki innych modów mogą dać inną podstawę niż w Javie.
- **Brak struktur, jaskiń i kolumn zablokowanych** w siedliskach (świat „Polska” w Horizon ich nie ma): odstępy od
  struktur i gałęzie biomów wanilii z Javy nigdy nie działają.
- **Pamięć siedlisk** trzyma 4096 chunków na świat i czyści się w całości po przepełnieniu (siedliska liczy się
  wtedy od nowa z planu chunka, wynik ten sam).
- **Wysokość świata w testach**: -64..319; świat realistyczny wyższy niż 319 czeka na R5d.
- **Tatry ścięte na Y 319 (do R5d-1).** Skala gameplay sięga Y 767 (`VerticalScale.GAMEPLAY`), a świat Horizon ma -64..319:
  plan chunka jest przycinany, więc cała część Tatr ponad 319 to płaski płaskowyż na samej górze świata. Na
  kotwicach wodospadów (800–1850 m) wierzch jest wszędzie 319 i żaden wodospad nie znajduje spadku. Wysoki świat
  (R5d) jest więc warunkiem Tatr w grze. Droga w Horizon (przegląd źródeł 62e533e): wysokość poziomu klient bierze
  wyłącznie z włączonych paczek danych w folderze `datapacks/` świata (`world_loading.rs` `level_shapes`,
  `overrides.rs` `level_height`), domyślnie -64..319. Paczka świata z `data/minecraft/dimension_type/overworld.json`
  (np. `min_y` -64, `height` 832) zmienia wysokość i dla klienta, i dla generatora (limit 4064 bloków, wielokrotności
  16). Typ wpisany w gałęzi `level.dat` (np. `polishforests:poland_gameplay`) czyta tylko generator, klient go
  pomija, więc nadpisywać trzeba `minecraft:overworld` albo dać gałąź `data/minecraft/dimension/overworld.json` w
  paczce. Mod treści (`.hmod`) nie może nieść typów wymiaru (`WORLDGEN_BUNDLES` bez nich), haki natywne tylko
  odczytują wysokość. Niesprawdzone: stałe `MIN_Y`/`SECTIONS` w `light.rs`, `gfx/block_light.rs`, `lod/mesh.rs`.

## 11. R5c-1: detale Tatr

`place::tatra::place` (Java `TatraDetailsFeature`) działa po pięciu warstwach roślin, przed mrowiskami, jak
`tatra/details` na końcu kroku 9. Poza zasięgiem masywu (test pudełka chunka) nic nie robi.

- **Kotwice i plany** to `pf-core::tatra` (Java `feature/tatra`): `TatraSites` (siatka komórek na rodzaj, kotwica w
  haszowanym miejscu, test miejsca z modelu; także `find` i `nearest` dla przyszłych komend), `WaterPlan` z modelem
  przepływu `FluidSim`, `MouthPlan`, `HutPlan` (tylko tryb PRESENT_DAY), `BoulderPlan` i `Fit`. Złoty test
  `golden_tatra.rs` (sekcja `tatra` w `GoldenDump`, `TatraDump.java`): wodospady, źródła, wyloty i szałasy na 60
  syntetycznych gruntach (stopnie, płaskie, puste komory, jeziora, pnie, chunk do zapisu), każdy surowy kandydat
  wodospadu z dopasowaniem i liczbą komórek poza planem, 300 głazów i kotwice dwóch światów (środek masywu do 12 km,
  `find`, `nearest`); wszystko równe Javie. `FluidSim` jest monotonicznym domknięciem, więc kolejność `HashSet` Javy
  nie zmienia wyniku.
- **Grunt planów** (`Region`): wierzchy z siedlisk 3 × 3 chunków (`Around`), bloki regionu ze świata; odczyt poza
  oknem odrzuca kotwicę jak `OutOfWindow`. Plan pisze tylko do własnego chunka, wierzch nad najwyższą komórką kolumny
  (rośliny, śnieg) jest czyszczony.
- **Głazy**: 14 kandydatów na chunk, pominięte przy wodzie, korycie, płacie śniegu i w zasięgu kotwic 3 × 3 chunków;
  rumowiska blokowe (od 1000 m, piarg, kocioł, morena, żleb, dolina U i pole szumu), moreny, dna dolin, rzadko
  gdzie indziej; w lesie co czwarty; porosty na wierzchu (25 % na wapieniu i dolomicie, 45 % na granicie); wokół
  dużych głazów rumowiska piarg zamiast gleby.
- **Bloki**: skały i piargi Tatr, `minecraft:water` (źródło, `level=1` krawędź, `level=8` spadająca), porost skalny
  `segment_amount=2..4`, modrzew moda (deski, kłoda z osią, schody z kierunkiem), `minecraft:hay_block`.
- **Przybliżenia**: `BlockState.isSolid`, `canBeReplaced`, pusty kształt kolizji i `hasBlockEntity` po nazwie bloku
  (`place::tatra::solid`, `can_be_replaced`, `no_collision`, `has_block_entity`); świat Horizon nie ma jaskiń, kolumn
  zablokowanych ani maski struktur w siedliskach, więc warunki `caveOpened`, `blocked` i odstępu od kawałków struktur
  nigdy nie odrzucają głazu.
- **Test** (`decorate_chunk.rs`, `the_tatra_anchors_get_their_details`): 24 chunki kotwic świata gameplay 20260927 i 8
  chunków obok, w świecie o pełnej wysokości gameplay i ze skałą 48 bloków w głąb: 11 wodospadów, 12 wywierzysk, 1
  wylot jaskini, 4 głazy, żadna kotwica odrzucona, każdy zapisany blok w migawce rejestru albo na liście wanilii. W
  świecie -64..319 te same kotwice wodospadów nie dają nic (sekcja 10, Tatry ścięte).

## 12. Klimat

`pf-core::climate` (Java `PolandClimate`): T = T_bazowa - Γ·max(0, m(y)) + 0,011·n(x, z), z metrami n.p.m. ze skali
pionowej świata i szumem o stałym ziarnie. Złoty test `golden_climate.rs` (sekcja `climate`): 4000 punktów obu skal,
temperatura i szum równe Javie bit w bit. Podstawa pod zamarzanie wierzchu (`freeze_top_layer`) z naszymi
temperaturami.

## 13. R5d-1: wysoki świat i dwa typy świata

- **Wysokość.** Świat „Poland” ma zakres skali jak typy wymiaru Javy: 1:1 `min_y` -64, wysokość 2096 (Y do 2031),
  gameplay -64 + 832 (Y do 767); `place::preset::level_height`. Generator (`pipeline.rs` `build`) daje ten zakres
  potokowi wanilii i terenowi (`PolandTerrain`); szum wanilii mieści się w nim i zostaje bez zmian.
- **Klient.** Horizon bierze kształt poziomu tylko z paczek danych świata, więc pakiet ma drugie wstrzyknięcie,
  `shape`: HEAD z anulowaniem na `horizon_client::game::world_loading::level_shapes`
  (`level_shape_head.rs`). Dla zapisu, którego gałąź overworldu niesie nasze ustawienia, zwraca kształty z naszym
  overworldem (Nether i End nadal z paczek świata, powtórzone ciało funkcji z 62e533e); dla każdego innego świata
  idzie ciało oryginalne. Magazyn chunków, światło i renderer dostają wtedy ten sam zakres co generator. Paczka danych
  od gracza nie jest potrzebna.
- **Typy świata.** Pakiet rejestruje dwa: `polishforests:poland` (1:1, `PolandSettings::PRESET`) i
  `polishforests:poland_gameplay` (`PRESET_GAMEPLAY`), etykiety z plików językowych moda treści
  (`generator.polishforests.poland`, `…poland_gameplay`). Rozpoznanie zapisu po polu `scale` ustawień.
- **Niesprawdzone (bez gry):** stałe `MIN_Y`/`SECTIONS` w
  `light.rs`, `gfx/block_light.rs` i `lod/mesh.rs` mogą nie obsłużyć wysokiego świata; wysokość chmur i inne atrybuty
  typów wymiaru Javy (`cloud_height` 1060 i 381) zostają jak w wanilii.

## 14. R5c-3a: zamarzanie wierzchu

`place::freeze` (wanilia `FreezeTopLayerFeature` z `Biome.shouldFreeze`/`shouldSnow`) w kroku 10, przed mrowiskami.
Temperatura z `pf-core::climate` (Java `BiomeTemperatureMixin`) dla biomu siedliska bloku nad wierzchem, tryby
`BiomeFreezeMixin` (morze nigdy, rzeka i potok poniżej 0,05). Biom bloku: zoom biomów wanilii (`ObjectWorld::biome_quart`,
w adapterze `horizon_core::biome::BiomeZoom` z zaciemnionym ziarnem świata) nad biomami kwartów `PolandWorld`.
Wierzch: `MOTION_BLOCKING` (w adapterze mapa wysokości chunka regionu, w testach skan od góry). Woda źródłowa
zimniejsza niż 0,15 staje się lodem; powietrze z pełną górną ścianą pod spodem dostaje warstwę śniegu, a blok z
właściwością `snowy` pod nią staje się ośnieżony. Test: szczyt Tatr gameplay (2510 m) dostaje 200 warstw śniegu w
jednym chunku; kotwice wodospadów (800–1850 m) i nizina nic (granica śniegu w klimacie moda ok. 2000 m n.p.m.).
Bez Serene Seasons pora roku nie zmienia temperatury.

## 15. R5c-2: biomy moda przez paczkę danych świata

- **Droga (przegląd źródeł 62e533e).** Horizon robi z biomu prawdziwy biom (zapis w chunkach po nazwie, kolory
  klienta z `effects` i `attributes`, dekoracja jego `features`) tylko wtedy, gdy definiuje go paczka danych świata
  (`world_loading::packed_biomes`, `GeneratorData::load_with` z nakładką paczek). Mod treści biomów nie dodaje.
- **Paczka.** `place::world_pack` (pliki z `world_pack_files.rs`, lista z `world_pack_list.py` nad
  `src/main/generated`): 38 biomów moda, nasze cechy umieszczone, które biomy wymieniają, i tagi biomów (również
  dopiski do tagów wanilii `has_structure/*`, `is_forest`…). Wstrzyknięcie `shape` zapisuje ją w
  `datapacks/polishforests_poland/` każdego świata „Poland”, zanim gra przeczyta paczki świata (plik zapisywany
  tylko, gdy brakuje go albo różni się). Paczka nowa dla świata włącza się sama (`enabled_ids`).
- **Generator.** Gdy dane generatora mają wszystkie 38 biomów, mapper daje własne identyfikatory
  (`BiomeIds::Own`), źródło wanilii staje się szachownicą dokładnie tych biomów, więc kolejność cech dekoracji jest ta
  sama co nad źródłem biomów Javy i cechy wanilii dostają ziarna Javy, a dekoracja wanilii przestaje być ograniczona
  do struktur: rudy, geody ametystu, głębokie jeziora lawy (`deep_lava_lake`) i lochy (`monster_room`) idą w
  dekoracji Horizon. Bez paczki: biomy zastępcze i same struktury, jak w R5a (z ostrzeżeniem w logu).
- **Co Horizon pomija.** Nasze typy cech (`polishforests:tree_stand`…) i modyfikatory umieszczenia
  (`polishforests:caves`, `habitat`, `lake_clearance`, `top_of_world`) nie mają dekodera: te cechy są pomijane w
  dekoracji wanilii (z zachowaniem miejsc w kolejności), a ich obiekty pisze nasz przebieg. `minecraft:freeze_top_layer`
  zamieniamy w biomach paczki na `polishforests:freeze_top_layer` bez cechy skonfigurowanej (zamarzanie z klimatem moda
  robi `place::freeze`). Do zrobienia w R5c-3: głazy narzutowe (`polishforests:habitat`) i cechy jaskiń
  (`polishforests:caves`: jeziora lawy pod ziemią, skamieniałości, źródła, magma, porost jaskiń) czekają na jaskinie
  i własny filtr.
- **Niesprawdzone (bez gry):** czy `GeneratorData` przyjmie cechy umieszczone z nieznaną cechą skonfigurowaną bez
  błędu całego ładowania (przegląd mówi: pominięte z wpisem w logu); F3 nie pokazuje biomu z paczki (Horizon
  `debug_lines.rs` czyta tabelę bazową); świat otwarty bez moda zamieni nasze biomy na równiny na stałe; serwer
  `horizon-server` nie zapisuje paczki sam.

## 16. R5c-3b: głazy narzutowe i sprawdzanie typów całego klienta

- **Głazy narzutowe** (`place::erratics`, Java `polishforests:glacial_erratics`): w naszym przebiegu po mieszaniu gleb,
  przed drzewami (krok 2 w Javie). Cały łańcuch umieszczenia jak w Javie, z ziarnem dekoracji wanilii cechy (indeks 1,
  krok 2: `setDecorationSeed`, `setFeatureSeed`): `rarity_filter` 1 na 6, `in_square`, wysokość z wierzchu terenu planu
  (Java `OCEAN_FLOOR_WG` przed strukturami), filtr siedliska (wpływ gór najwyżej 0,3 i gleby moren z pliku cechy),
  wybór ważony (granit 5, dioryt 2, omszały bruk 3) i `block_blob` wanilii (zejście do bloku z
  `#minecraft:forest_rock_can_place_on`, trzy kule). Test `pf-horizon/tests/random.rs`: nasze losowanie dekoracji
  (`WorldgenRandom` z ziarnem dekoracji i cechy, `nextFloat`, `nextInt`) równe `WorldgenRandom<XoroshiroRandom>` Horizon.
  Test dekoracji złotych chunków wymaga co najmniej jednego głazu.
- **Sprawdzanie typów klienta** (`pf-horizon/stage-check-client.sh` ze `stage-client.py`): kopia całego przypiętego
  obszaru roboczego Horizon w `rust/.horizon-target/client-stage` (synchronizowana plik po pliku), z modułem pakietu,
  crate'em `pf-core` i każdym wstrzyknięciem z `horizon-mixin.toml` wpisanym ręcznie w funkcję docelową (HEAD, z
  anulowaniem: `if let Break(r) = helper(..) { return r; }`), potem `cargo check -p horizon-client`. Pierwsze
  sprawdzenie ok. 5 min, kolejne kilkanaście sekund. Sprawdzone, że łapie błąd w helperze klienta. Wstrzyknięcia
  `shape` i `preset` (rejestr typów świata) przechodzą.

## 17. R5d-2a: jaskinie wanilii (J1)

- **Część czysta** (`place::caves`): kolumny modelu (`Columns`: wierzch i woda ze streszczeń kolumn, suche skały i kras
  Tatr), osłona den wód (`guards`, `edge_near`, 4 bloki pod najniższym dnem sąsiedztwa 3 × 3), zapis zmienionych bloków
  (`CaveCarving`), `dry` (suche skały Tatr nad poziomem morza) i `finish` (strop z piasku → piaskowiec, ze żwiru →
  kamień, odsłonięta ziemia pod darnią → wierzch kolumny), rzeźba poziomu biomów jaskiniowych (`Relief`, `smooth_top`).
- **Część Horizon** (`pf-horizon::caves`): gęstość jaskiń 26.3 złożona jako JSON w rejestrze gęstości świata. Formy
  `postProcess` (mnożenie przez 0,64 wewnątrz interpolacji), `yLimitedInterpolatable`, `remap`, `mappedNoise` i
  `underground` sprawdzone w kodzie bajtowym 26.3 (javap na jarze z pamięci Gradle, nic nie trafia do repozytorium).
  Graf gęstości Horizon czyta tylko JSON i trzy pola świata, a świat „Polska” nie miesza starych chunków. Dlatego wierzch
  kolumny modelu jedzie w `minecraft:blend_offset`, a kras w `minecraft:blend_alpha`. `entrances` wanilii jest
  dekodowane z definicji świata, z gradientem dużych wejść po Y (−10..30) zamienionym na gradient po głębokości
  (`polishforests:caves/entrances`). Brodę struktur daje `beardifier` potoku wanilii.
- **Akwifer** wanilii (bariery, zalanie, rozlew, lawa z ustawień świata), ale z poziomem powierzchni = wierzch kolumny
  modelu i wykluczeniem deep dark z głębokości biomów jaskiniowych (erozja wanilii). **Carvery** z biomu
  `minecraft:plains` (cave, cave_extra_underground, canyon w kolejności Javy), nakładane jak w Javie: nigdy ponad
  wierzch planu ani osłonę wody.
- W potoku: `PolandPipeline::generate` rzeźbi po planie, `PolandTerrain::fill` wpisuje zmiany i znaczy płyny do
  przetworzenia. Ustawienie świata `caves` włącza je jak w Javie.
- **Niesprawdzone bez gry:** dokładna zgodność z Javą (brak danych 26.3 w repozytorium do testów złotych), czy nazwy
  rejestru gęstości z danych Horizon to `minecraft:overworld/caves/*` (przy braku `entrances` świat się nie
  zbuduje, z czytelnym błędem). Różnice: kolumny otwarte przez jaskinie nie wyłączają jeszcze roślin (Java
  `ChunkHabitats.caveOpened`); biomy jaskiniowe (J2) w R5d-2b.

## 18. R8a-1: logika komend `/polishforests`

- `place::commands`: `list`, `here`, każde `find` (cele, biomy, strefy, drzewostany), `elevation`, `highest` w
  świecie „Polska”, jako drzewo wiadomości (`Msg`: klucze tłumaczeń Javy, linki teleportu), parser składni Horizon
  (`usages`, `parse`, poziomy uprawnień 2 dla wyszukiwań) i wyszukiwania do uruchomienia w wątku (`Search`, limit 60 s).
  Testy `tests/commands.rs` (17): składnia, klucze w `en_us.json` i `pl_pl.json`, `here` w kilku miejscach, `find`
  dla rzeki, jeziora, Beskidów, strumienia, plaży, kotła, stawu, wylotu jaskini, płatu śniegu, biomów, strefy,
  drzewostanu, `elevation`, `highest`. Pominięte tu: `fauna` (doszła w R7-1) i świat „Default + Polish Forests”
  (doszedł w R8b-2, sekcja 28).
- Różnice: `highest` daje Y z powierzchni (Java brała metry jako Y), współrzędne szczegółów Tatr bez linku.
- `pack.py` obsługuje moduły-katalogi (`commands/mod.rs`).

## 19. R8a-2: komendy w grze

- Trzy wstrzyknięcia w hooki stabilne: `register_commands` (usages z poziomami operatora), `perform_command` (linia
  gracza: odpowiedzi natychmiastowe jako `native_feedback`, wyszukiwanie w osobnym wątku; nowe wyszukiwanie tego
  samego gracza zatrzymuje poprzednie) i `server_tick` (odpowiedzi zakończonych wyszukiwań przez `native_tell`).
- Stan w module pakietu (`polish_forests::commands`): świat komend = ostatni zbudowany overworld naszego typu
  („Polska” albo od R8b-2 „Default + Polish Forests”, sekcja 28; jeden świat naraz w kliencie i na serwerze),
  odpowiedzi czekające na tick. Poza overworldem i w świecie wanilii: `polishforests.command.not_poland`.
- `Msg` → `Text`: klucze tłumaczeń (pliki lang moda treści), kolory, kursywa, podpowiedź komendy z dymkiem, link
  teleportu; porażka na czerwono.
- Sprawdzone `stage-check-client.sh` (wstrzyknięcia wpisane w `native_hooks.rs`). Niesprawdzone bez gry: czy
  horizon-mixins wymaga deklaracji wersji API hooków (`"hooks": N`) dla wstrzyknięć w hooki stabilne.

## 20. R5d-2b: biomy jaskiniowe (J2) i pasma siarki

- **Wybór** (`place::cave_biomes`, Java `CaveBiomes`): bujne jaskinie, jaskinie naciekowe, jaskinie siarkowe i deep
  dark, jak w źródle multi-noise wanilii. Biom jaskiniowy wygrywa, gdy jego pełna odległość jest mniejsza od członu
  głębokości biomów powierzchni `min(d², (d − 1)²)`. Głębokość liczona od wygładzonego wierzchu modelu (siatka 64 bloków)
  z własną rzeźbą (`Relief`). Nie bliżej niż 16 bloków od wierzchu kolumny. Tylko poniżej Y 256, z wygaszaniem od Y 224.
  Kontynentalność przemapowana na rozkład pod lądem wanilii (kwantyle Javy).
- **Punkty klimatu** czytane z tabeli multi-noise świata (`presets["minecraft:overworld"]` Horizon), a nie przepisane
  z wanilii. Brak któregoś z czterech biomów to błąd budowy świata.
- **Klimat** z pięciu funkcji gęstości 26.3 (`minecraft:overworld/temperature`, `vegetation`, `continents`, `erosion`,
  `ridges`, nazwy z kodu bajtowego `NoiseRouterData`), skompilowanych z ziarnem świata. Próbkowany w rogu kwartu,
  wierzch i poziom w środku kwartu, jak Java.
- **Mapper biomów** (`biome_mapper::CaveClimate`): pamięć kolumn mapowana bezpośrednio (4096 miejsc). Biomy jaskiniowe
  są dopisane do `additional_biomes`, więc ich cechy wanilii (mech, nacieki, sculk) robi dekoracja wanilii.
- **Pasma siarki** (`caves::SulfurBands`, Java `SulfurBands`): reguła wanilii `overworld/sulfur_cave_bands` na skale
  planu (kamień, deepslate, andezyt), gdzie biom bloku to jaskinie siarkowe. Biom czytany rozmytym zoomem wanilii
  (`BiomeZoom`) z kwartów własnego chunku. Szum `minecraft:sulfur_cave_gradient`. Wpisywane w `fill` przed jaskiniami.
- **Pominięte:** `SculkFastPath`, bo to tylko przyspieszenie Javy (Horizon ma własny sculk).
- **Różnice:** szum pasm w f32 (Java: double), na granicach pasm możliwe pojedyncze bloki inaczej.
- **Niesprawdzone bez gry:** udział biomów i długości płatów (Java `CaveBiomesTest`).

## 21. R5d-3: struktury wanilii na naszym terenie

- Starty struktur, referencje i dekorację elementów robi potok wanilii Horizon, jak dotąd. Nowe jest to, że teren
  dopasowuje się do budynków jak w Javie (`StructureGround`):
  - **Broda.** Pod elementem sztywnym (`beard_thin`, `beard_box`) wierzch gruntu = poziom gruntu elementu − 1. Wokół, do
    12 bloków, nasyp albo wkop o zboczu 1:1. Przy sprzecznych elementach decyduje najbliższy. Element głębszy niż 24
    bloki od wierzchu jest pomijany.
  - **Maska roślin.** Odległość Czebyszewa do najbliższego budynku i do dowolnego elementu, także ulicy.
- Elementy zbiera `pf-horizon::structures::pieces` z referencji chunku (rejestr struktur Horizon: dopasowanie terenu,
  rzut elementu puli, `ground_level_delta`). Broda zmienia plan przed jaskiniami.
- **Końcowe siedliska** (`PolandWorld::keep_final_habitats`): plan po brodzie, maska i kolumny otwarte przez jaskinie.
  Trzymane dla 16 384 ostatnich chunków (najstarsze wypadają). Dekoracja czyta je przed zwykłą pamięcią siedlisk.
- **Odstępy jak w Javie:**
  - drzewostan: krzew 5 od budynku i 2 od elementu; pień 2 od elementu; korona co najmniej `max(3, promień)` od
    budynku i bez kolumn maski;
  - korzenie: bez gruntu przy elemencie i nad otwartą jaskinią;
  - martwe drewno i kosodrzewina: 3;
  - mrowiska: 2;
  - warstwy roślin: nic na elemencie, rośliny-cechy 3;
  - głazy Tatr: 4 i nie nad jaskinią;
  - mieszanie gleb: 1.
- **Pominięte:**
  - filtr `polishforests:cave_opening`: dane moda go nie używają.
- Reguła Javy „w trybie *present day* bez wiosek w lasach” i `/locate` bez struktur niemożliwych w tym świecie:
  zrobione w sekcji 29.
- **Niesprawdzone bez gry:** wygląd wiosek na zboczach, czy referencje Horizon obejmują wszystkie elementy w zasięgu brody.
- `pack.py`: zmienna `PF_PACK_SKIP` pomija w kontroli wskazane moduły (praca w toku).

## 22. R5d-4: opcje nowego świata (*Customize*)

- Horizon nie ma edytora dla typu świata moda. Przycisk *Customize* działa tylko dla płaskiego i jednobiomowego,
  `NativeScreen` to ekrany menu bloków, a ekran tworzenia świata jest zaszyty w `create_world.rs`. Dlatego opcje ekranu
  Javy (`PolandWorldOptionsScreen`) żyją w pliku konfiguracji moda `config/polishforests-common.toml` (hook
  `register_configs`, typ `Common`). Plik powstaje z tekstem domyślnym przy pierwszym starcie. Hooki `config_loading` i
  `config_reloading` zapamiętują tekst.
- Opcje:
  - `region_scale` 0,1–2;
  - `agriculture` (krajobraz dziś / naturalny);
  - `managed_forest_share` 0–1;
  - `loose_cover` (`thin` / `realistic`);
  - `caves`;
  - `tatra`.
- Skala to sam typ świata („Poland” lub „Poland (Gameplay Scale)”).
- Nowy świat bierze opcje w chwili tworzenia (`CustomPreset::overworld`) i zapisuje je w ustawieniach generatora, więc
  późniejsza zmiana pliku nie zmienia istniejących światów. Błędna linia to błąd tworzenia świata z numerem linii.
- Testy: `customize` (3).
- Niesprawdzone bez gry: czy ekran tworzenia świata pokazuje błąd `overworld()` czytelnie.

## 23. R6b/R6c-1: logika pór roku i dźwięku lasu

- `place::season` (Java `season/`, `sound/` i części klienta):
  - kalendarz wbudowany od maja i zgodność z Serene Seasons (`SeasonState`);
  - krzywe kolorów liści gatunków, fazy liści wanilii, opadanie liści;
  - wygląd roślin sezonowych;
  - owoce i borówki (losowy tick, mączka kostna, nadrabianie po wczytaniu chunku);
  - odcienie biomów (trawa, liście, woda, gałązki, grunt, lilie);
  - dźwięk lasu: głosy, przerwy, chór, cisza, sójka, reguła `polishforests:forest_ambience`; `Listener` z cechą
    `AmbienceWorld` dla zapytań do świata.
- Testy: `tests/season.rs` (12) z danymi złotymi Javy (`golden/season.txt`, 39 412 linii, sekcja `season` w
  `rust/golden`), 6 testów jednostkowych.
- Różnice:
  - `XoroshiroSource` napisany z opublikowanego algorytmu, niesprawdzony bit w bit z grą;
  - sin i cos w wyszukiwaniu pnia z fdlibm.
- Do podpięcia w grze (R6-wiring): odcienie i modele klienta, cząstki liści i mrówek, kształty roślin, losowy tick
  borówek, dźwięki moda, tick dźwięku lasu.

## 24. R6a-1: logika zachowań bloków

- `place::blocks_behavior` (Java `block/`):
  - cienkie pnie (rodziny, stan, kształty obrysu, kolizji i podparcia w pikselach, nabiegi korzeniowe, pnie leżące);
  - siekiera (ścinanie kory i ścienianie 7→1, kolejność kroków, zużycie);
  - postawienie i obrót pnia, podstawa pnia;
  - 15 zestawów drewna;
  - sadzonki (rozmiar z danych, gatunek i forma drzewa, wzrost z budowniczymi drzew dekoracji, mączka kostna, światło);
  - liście (odległość, rozpad, liście zimotrwałe);
  - rośliny sezonowe, borówki, pnącza, mrowiska, ukrywanie korzeni pod ściółką.
- Testy: `tests/blocks_behavior.rs` (16) i 12 jednostkowych. Pokrywają:
  - kształty dla promieni 1–7;
  - łańcuchy siekiery;
  - wzrost sadzonek 19 gatunków proceduralnych, czeremchy i kosodrzewiny;
  - współczynniki `SaplingSize` równe 57 plikom JSON sadzonek;
  - id i własności zgodne z `registry_snapshot.txt`.
- Różnice:
  - kształty jako niescalone pudełka;
  - losowość ticka sadzonki to `WorldgenRandom`;
  - podparcie mrowiska przez `sturdy_up`.
- Do podpięcia w grze (R6a-2): kształty bloków w paczce treści albo hookach, `use_item_on` (siekiera), `random_tick`
  (sadzonki, liście, borówki), mączka kostna, `update_shape`, `can_survive`.

## 25. R6a-2, R6b-2, R6c-2, R7-1, R8a-3: bloki, pory roku i dźwięk lasu w grze, komenda `fauna`, F3

- Bloki (`pf-horizon/src/live.rs`, moduł klienta `polish_forests_live`, pomocniki `blocks_*.rs`):
  - `random_tick`:
    - sadzonki rosną w drzewa planisty (paczka treści włącza im losowy tick, a hook bierze każdy, więc szablon nie
      wyhoduje dębu wanilii, dopóki moduł natywny jest włączony; bez niego sadzonka rośnie jak dąb wanilii);
    - liście na granicy rozpadu łączą się na nowo z pniem;
    - borówki dojrzewają i tracą owoce z porą roku (paczka treści włącza im losowy tick).
  - `tick_block`: szybkie opadanie liści odciętych od drzewa (rozpad z łupem przez `destroy_block`).
  - Mączka kostna (`is_valid_bonemeal_target`, `is_bonemeal_success`, `perform_bonemeal`) na sadzonkach i borówkach.
  - Siekiera (`use_item_on`, przedmioty z `#minecraft:axes`):
    - siekiera ze skradaniem ścienia pień o 1;
    - zwykła siekiera okorowuje pnie moda;
    - dźwięk i zużycie siekiery.
  - Zbieranie borówek ręką albo przedmiotem (`right_click_block`): 1–2 borówki, dźwięk.
- Pory roku (`season_colors.rs`, `season_tick.rs`):
  - kolor liści biomów moda w ciągu roku (`biome_foliage`): w borach liściastych krzywa dębu, w mieszanych połowa,
    w iglastych bez zmian;
  - odświeżenie kolorów, gdy zmienia się krok koloru (36 na rok) i przy wejściu do świata.
- Dźwięk lasu (`pipeline.rs` `ambience`, `ambience_tick.rs`, `ambience_players.rs`):
  - słuchacz na gracza, tick gracza na serwerze, siedlisko z klasyfikatora świata (w „Default + Polish Forests”
    z biomu poziomu, sekcja 28);
  - przełącznik `forest_ambience` w `config/polishforests-common.toml` zamiast reguły gry (Horizon nie ma reguł gry
    modów);
  - sprint płoszy sójkę;
  - wylogowanie usuwa słuchacza.
- F3 (`habitat_hud.rs`): linia siedliska pod stopami w ramce w lewym dolnym rogu (F3 zajmuje oba górne rogi), tylko
  w świecie serwera w tym samym procesie, jak w Javie.
- `/polishforests fauna [promień]`: spis żywych mobów poziomu wokół gracza (`report::census`), kategorie wanilii z
  tabeli; nasze zwierzęta liczone jako ich gatunki od R8b-2 (sekcja 28).
- Różnice wobec Javy, z ograniczeń Horizon:
  - Horizon barwi liście tylko kolorem biomu: nie ma koloru na gatunek ani fazy liścia na blok, nie ma odcieni
    gałązek, roślin runa i lilii;
  - nie ma cząstek opadających liści i mrówek ani modeli sezonowych (kształt i wygląd roślin w ciągu roku);
  - kształt pnia bez ramion do sąsiadów (paczka treści ma kształty statyczne `parent,radius`), bo Horizon nie ma
    hooka kształtu zależnego od sąsiadów;
  - głos lasu słyszą gracze w pobliżu punktu, nie tylko słuchacz.
- Niesprawdzone bez gry: wszystko powyżej działa tylko po kontroli typów (`stage-check-client.sh`).

## 26. R7-2: fauna moda w świecie

- Ciała. Horizon nie pozwala modowi dodać typu bytu, więc każdy gatunek to cichy mob wanilii:
  - sarna: krowa;
  - dzik: świnia;
  - wiewiórka: królik;
  - sójka: papuga.
- Rozpoznawanie przez nazwę (`pf-horizon-place/src/fauna/body.rs`): `polishforests:<gatunek>|<cechy>|<wariant>|<ukryte kości>|<akcja>`.
  - Cechy:
    - `m`: samiec;
    - `d`: ciemna wiewiórka;
    - `c`: wiewiórka jedząca szyszki;
    - `e`: kozioł zrzucający poroże wcześnie;
    - `g`: z generacji, nigdy nie znika;
    - liczba: ranga dzika w watasze (Java `Seniority`: 0–9, locha prowadząca 10–19; sekcja 30).
  - Serwer czyta z nazwy, które moby są nasze, i zmienia ją, gdy zmienia się wygląd (sierść, poroże, lustro, akcja).
  - Klient czyta z nazwy, co narysować.
  - Plakietka z nazwą jest ukryta (`fauna_name_tags.rs`, sekcja 29).
  - Nazwa nadana plakietką gracza zamienia zwierzę z powrotem w moba wanilii.
- Model (`fauna/geo.rs`, czysty i w paczce):
  - parser geo i animacji GeckoLib, osadzonych przez `include_str!`;
  - pozy kości, kinematyka Bedrock jak `tools/fauna/model.py`;
  - UV pudełek na ściany w kolejności `Direction`;
  - kroki rysowania (push/pop/translate/rotate/scale/cube) dla `native_draw_cube`.
  - Testy porównują pozy spoczynku i alarmu z `fauna_expected.json`, położenie każdego narożnika i teksele ścian.
  - `fauna_draw.rs` (`mob_submit`):
    - animacja z `animate` gatunku według prędkości chodu, akcji i ziemi;
    - wariant tekstury z nazwy;
    - czerwony błysk zranienia jako odcień;
    - przewrócenie przy śmierci;
    - model wanilii pominięty.
  - Tekstury idą w paczce treści (`assets/polishforests/textures/entity`); modele geo nie, bo moduł natywny je osadza.
- Życie (`fauna/live.rs`, `FaunaLive` bez typów gry; `pipeline.rs` `fauna`; `fauna_tick.rs` na `level_tick_post` w
  overworldzie; `fauna_chunk.rs` na `chunk_load`):
  - spawn przy generacji: nowe chunki z `chunk_load` idą do kolejki i dostają grupy w kolejnych tickach (do 8
    chunków na tick), siedliska z modelu świata „Poland” albo z siedlisk chunków świata „Default + Polish Forests”
    (sekcja 28);
  - runda spawnera co `spawn::INTERVAL` ticków wokół graczy (wędrowcy);
  - znikanie wędrowców dalej niż 128 bloków od wszystkich graczy;
  - role i cechy grup (matka, młode, samotny odyniec, ciemna wiewiórka, wiewiórka jedząca szyszki);
  - sarna i dzik: pełny umysł Javy i ruch po ścieżkach (sekcja 30); sójka: pełny umysł Javy i własny lot
    (sekcja 32);
  - wiewiórka: do R7-3c uproszczony rytm doby, czyli akcja odcinka (żer, odpoczynek, ruch) losowana
    z harmonogramu gatunku o tej godzinie; od R7-3c pełny umysł Javy i tryb drzewa (sekcja 34);
  - ucieczka przed graczem w odległości ucieczki albo po alarmie o sile ucieczki;
  - szczek sarny i prychnięcie dzika na początku ucieczki, z alarmem, który słyszą inne zwierzęta (skrzek sójki na
    początku ucieczki zniknął w R7-3b: Java go nie ma, sójka skrzeczy na widok biegnącego gracza, sekcja 32);
  - alarm biegnącego gracza co 10 ticków;
  - pochrząkiwanie dzika i głos sójki według zegara dźwięku otoczenia wanilii;
  - lustro sarny w czasie alarmu;
  - buchtowanie dzika przez `set_block` (ziemia gruboziarnista i zakorzeniona, powietrze nad nią).
- Przełączniki `forest_fauna` i `boar_rooting` w `config/polishforests-common.toml` (`customize`, `fauna_config.rs`)
  zastępują reguły gry. Spawn wymaga też `spawn_mobs`, buchtowanie `mob_griefing`.
- Przybliżenia i braki, z ograniczeń Horizon:
  - wiewiórka (do R7-3c; teraz sekcja 34): ucieczka to pchanie ciała od zagrożenia co tick (skok, gdy stoi); poza
    ucieczką jej ciało chodzi samo jak królik wanilii (sarna i dzik już nie, sekcja 30; sójka już nie, sekcja 32);
  - nie było trybu drzewa wiewiórki (jest od R7-3c, sekcja 34; trasy lotu i ukrywanie żołędzi sójki: sekcja 32);
  - nie ma płynnego przejścia między animacjami ani obrotu głowy (jak w Javie);
  - młode rosną jak wanilii (20 minut), jak w Javie;
  - wiewiórka (do R7-3c; teraz sekcja 34): łup wanilii (królik), bez dźwięku rany i śmierci, bo ciało jest ciche
    (sarna i dzik: sekcja 30; sójka: sekcja 32);
  - przedmiot w ręce gracza nie dociera do ciała wanilii: nie ma dojenia, siodłania, rozmnażania ani oswajania
    (sekcja 29);
  - kolizja bloków w zapytaniach świata to obrys bloku (od R7-3c pytanie o wolne pudło czyta kształt kolizji z gry,
    sekcja 34);
  - każde zwierzę ma własny `JavaRandom`, nie losowanie poziomu;
  - żaby: od R7-3d żaba trawna i spawner żab działają, wariant jest nazwą moba (sekcja 35);
  - zmiana nazwy dociera do gości LAN przez `needs_sync` (sprawdzone w źródłach Horizon, nie w grze).
- Niesprawdzone bez gry: wszystko powyżej działa tylko po kontroli typów (`stage-check-client.sh`) i testach
  `pf-horizon-place`.

## 27. R8b: typ świata *Default + Polish Forests*

- Preset `polishforests:default_polish_forests`, etykieta `generator.polishforests.default_polish_forests` (klucz z
  plików językowych moda Javy, idzie w paczce treści). Trzeci `CustomPreset` w `register_preset.rs`; wywołania w
  `pf-horizon/src/preset.rs` (`overworld_vanilla_forests`, `recognizes_vanilla_forests`).
- Pień overworldu (`pf-horizon-place/src/vanilla_forests.rs`, `overworld_stem`): pień wanilii (noise, ustawienia
  `minecraft:overworld`, multi-noise z presetem `minecraft:overworld`) z kluczem `polishforests:vanilla_forests`.
  - `recognizes` przyjmuje ten klucz (`true` albo bajt 1 po NBT) i pień świata Javy ze źródłem biomów
    `polishforests:vanilla_forests`; `vanilla_generator` zdejmuje klucz albo rozpakowuje źródło Javy.
  - `preset.rs` (`pf-horizon-place`): `Gate::VanillaForests`, `preset_stem` (pień nowego świata dla haka generatora);
    zakres budowy zostaje wanilii (`saved_level_height` → brak).
- Część czysta (`vanilla_forests.rs`, przeniesione z `VanillaForests` i `VanillaForestWorld`, sole bez zmian):
  - tabela zamian (las i las kwiecisty → grąd; lasy brzozowe → las mieszany; ciemny las → buczyna niżowa; tajga →
    bór mieszany; stara tajga sosnowa → bór świeży; stara tajga świerkowa i śnieżna tajga → górska świerczyna; wietrzny
    las → buczyna górska; bagno → ols), lista zostających, flagi gatunków, typy siedliskowe, kody kanoniczne;
  - kody obce (łąka, rzeka, morze, plaża według tagów albo ścieżki), teren otwarty (równiny, łąka, gaj), kody zadrzewień
    śródpolnych i gaju, pole zadrzewień (`vanilla_forests.copses`, 40 bloków, próg 0,55);
  - siedliska chunka (`chunk_habitats`): kody z zadrzewieniami i gajem, wierzchy, woda, maska struktur, O = 0,45,
    P = 0,65, maski `blocked` (nie nasz las, bez gleby, stromo: różnica ≥ 4) i `open_trees` (teren otwarty z glebą,
    nie stromo); wierzchy gleby (`soil_tops`);
  - świat lasu (`VanillaForestWorld`): własne ziarno drzewostanów (`vanilla_forests.stands`), k skali rozgrywki,
    udział lasów gospodarczych 0,85, bez drzewostanów współczesnych i parków, sampler mieszania lasu z kodu biomu
    powierzchni (ćwiartka Y 319, bez zoomu), gleba z soli `vanilla_forests.soil`, bez modrzewia i zawietrznej;
    magazyn siedlisk chunków (do 16384) z temperaturą bazową biomu wanilii każdej kolumny;
  - dekoracja chunka (`decorate`): w chunku z kolumną naszego lasu mieszanie gleby, drzewostan, warstwy, szron i
    śnieg według temperatury bazowej kolumny (reguła wanilii, `freeze::place_columns`) i mrowiska; w chunku tylko z
    terenem otwartym z drzewami sam drzewostan; bez siedlisk sąsiadów chunk zostaje jak jest.
- Maski w istniejących pisarzach (jak w Javie): drzewostan pomija kolumny `blocked`, chyba że to teren otwarty z
  drzewami; `root_ground` daje UNKNOWN dla `blocked && !open_trees`; mieszanie gleby, martwe drewno, rośliny i pętla
  V13 warstw, mrowiska, głazy narzutowe i detale Tatr pomijają kolumny `blocked`. W świecie „Poland” maski są zerowe.
- `Forest` wydzielony za cechą `ForestWorld` (`forest.rs`: `ForestParams`, `Forest::build` z samplerem i parkiem),
  więc `stand.rs` i `soil.rs` obsługują oba typy świata.
- Zamiana lasów w Horizon (`horizon-bundle/polish_forests/vanilla_pipeline.rs`, dołączany przez `pack.py` za
  `pipeline.rs`):
  - `build_vanilla_forests` buduje potok wanilii (`Pipeline::new`, jak konstruktor wanilii) ze źródłem multi-noise
    inline: tabela kwantowana `presets["minecraft:overworld"]` z nazwami zamienionych lasów zmienionymi na
    `polishforests:<biom>` (`swapped_source`; każda liczba dobrana tak, by Horizon skwantował ją z powrotem dokładnie).
    Drzewo klimatu i liście zostają wanilii, a lista możliwych biomów ma kolejność Javy
    (`possibleBiomes().map(swap).distinct()`), więc ziarna cech wanilii są jak w Javie. Mapper biomów dopisałby
    nasze biomy na końcu i zmienił tę kolejność.
  - Bez biomów z paczki świata generator zwraca błąd (brak sensownego świata tego typu).
  - `VanillaForestsPipeline::generate`: chunk wanilii (teren, powierzchnia, jaskinie), potem siedliska z mapy wysokości
    `OCEAN_FLOOR_WG` i `WORLD_SURFACE_WG`, zoomu biomów wanilii przy wierzchu (własne ćwiartki chunka, poza nim źródło),
    bloku wierzchu (`#minecraft:substrate_overworld`, `#minecraft:sand`, żwir, blok śniegu gaju) i maski struktur;
    wierzchy gleby zapisane od razu (jak w Javie na końcu `buildTerrain`). Temperatura bazowa: biom wanilii za
    biomem; dla górskiej świerczyny (0,25 i -0,5) biom źródła sprzed zamiany w tej ćwiartce.
  - `decorate`: dekoracja wanilii, uzupełnienie brakujących siedlisk chunków regionu (chunki z poprzedniej sesji),
    potem nasza dekoracja (`pf-horizon/src/vanilla_forests.rs`, `VanillaDecoration`, przez `feature::in_region`).
  - Reszta (struktury, spawn, lokalizowanie, zapytania biomów, LOD) idzie do potoku wanilii.
- Paczka świata `datapacks/polishforests_vanilla_forests` (`world_pack::install_vanilla_forests`, z `level_shape_head.rs`
  dla tego typu świata, potem `Continue`): pliki paczki „Poland” oraz
  - jaskinie wanilii (`cave`, `cave_extra_underground`, `canyon`) w biomach zastępujących lasy (Java bierze jaskinie
    biomu wanilii sprzed zamiany; wszystkie biomy overworldu mają te same);
  - `minecraft:trees_plains` i `minecraft:trees_grove` z `count 0`: cecha zostaje na swoim miejscu (indeksy i ziarna
    innych cech bez zmian), ale nic nie stawia, jak pominięcie w Javie. `trees_meadow` (pszczele drzewa łąki) zostaje.
- Testy: `vanilla_forests.rs` (odpowiedniki `VanillaForestsTest`: tabela, kody, kody obce, teren otwarty, udział i
  wielkość zadrzewień, stromizna, rampa zasięgów, siedliska z maskami, rozpoznanie pnia, dokładne kwantowanie źródła,
  wierzchy gleby), `tests/vanilla_forests.rs` (dekoracja na płaskim terenie: las zamieniony, teren otwarty, inna
  wanilia, zimny las, brak sąsiadów), paczka i bramka w `world_pack.rs` i `preset.rs`. Złotego zrzutu Javy nie ma
  (tabela jest mała i testy jednostkowe ją pokrywają).
- Przybliżenia:
  - nasze obiekty powstają po całej dekoracji wanilii chunka, w Javie dyspozytory biegną w kroku
    `vegetal_decoration`, a mieszanie gleby na początku dekoracji;
  - szron i śnieg w kolumnach naszego lasu wybiera kolumny według kodu przy wierzchu; reszty pilnuje
    `freeze_top_layer` wanilii z temperaturą biomu siedliska (0,7, alder carr 0,67), która nic nie zamraża;
  - bez `BorderFreeze` (ponownego zamrożenia udekorowanych sąsiadów);
  - siedliska odtworzone w `decorate` dla chunków z poprzedniej sesji czytają wierzchy po dekoracji sąsiadów.
- Komendy, fauna i dźwięk lasu w tym typie świata: sekcja 28 (R8b-2).
- Niesprawdzone bez gry: kolejność `level_shapes` przed wczytaniem paczek świata przy tworzeniu nowego świata (ta
  sama, na której polega paczka „Poland”, sekcja 15) i nadpisanie cech umieszczonych `minecraft:` przez paczkę świata
  w Horizon.

## 28. R8b-2: komendy, fauna i dźwięk lasu w świecie *Default + Polish Forests*

- Bieżący świat (`pipeline.rs`, `commands::World`): `Poland(PolandWorld)` albo `VanillaForests(VanillaForestWorld)`.
  - Rejestrują go oba buildy (`build`, `build_vanilla_forests`).
  - Hak generatora czyści go przy każdym nowym overworldzie, więc świat wanilii otwarty po naszym nie czyta starego.
  - Czytają go komendy, F3, dźwięk lasu i fauna.
- Komendy (`pf-horizon-place/src/commands/vanilla.rs`, odpowiedniki `hereVanilla`, `findVanilla`, `findBiomeVanilla`,
  `VanillaTargets`, `PointClimate`, `HabitatInfo.vanilla`, `FaunaSites`):
  - `here`:
    - biom poziomu pod graczem (`vanilla_here`);
    - temperatura punktu (`vanilla_here_climate`): podstawa z klimatu kolumny chunka (temperatura bazowa biomu wanilii
      sprzed zamiany, z magazynu siedlisk świata), własna biomu siedliska, gdy chunka nie ma w magazynie, albo biomu
      wanilii; poprawka wysokości wanilii; śnieg poniżej 0,15;
    - w biomie siedliska linia siedliska kodu kanonicznego (DGW 0, O = 0,45, P = 0,65, tryb naturalny, drzewa reguły).
  - `find <cel>`: morze, rzeka, plaża po kodzie biomu powierzchni źródła (siatka skali rozgrywki do 150 km);
    `anthill` z planu mrowisk na kodach powierzchni i mapie drzewostanów tego świata; inne cele `vanilla_no_target`.
  - `find biome <id>`: biomy siedlisk tego świata po kodzie powierzchni; inne `vanilla_absent` z listą biomów świata.
  - Inne podkomendy:
    - `find zone`: `vanilla_no_zones`;
    - `find stand`: `vanilla_no_stands`;
    - `elevation` i `highest`: `not_poland` (jak `requireModel` w Javie);
    - `list` działa w każdym świecie.
  - Kolejność jak w Brigadierze: najpierw składnia, potem świat.
  - Y linku teleportu z wysokości bazowej potoku wanilii (`WORLD_SURFACE_WG`, `VanillaForestWorld::set_base_height`).
  - Biom poziomu podaje pomocnik `command_perform.rs` (zoom biomów wanilii, nazwa i temperatura bazowa z tabeli biomów
    świata).
- F3: jak w Javie bez linii. `HabitatInfo.of` w Javie czyta tylko `PolandChunkGenerator`, więc `habitat_line` zwraca
  `None` także w tym typie świata.
- Fauna (`fauna/habitat.rs`, `HabitatModel`):
  - Model siedlisk:
    - świat „Poland”: biom z planu (kod klasyfikatora), siedliska chunka z modelu;
    - „Default + Polish Forests”: biom poziomu `polishforests:<siedlisko>` (`fauna_tick.rs` czyta go z chunka przez
      zoom biomów) i siedliska chunka z magazynu `VanillaForestWorld` (chunk wygenerowany w tej sesji).
  - `column_weights` pomija kolumny `blocked` jak `FaunaHabitat.columnWeights` (kolumny obce, bez gleby, strome); w
    świecie „Poland” maski są zerowe, więc nic się tam nie zmienia.
- Dźwięk lasu: siedlisko pnia z biomu poziomu (`FaunaHabitat.of(level.getBiome(trunk))`), siedlisko powierzchni
  gracza z biomu na wysokości `MOTION_BLOCKING_NO_LEAVES`. W świecie „Poland” bez zmian.
- Przejęcie sójki (FA6), w obu typach świata:
  - `jay_near`: żywa sójka moda z ostatniego ticku fauny w promieniu 48 bloków w poziomie (64 w górę i w dół).
  - `jay_answers` (`FaunaLive::answer_ambience`, jak `JayMind.answerAmbience`): skrzek wylosowany przez dźwięk lasu
    dostaje najbliższa sójka, która może skrzeczeć (po czasie odnowienia 200–400 ticków, nie w nocnym odpoczynku).
    - Skrzeczy w następnym ticku fauny: dźwięk przy oczach, alarm `JAY_BIRD` o promieniu 32, potem 60 ticków czujności
      (od R7-3b robi to `JayMind.screech`, sekcja 32).
    - Odpowiedź `true` także wtedy, gdy któraś sójka skrzeczała w ostatnich 200 tickach albo wszystkie odpoczywają;
      `false` bez sójki (wtedy dźwięk lasu skrzeczy sam).
  - Skrzek ucieczki sójki też liczył się do odnowienia (bez losowania); od R7-3b takiego skrzeku nie ma, a do
    odnowienia liczy się skrzek na widok biegnącego gracza (sekcja 32).
  - Kanał: moduł `ambience` woła `fauna::jay_near`, `fauna::answer_ambience` i `fauna::hear` z ziarnem świata;
    `FaunaLive` pamięta pozycje ciał z ostatniego ticku.
  - Alarm skrzeku samego dźwięku lasu (`ForestAlarm.Kind.JAY`, promień 32) dociera teraz do zwierząt moda w
    następnym ticku fauny (wcześniej był tylko dźwięk).
- Spis `/polishforests fauna`:
  - mob z nazwą `polishforests:<gatunek>|...` liczy się jako `entity.polishforests.<gatunek>`
    (`report::animal_snapshot`);
  - stan: ruch powyżej 1e-4 w poziomie (ucieczka, gdy ucieczka z ostatniego ticku fauny trwa), sójka poza ziemią leci,
    inaczej akcja z nazwy;
  - wygląd: młode, sierść, poroże, płeć, odmiana (`body::looks`);
  - każde zwierzę jest swoją grupą (port nie ma stad);
  - linia „spawn wyłączony” według `forest_fauna` i `spawn_mobs` z ostatniego ticku;
  - nazwę, prędkość i wiek pomocnik bierze z `game.mobs` (`NativeMob` nie ma nazwy).
- Testy (`pf-horizon-place`):
  - `commands::vanilla`: `find biome`, `vanilla_absent`, cele, strefy, drzewostany, `elevation`, `here` z klimatem
    punktu;
  - `fauna::live`: przejęcie skrzeku przez najbliższą sójkę, odnowienie, alarm do sarny, czujność sójki, alarm dźwięku
    lasu, spawn z zachowanych siedlisk chunków z kolumnami `blocked`;
  - `fauna::report`: spis ciała moda.
- Przybliżenia i ograniczenia Horizon:
  - Horizon nie ma załączników chunków. Klimat kolumny i siedliska chunka są tylko dla chunków wygenerowanych w tej
    sesji (magazyn do 16384 chunków). W chunku z poprzedniej sesji `here` podaje źródło `own`, a spawn przy generacji
    go nie dotyczy.
  - Stan sójki w spisie był bez siedzenia na gałęzi i ukrywania żołędzi; od R7-3b ma oba (sekcja 32).
- Niesprawdzone bez gry: wszystko powyżej działa tylko po testach `pf-horizon-place` i kontroli typów
  (`stage-check.sh`, `stage-check-client.sh`).

## 29. Przegląd kleju gry ze źródłami Horizon (2026-12-22)

Trzy przeglądy kodu po stronie gry (generacja; bloki, pory roku i komendy; fauna i dźwięk lasu) porównały pomocniki
ze źródłami Horizon 62e533e. Poniżej to, co znalazły, i co zmieniono. Wszystko bez gry.

- **Generacja.**
  - **Dekoracja nie zapisywała bloków.** `TerrainRegion` sam odrzuca każdy zapis. `feature::in_region` owija teraz
    region w `TerrainFeatureAccess`, jak dekoracja Horizon. Test `tests/region_write.rs` zapisuje blok w chunku
    środkowym i w sąsiednim.
  - **Daleki teren był terenem wanilii.** Wątki dalekiej dekoracji (`vanillagen/lod.rs`) budują generator drugi raz,
    bez zapisanego `stem`. Hak brał wtedy potok wanilii i wyłączał świat komend, fauny i dźwięku lasu.
    - `pipeline.rs`, moduł `built`: pamięta dane, ziarno, `stem` i świat ostatniej budowy z pliku świata.
    - Budowa bez `stem` dla tych samych danych i ziarna bierze zapamiętany `stem` i ten sam `PolandWorld`.
    - Tylko budowa pierwotna rejestruje świat komend i go wyłącza.
  - **Kolejność odcinków** dalekiej próbki (`surface_sample`): od góry (woda, wierzch, skała).
  - **Wysokości struktur.** Starty, referencje, `/locate`, `/place` i zapisane starty pytają teraz `PolandQueries`:
    - `base_height`, `base_column`, `base_columns` i `noise_column` odpowiadają z naszego terenu
      (`PolandTerrain::column_tops`, Java `getBaseHeight` i `getBaseColumn`);
    - biomy i reszta idą do zapytań potoku wanilii;
    - przybliżenie: bez jaskiń kolumny (Java obniża wierzch nad otwartą jaskinią).
  - **Re-Create.** `WorldPreset::of_generator` kończył na `settings: "minecraft:overworld"` i dawał *Default*.
    Wstrzyknięcie `preset_of` (`preset_of_generator.rs`) pyta najpierw nasze rozpoznawanie.
  - **Wioski w trybie współczesnym** (Java `structureBiomes`, `canStart`, `findNearestMapStructure`):
    - przy `agriculture` wioski (`#minecraft:village`) tracą z biomów startu lasy moda (`polishforests:forests`), więc
      generacja, `/locate` i `/place` czytają jedną regułę;
    - `/locate` pomija struktury, które w tym świecie nie mogą powstać (wioska tajgowa w trybie współczesnym,
      starożytne miasto bez jaskiń), zamiast przeszukiwać cały promień;
    - testy: lista lasów równa tagowi z datagenu, wioska tajgowa nie ma biomu startu.
  - **Serwer dedykowany.** Serwer nie ma klatek, a `level-type` czyta przed pierwszym tickiem. Wstrzyknięcie
    `preset_dedicated` rejestruje typy świata w `dedicated::write_world_gen`, więc
    `level-type=polishforests:poland` w `server.properties` działa.
- **Bloki, pory roku, komendy.**
  - **Poziom uprawnień.** Horizon sprawdza poziom dla korzenia komendy (najniższy z jej użyć). `commands::perform` i
    `commands::fauna` sprawdzają teraz poziom każdej podkomendy same.
  - **Opadanie liści** bez efektów łamania: `LevelEvent::DropResources` i ciche usunięcie, jak rozpad liści Horizon.
  - **Mączka kostna** na roślinie moda, która jej nie przyjmuje, daje odmowę zamiast przejść do zachowania wanilii
    (wcześniej powielała zioła).
  - **Pory roku:** odświeżenie kolorów tylko w grze z oknem, nie co tick serwera.
  - **Jagody:** kucanie z przedmiotem w ręce nie zbiera; zbiór macha ręką.
  - **Sadzonka:** flagi zapisu jak w Javie (usunięcie 818, drzewo 19, etap 4, powrót 260) przez
    `ObjectWorld::write_flags`.
  - Zostaje: odrzucone użycie siekiery macha ręką (hak nie ma na to wyniku).
- **Fauna.**
  - **Plakietka.** Hak `render_name_tag` działa tylko z załadowanym modem cech (`[api]`), więc nazwa-znacznik była
    widoczna pod celownikiem. Wstrzyknięcie `fauna_name_tags` (cancellable HEAD na `names::Game::name_tags`) woła ciało
    raz samo i usuwa plakietki naszych nazw.
  - **Lot sójki.** Pchnięcie co tick sumowało się w powietrzu (opór 0,91) do pięciokrotnej prędkości, a wznoszenie nie
    miało końca. Teraz: w powietrzu pchnięcie 0,03 do prędkości 0,33; wznoszenie do 6 bloków nad gruntem, wyżej tylko
    podtrzymanie wysokości.
  - **Zwrot ciała.** Pchnięte ciało dostaje kierunek pchnięcia (`yaw`, tułów, głowa) i traci ścieżkę wanilii.
  - **Niewidzialność i zbroja** gracza zmniejszają odległość ucieczki (`effects` i `armor` gościa huba).
  - **Ciało wanilii.** Wstrzyknięcie `fauna_interact` (hak `interact_entity`) przejmuje kliknięcie z przedmiotem w
    ręce na naszym zwierzęciu. Przepuszcza pustą rękę, smycz i plakietkę.
  - **`/tick freeze`:** tick fauny czeka, aż czas gry ruszy.
- **Sprawdzone jako poprawne:** zakres wysokości świata, kolejność kształtu poziomu, format paczki danych, strony
  haków, NBT przywołania, synchronizacja zmiany nazwy, półbajty światła, zasięgi dźwięków, cykl życia konfiguracji.
- Niesprawdzone bez gry: wszystko powyżej działa tylko po testach `pf-horizon-place`, teście `region_write` i
  kontroli typów (`stage-check.sh`, `stage-check-client.sh`).

## 30. R7-3a: sarna i dzik chodzą własnym umysłem

Do R7-2 sarna i dzik były krową i świnią wanilii, które mod tylko popychał. Teraz ich ciałem rządzi umysł moda, a ciało
chodzi po ścieżkach nawigacji Horizon. Wiewiórka zostaje jak w sekcji 26, sójka dostała własny umysł w R7-3b
(sekcja 32).

- **Ciało jest moda** (`fauna_tick.rs`, `own_body`; co tick, dla każdej sarny i każdego dzika):
  - Cele wanilii (panika, rozmnażanie, pójście za jedzeniem, za rodzicem, spacer, patrzenie na gracza i dookoła) są
    zdejmowane, gdy tylko są. Wracają po każdym wczytaniu moba z zapisu, więc sprawdzenie jest co tick.
  - Zostaje jeden cel: `Float` (Java: `FloatToSurfaceOfFluid`). Ścieżka celu wanilii jest zatrzymana raz.
  - Kara ścieżki przez wodę to −1 (Java: `setPathfindingMalus(WATER, -1)`).
  - Atrybuty Javy przez `finalize::set_base`: sarna zdrowie 10, prędkość 0,25, zasięg 40; dzik 20, 0,25, 30.
    Horizon zapisuje je w NBT moba. Nowe ciało (z pełnym zdrowiem) dostaje zdrowie gatunku.
  - Łup: `DeathLootTable` = `polishforests:entities/<gatunek>`. Takiej tabeli nie ma, więc wypada tylko
    doświadczenie. Java też nie ma tabel łupu zwierząt.
  - Dźwięk rany i śmierci: `minecraft:entity.generic.hurt` i `minecraft:entity.generic.death` grane przez umysł, bo
    ciało jest ciche. Java nie nadpisuje tych dźwięków.
  - Rozmnażania nie ma (Java: `isFood` fałsz, bez potomstwa); przedmiot z ręki gracza i tak nie dociera do ciała
    (sekcja 29).
- **Komendy i migawka** (`fauna/live.rs`; dla kolejnych etapów to części wspólne):
  - `Command::Walk { id, to, speed, reach }`: ścieżka do miejsca z mnożnikiem prędkości (Java `WalkTarget`). Kilka
    miejsc: pierwsze, do którego ścieżka dochodzi, inaczej pierwsze z jakąkolwiek ścieżką. Bez ścieżki ciało
    zostaje przy tym, co ma.
  - `Stop`, `Look { at }`, `Jump`, `SetAge { age }`. `Jump` czeka na wiewiórkę, sarna i dzik go nie wysyłają.
  - `Push` zostaje dla wiewiórki (do R7-3b także dla sójki). Umysł sarny i dzika nie pcha ciała.
  - `Body` niesie teraz: czy żyje, `NoAI`, wiek ciała w tickach, `yaw`, czy jest w wodzie, czy płonie, czy ścieżka
    trwa, czy wiek jest zablokowany, ostatni cios (`Hurt`: wiek ciała przy ciosie, skąd, czy wywołuje panikę).
  - `fauna_tick.rs` stosuje komendy ruchu po kolei: wyjmuje moby z gry (`std::mem::take`), buduje jeden
    `mob_world_base` na tick i woła `create_path_to`, `nav_move_to_path`, `nav_stop`, `look_at`,
    `finalize::set_age`.
- **Umysł** (`think_ground`): zachowania mózgu Javy w jej kolejności; cel marszu ustawiony jako ostatni wygrywa.
  Umysł zwierzęcia z `NoAI` albo poza zasięgiem tickowania bytów czeka, bo jego ciało też stoi.
  1. `LeaveWater`: zwierzę w wodzie, które nie ucieka, idzie na najbliższy suchy blok; szuka co 41 ticków.
  2. `Panic` (SmartBrainLib) po ciosie z `#minecraft:panic_causes` w ostatnich 40 tickach:
     - cel z `flee::panic_target`: woda w pobliżu, gdy płonie; miejsce od źródła ciosu; inaczej losowe miejsce;
     - prędkość 2,4 (sarna) i 2,2 (dzik), 100–119 ticków, nowy cel po dojściu;
     - panika zaczyna ucieczkę (szczek, prychnięcie, alarm).
  3. `WarnCharge` (dzik): niżej.
  4. `FollowHerd` (dzik): niżej.
  5. `FleeFromPlayers`:
     - start i koniec jak w R7-2 (`flee_start`, `flee_keep_running`, najwyżej 200 ticków, koniec 16 bloków za
       odległością ucieczki);
     - cel odcinka z `flee::leg_targets` (Java `legTarget`): do trzech miejsc `LandRandomPos.getPosAway(16, 7)`,
       inaczej jedno `DefaultRandomPos.getPosAway`;
     - nowy cel co 20 ticków wieku ciała albo gdy ścieżka się skończyła (`flee::reaim`);
     - prędkość 2,4 (sarna) i 2,3 (dzik); koniec ucieczki nie zatrzymuje ścieżki (jak w Javie).
  6. Bezczynność: `Idle` (czujność, akcja `ALERT`, 30–69 ticków), gdy gracz jest blisko albo po alarmie; inaczej
     `DailyRoutine`.
- **Rytm doby** (`routine.rs`, wcześniej tylko z testami):
  - odcinek żeru, odpoczynku albo ruchu z harmonogramu gatunku; członek grupy bierze odcinek przywódcy;
  - żer na miejscu albo kilka kroków dalej; ruch w areale domowym (dom to miejsce pierwszego ticku umysłu);
  - odpoczynek przywódcy i samotnika w najlepszej gęstwinie w 16 blokach (`Thicket`), członka przy przywódcy;
  - po dojściu albo po 300 tickach marszu zwierzę przyjmuje akcję odcinka (`EAT`, `REST`, u dzika `ROOT` i
    `WALLOW`); marsz z zasięgiem 1.
- **Stada** (`herd.rs`):
  - co 100 ticków na zwierzę (`rhythm::calendar_due`) `update_herd`: łączenie grup w zasięgu pory roku, górna
    wielkość grupy, młode przy matce, oddanie przewodnictwa losze o wyższej randze;
  - grupy tworzą się od nowa po wczytaniu świata, bo umysły nie są zapisywane;
  - dzik: członek wraca do przywódcy dalej niż 16 bloków (prędkość 1,1, do 6 bloków) i patrzy na niego;
  - dzik: gdy przywódca ucieka, wataha biegnie gęsiego (`form_file`: starsze lochy z przodu, młode z tyłu; prędkość
    2,3, do 2 bloków od poprzednika) i liczy się jako uciekająca;
  - sarna nie ma `FollowHerd` (jak w Javie): grupa trzyma się przez rytm doby, każda sarna ucieka sama.
- **Dzik:**
  - ranga (`Seniority`) jest zapisana w cechach nazwy; dzik sprzed tej zmiany ma rangę 0;
  - babranie się: w lasach wilgotnych odpoczynek z szansą 0,4 prowadzi do miejsca przy wodzie; akcja `WALLOW`, a z
    szansą 0,25 blok pod dzikiem zmienia się w `minecraft:mud` (`SetBlock`, roślina nad nim znika);
  - locha z młodymi w pobliżu, od wczesnej wiosny do wczesnego lata (`holds_ground`), dopuszcza gracza na 10
    bloków; potem `WarnCharge`: prychnięcie, bieg do gracza z prędkością 2,2, zatrzymanie 2,5–3 bloki przed nim,
    25 ticków czujnego stania z patrzeniem na gracza, potem zwykła ucieczka; bez obrażeń;
  - młode nie ucieka, dopóki matka trzyma miejsce albo ostrzega (`mother_holds`);
  - `youngNear` liczone co 20 ticków wieku ciała; buchtowanie jak w R7-2.
- **Kalendarz** (co 100 ticków): młode poza sezonem młodych dorasta od razu (`SetAge 0`), chyba że wiek jest
  zablokowany. Poza tym młode rosną jak wanilii, jak w Javie.
- **Spis** (`/polishforests fauna`): grupa zwierzęcia to jego przywódca z umysłu (`FaunaLive::mind_facts`); zwierzę,
  które idzie po ścieżce, liczy się jako w ruchu.
- **Różnice wobec Javy:**
  - Ścieżka. Java prowadzi ścieżkę do samego celu i przerywa marsz w zasięgu celu. Tu ścieżka kończy się w zasięgu
    (`create_path_to(…, reach)`).
  - Gdy cel jest nieosiągalny, `MoveToWalkTarget` Javy próbuje ścieżki w jego stronę. Tu ciało zostaje bez nowej
    ścieżki.
  - `ForestGroundNavigation` (węzły na liściach zamknięte), `stepOffLeaves` i `jumpFromGround` nie są przeniesione:
    oceniacz ścieżek Horizon nie ma przełącznika dla węzła na liściach. Zwierzę może wejść na niski krzew.
  - Wygładzanie ścieżki SmartBrainLib: nie ma.
  - Przywódca i matka to numer moba, nie UUID. Kolejność numerów zastępuje kolejność UUID (kto odchodzi z za dużej
    grupy, kto prowadzi przy równych grupach).
  - Losowania. Każdy umysł ma własny `JavaRandom`; `leg_targets` losuje trzy miejsca naraz; kierunek od zagrożenia
    liczy dokładny `atan2`, nie tablica Javy.
  - Zachowanie widzi stan innych zwierząt (ucieczka, odcinek, trzymanie miejsca) z poprzedniego ticku.
  - `walk_value` (wybór lepszego miejsca) nie ściemnia światła nocą; `has_malus` nie zna ognia ani kaktusa obok.
  - Dzik wczytany ze świata zna porę roku od razu (Java: od pierwszego ticku kalendarza).
  - Dźwięk rany i śmierci gra umysł w ticku po zdarzeniu, nie ciało w jego chwili.
- **Założenia o Horizon bez śladu w grze:**
  - martwe ciało jest widziane dokładnie raz z `death_time == 1` na haku `level_tick_post`;
  - mob poza zasięgiem tickowania bytów zachowuje ścieżkę nietkniętą;
  - `Path.reached` znaczy to samo co `Path.canReach()` wanilii;
  - trzy próby `create_path_to` z rzędu (miejsca jednego odcinka ucieczki) nie psują stanu nawigacji poza
    `target_pos`, które pomocnik ustawia na cel wybranej ścieżki;
  - `native_play_sound` z dźwiękiem wanilii dociera do gości LAN;
  - zdjęcie celów w trakcie ich działania (bez `stop`) nie zostawia stanu poza `panicking` i ścieżką.
- Niesprawdzone bez gry: wszystko powyżej działa tylko po testach `pf-horizon-place` (ucieczka ścieżką, panika, rytm
  doby, gęstwina, wyjście z wody, wataha i jej szyk, grupa saren, babranie, szarża, dorastanie poza sezonem,
  czekanie poza zasięgiem tickowania) i po
  kontroli typów (`stage-check.sh`, `stage-check-client.sh`).

## 31. Drugi przegląd kleju gry i jaja spawnu (2026-12-22)

Kolejny przegląd (commity `cb024ccd` i `32a0fca4` ze źródłami Horizon 62e533e) znalazł siedem rzeczy. Sześć
poprawiono, jedna zostaje jako granica. Wszystko bez gry.

- **Stan moda przechodził do następnego świata.** Hak generatora widzi tylko overworld budowany przez
  `for_world_with_settings`. Świat płaski i debug go omijają, więc po wyjściu ze świata „Poland" i wejściu do
  płaskiego fauna, dźwięk lasu, linia F3 i komendy czytały dalej stary świat.
  - Nowy pomocnik `world_close.rs` (hak `level_unload`, strona serwera) woła `commands::close_world(seed)`, gdy
    zamyka się overworld: zapomina świat i zapamiętaną budowę (`built::forget_seed`), jeśli mają to ziarno.
  - Haka `server_about_to_start` nie użyto: generator buduje się równolegle z nim (`integrated_open` czeka na
    `join_world_rest`), więc czyszczenie tam mogłoby skasować świeżo zbudowany świat.
  - `fauna::tick` dodatkowo porównuje ziarno świata z ziarnem poziomu.
- **Serwer dedykowany tworzył świat z ustawień domyślnych.** `write_world_gen` działa przed wczytaniem konfiguracji
  Common (`native_configs_server_start`). `register_preset.rs` czyta teraz `config/polishforests-common.toml` sam,
  gdy gra jeszcze go nie wczytała (`preset::new_world_options_known`, `Game::native_config_dir`). Brak pliku to
  ustawienia domyślne, błędny plik to błąd tworzenia świata, jak w oknie.
- **Daleki teren psuł siedliska bliskich chunków.**
  - Wątki dalekiego terenu budują generator zawsze ze strukturami. W świecie bez struktur nadpisywały końcowe
    siedliska chunku maską wsi, której nie ma. Powtórna budowa bierze teraz wybór świata (`built` pamięta
    `with_structures`), więc daleki teren pokazuje to samo co bliski.
  - Końcowe siedliska dalekich chunków mają własny magazyn (`PolandWorld::far_finals`, `keep_final_habitats(…,
    far)`), żeby tysiące dalekich chunków nie wypychały bliskich przed ich dekoracją i przed odczytem fauny.
- **`/place jigsaw` stawiał elementy na wysokości wanilii.** `PolandPipeline::jigsaw_pieces` powtarza teraz ciało
  `Pipeline::jigsaw_pieces` z `PolandQueries` (wysokości naszego terenu), jak wcześniej `structure_start`.
- **Kliknięcie zwierzęcia machało ręką przy każdym przedmiocie.** Przejęcie kliknięcia kończy stronę serwera, ale okno
  i tak używa przedmiotu (`UseItem` po `Interact`). `fauna_interact.rs` przejmuje teraz tylko przedmioty, na które
  reaguje ciało wanilii: jego pokarm (`kind.food`), wiadro, siodło, złoty mniszek, ciastko, nasiona papugi i jajo
  spawnu ciała. Reszta przechodzi bez machnięcia, jak `PASS` w Javie.
- **Błąd składni komendy przed sprawdzeniem uprawnień.** Gracz bez uprawnień dostaje teraz „nieznaną komendę" także
  dla błędnie wpisanej komendy operatora. Błędy `list` i `here` widzi każdy.
- **Granica: Re-Create nie kopiuje ustawień świata.** Horizon bierze z zapisanego świata tylko typ świata, a nowy
  świat tworzy z typu i bieżącej konfiguracji (`WorldOptions::of_world`, `custom_presets::generate`). Świat odtworzony
  ma więc to samo ziarno, ale skalę i opcje z pliku konfiguracji, nie ze starego świata. Java kopiuje ustawienia.
  Obejście: ustawić w `config/polishforests-common.toml` opcje starego świata przed Re-Create.
- **Sprawdzone i bez zmian:** zapytania o wysokość (`PolandQueries`, `column_tops`), reguła wsi i `locate`,
  rozpoznawanie powtórnej budowy, ukrywanie tabliczek, kolejność rejestracji typów świata, strażnik czasu gry w
  `fauna_tick`, flagi zapisu sadzonek, zapis dekoracji przez `TerrainFeatureAccess`.

**Jaja spawnu.** Mod treści deklaruje cztery jaja jako zwykłe przedmioty (szablon `paper`, `01-mod-tresci.md`).
Ich użycie robi mod natywny:

- Pomocnik `fauna_egg.rs` (hak `use_item_on`). Miejsce jak w `SpawnEggItem.useOn`: kliknięty blok, gdy nie ma kształtu
  kolizji, inaczej blok przy klikniętej ścianie. `fauna::egg` odkłada prośbę, a `FaunaLive::tick` w następnym ticku
  przywołuje ciało z etykietą gatunku (`egg_traits`: losowania `finalizeSpawn` bez roli w grupie; obrót losowy).
- Zwierzę z jaja jest dorosłe i nie znika (litera `g` w cechach, jak zwierzęta z generacji; znikają tylko wędrowcy
  spawnera fauny). Przełącznik `forest_fauna` i reguła `spawn_mobs` go nie blokują.
- Jajo zużywa się poza trybem kreatywnym i liczy się do statystyki użycia.
- Kliknięcie jest przejmowane zawsze. Horizon traktuje każdy przedmiot `..._spawn_egg` jak jajo i szukałby typu bytu
  o nazwie jaja, a na spawnerze wpisałby tę nazwę do niego.
- Granice: jajo działa tylko w overworldzie świata moda (tylko tam działają umysły zwierząt; gdzie indziej jajo nic
  nie robi i się nie zużywa). Nie ma jaja na spawnerze, na wodzie, z dozownika ani młodego z jaja użytego na
  dorosłym zwierzęciu. Bez modu natywnego jajo nic nie robi, poza spawnerem, do którego Horizon wpisze nieznany typ.
- Test: `a_spawn_egg_gives_a_grown_animal_that_stays`.

## 32. R7-3b: sójka lata własnym umysłem

Do R7-3a sójka była papugą wanilii, którą mod w ucieczce pchał w górę i w bok. Teraz jej ciałem rządzi `JayMind`
Javy, a lot jest lotem Javy (`JayFlight`): trasa z prostych odcinków pod koronami, od miejsca do miejsca. Wiewiórka
zostaje jak w sekcji 26.

- **Jak ciało leci** (wybór drogi):
  - Java nie używa nawigacji lotu wanilii. Sójka ma zwykłą nawigację naziemną (skoki po ziemi), a w locie `JayFlight`
    co tick ustawia prędkość prosto na następny punkt trasy. `travel` Javy w locie robi tylko
    `move(deltaMovement)`: bez grawitacji, bez oporu.
  - Port robi to samo: umysł co tick wysyła `Command::Fly { velocity, yaw }`, a pomocnik wpisuje tę prędkość w moba.
    Nawigacja lotu i sterowanie lotem papugi nie są używane wcale.
  - Ślad w Horizon (62e533e): hak `level_tick_post` biegnie po tickach mobów. W następnym ticku `ai::tick` woła
    `travel`, a `travel_in_air` przesuwa ciało o `m.velocity` z kolizjami (`do_move`) i dopiero potem zmienia
    prędkość (grawitacja, opór 0,91, u papugi `calculate_flapping`). Tę zmienioną prędkość zastępuje następne `Fly`.
    Ciało przesuwa się więc dokładnie o prędkość sterowania, jak w Javie.
  - Kolejność jak w Javie: `PolishAnimal.tick` to najpierw tick ciała, potem `flight.tick()` i `mind.tick()`.
    Prędkość ustawiona po ticku N przesuwa ciało w ticku N+1.
- **Ciało jest moda** (`fauna_tick.rs`, `own_jay`; co tick, dla każdej sójki):
  - Cele papugi są zdejmowane, gdy tylko są: `TamePanic`, `LookAtPlayer`, `SitWhenOrdered`, `FollowOwner`,
    `ParrotWander`, `LandOnOwnersShoulder`, `FollowMobGoal`. Zostaje `Float` (Java: `FloatToSurfaceOfFluid`).
  - Nawigacja i sterowanie ruchem są przełączane na naziemne (`NavKind::Ground`, `MoveKind::Ground`), grawitacja
    włączona. Sterowanie lotem papugi wyłączałoby grawitację na czas ścieżki.
  - Pudło ciała to pudło sójki: 0,4 × 0,3, oczy na 0,25 (papuga: 0,5 × 0,9). Horizon czyta wymiary z typu moba przy
    każdym użyciu, więc sójka dostaje własną kopię typu papugi ze zmienionymi wymiarami (jedna kopia dla wszystkich
    sójek). Trasy i miejsca siadania są liczone dla tego pudła.
  - Atrybuty Javy (`EurasianJay.createAttributes`): zdrowie 5, prędkość 0,22, zasięg 24, prędkość lotu 0,30.
    Kara ścieżki przez wodę −1. Łup: `polishforests:entities/eurasian_jay` (nie ma takiej tabeli, więc bez piór).
  - Zachowania papugi, których sójka nie może uruchomić:
    - siadanie na ramieniu: robi je cel `LandOnOwnersShoulder` (`mobs/tame.rs`), którego już nie ma;
    - siadanie na rozkaz i chodzenie za właścicielem: wymagają oswojenia, a nasiona i ciastko nie docierają do ciała
      (`fauna_interact.rs`);
    - naśladowanie głosów: `parrot::imitate_nearby_mobs` wychodzi od razu dla cichego moba, a ciało jest ciche;
    - taniec przy szafie grającej: `game/jukebox.rs` ustawia `party_jukebox` papugom w 3 blokach, ale to tylko poza
      modelu wanilii, którego nie rysujemy.
  - Ciało przywołane w tym ticku jest przejmowane od razu po przywołaniu (także sarna i dzik), nie dopiero po
    pierwszym własnym ticku: `native_summon` dopisuje moba do listy gry od razu.
- **Komendy i migawka** (`fauna/live.rs`; części wspólne dla wiewiórki w R7-3c):
  - `Command::Fly { id, velocity, yaw }`: prędkość moba staje się `velocity` (ustawiana, nie dodawana), ścieżka
    jest porzucana, a z `yaw` ciało i głowa obracają się w tę stronę. Wysyłana co tick, dopóki trwa lot. Bez
    następnej ciało spada tak, jak pozwala gra.
  - `Command::Place { id, at }`: ciało w miejscu `at`, prędkość zero. Poprzednia pozycja zostaje, więc klient rysuje
    ostatni krok lotu, a nie skok.
  - `Push` zostaje tylko dla wiewiórki (do R7-3c; potem nie wysyła go żaden umysł, sekcja 34).
  - `FaunaWorld::sight_clear(from, to)`: linia wzroku. W grze to `MobWorld::line_of_sight` Horizon (promień po
    kształtach kolizji, do 128 bloków), w testach próbkowanie co 0,2 bloku.
  - `MindFacts.jay` (`JayFacts`): czy leci trasą, czy niesie żołądź, czy siedzi na gałęzi; czyta to spis.
- **Lot** (`fauna/jay_flight.rs`, port `JayFlight`; stałe i losowania Javy w jej kolejności):
  - Plan: najpierw prosty odcinek. Gdy się nie mieści: punkt odlotu z gałęzi (1,25 bloku w bok, 0,3 w górę),
    punkt podejścia do celu, a między nimi do 8 losowych punktów na wysokości przelotowej w połowie drogi.
  - Odcinek się mieści, gdy pudło sójki jest wolne co 0,25 bloku i najwyżej dziesiąta część punktów leży nad
    sufitem koron. Sójka lata pod koronami: na otwartym polu trasy nie ma.
  - Lot: prędkość zmienia się najwyżej o 0,05 na tick, do 0,30 (przelot) albo 0,42 (ucieczka); obrót najwyżej 30°
    na tick; punkt zaliczony z 0,15 bloku.
  - Lądowanie: ciało stawiane 0,01 bloku nad miejscem, prędkość zero, umysł dostaje `landed`.
  - Lot bez postępu przez 30 ticków (albo dłuższy niż 400 ticków i bez postępu) kończy się w miejscu; ciało spada.
- **Umysł** (`think_jay`, `JayMind` co 10 ticków na sójkę):
  - Ucieczka: gracz w odległości ucieczki (6 bloków skradający się, 11 idący, 16 biegnący), alarm o sile ucieczki
    albo cios. Leci z prędkością 0,42 na gałąź 10–22 bloki dalej po drugiej stronie niż zagrożenie, inaczej na
    ziemię tam. Po lądowaniu stoi czujnie 60 ticków. Bez trasy stoi czujnie w miejscu.
  - Rytm doby (harmonogram sójki): odpoczynek na gałęzi; żer na gałęzi albo na ziemi; ruch, czyli przelot na gałąź
    8–24 bloki dalej. Poza arealem domowym (48 bloków od miejsca pierwszego ticku) wybiera gałęzie w stronę domu.
  - Żer na ziemi: skoki po 2–5 bloków. To ścieżki nawigacji Horizon (`Command::Walk`, prędkość 1,0, do samego
    miejsca), z postojami na jedzenie.
  - Żołędzie: od września do listopada w lasach z dębem (grąd, las mieszany, bór mieszany, łęg wiązowo-jesionowy)
    część żerów to chowanie żołędzia. Sójka zlatuje na ziemię, podnosi żołądź (40 ticków), leci z nim w dziobie
    8–24 bloki i wciska go w ziemię (60 ticków). Bloki się nie zmieniają, jak w Javie; umysł tylko liczy schowki.
    Żołądź w dziobie to kość `food_acorn` modelu, widoczna, gdy pole ukrytych kości w nazwie jest puste.
  - Skrzek: sójka, która widzi biegnącego gracza w 24 blokach (linia wzroku od oczu do oczu), skrzeczy (głośność
    3,0) i podnosi alarm `JAY_BIRD` (promień 32). Potem 200–400 ticków przerwy. Na nocnym odpoczynku milczy.
    Alarm biegnącego gracza sójki nie płoszy (jak w Javie). Na początku ucieczki sójka już nie skrzeczy: Java nie ma
    takiego skrzeku, był tylko w porcie R7-2.
  - Skrzek od dźwięku lasu (sekcja 28) robi teraz `JayMind.screech` wybranej sójki w jej następnym ticku.
  - W wodzie: `LeaveWater` prowadzi ją ścieżką na brzeg (prędkość 1,4, co 41 ticków), a umysł próbuje odlecieć na
    gałąź.
  - Cios: dźwięk rany wanilii z głośnością sójki (1,6) i ucieczka od miejsca ciosu przez 60 ticków. Śmierć: dźwięk
    śmierci wanilii, też 1,6. Java nie ma własnych dźwięków rany i śmierci sójki.
  - Sójka z `NoAI` albo poza zasięgiem tickowania bytów czeka, jak sarna i dzik.
- **Rysowanie** (`fauna_draw.rs`, `body::animation`): w powietrzu `move.fly`; `move.glide`, gdy ciało w ostatnim
  ticku opadało stromiej niż 1 na 4 i szybciej niż 0,18 bloku na tick. To reguła `JayFlight.tick`, liczona u klienta
  z ruchu ciała (pozycja minus poprzednia pozycja). Na ziemi `move.hop` w ruchu, inaczej animacja akcji.
- **Spis** (`/polishforests fauna`): stan sójki z umysłu, jak `EurasianJay.state`: lot i ucieczka w locie tylko
  na trasie, chowanie żołędzia, siedzenie na gałęzi.
- **Różnice wobec Javy:**
  - Kolizje w planie trasy liczą bloki, nie kształty: cienki pień albo gałąź moda zajmuje w planie cały blok
    (`World::box_blocked`, jak w R7-3a). Sójka omija je szerzej niż w Javie i rzadziej znajduje trasę w gęstych
    koronach. Sam ruch ciała używa prawdziwych kolizji gry. (Zniesione w R7-3c: `box_blocked` czyta kształt kolizji
    z gry, sekcja 34.)
  - Sójka, której lot skończył się w powietrzu (albo wczytana w locie), opada wolniej niż w Javie: ciało papugi
    hamuje spadanie (`calculate_flapping`, prędkość pionowa × 0,6 co tick). Rysowana jest wtedy w locie, w Javie
    w animacji naziemnej.
  - Lot przez blok, po którym można się wspinać (pnącze, drabina), jest wolniejszy: `travel_in_air` Horizon przycina
    tam prędkość do 0,15 w poziomie i do −0,15 w dół przed ruchem (`climbable_velocity`). `travel` Javy w locie tego
    nie robi.
  - Odrzut po ciosie w locie zwykle znika: `Fly` z haka po ticku zastępuje prędkość odrzutu, zanim ciało się o nią
    przesunie. W Javie ciało przesuwa się o odrzut przez jeden tick.
  - Cel marszu nie jest pamiętany przez lot. W Javie pamięć `WALK_TARGET` zostaje, a `navigation.stop()` jej nie
    kasuje; tu `Stop` kończy marsz. `LeaveWater` nie działa w czasie lotu.
  - Skrzek przejęty od dźwięku lasu pada tick później niż w Javie.
  - Głos otoczenia sójki (co ok. 1600 ticków, głośność 1,6) milczy w ucieczce i na nocnym odpoczynku. To wybór R7-2;
    w Javie zegar wanilii gra zawsze.
  - Pora roku dla żołędzi jest czytana co tick. Java odświeża ją co 100 ticków.
  - Kolejność sójek przy przejęciu skrzeku to numery mobów, nie kolejność bytów poziomu.
  - Umysł i lot nie są zapisywane (w Javie też nie): po wczytaniu sójka zaczyna nowy odcinek dnia tam, gdzie jest,
    a dom to miejsce pierwszego ticku po wczytaniu.
  - Liczniki diagnostyczne `JayFlight` (liczba lotów, tras bez drogi, utknięć) nie są przeniesione.
  - Sójka wczytana z zapisu przez jeden tick ma pudło i cele papugi, zanim pomocnik je zdejmie. Gość LAN widzi pudło
    trafienia papugi (wymiary zmienia tylko gospodarz).
- **Założenia o Horizon bez śladu do końca:**
  - `do_move` przesuwa ciało o całą `m.velocity` także wtedy, gdy stoi ono na ziemi (start z ziemi i z gałęzi);
    sprawdzone w kodzie `travel_in_air`, nie w grze;
  - nic poza `travel` nie zmienia pozycji lecącego ciała między hakami (pchanie przez inne byty zmienia tylko
    prędkość, którą następne `Fly` zastępuje);
  - podmiana `Mob.kind` na kopię typu o innych wymiarach nie psuje zapisu, synchronizacji ani rysowania: typ ma to
    samo `id` i ten sam gatunek, a kod Horizon nie porównuje typów wskaźnikiem;
  - po zmianie `nav.kind` i `mov.kind` na naziemne `create_path_to` i sterowanie ruchem działają dla papugi jak dla
    zwierzęcia naziemnego (wybór oceniacza i sterowania po rodzaju, nie po gatunku);
  - `Mob.previous` to pozycja z poprzedniego ticku także u gościa LAN (inaczej gość nie zobaczy szybowania);
  - pozycja lecącego ciała dociera do gości zwykłą synchronizacją ruchu; `Fly` nie ustawia `needs_sync`, `Place`
    ustawia.
- Niesprawdzone bez gry: wszystko powyżej działa tylko po testach `pf-horizon-place` i po kontroli typów
  (`stage-check.sh`, `stage-check-client.sh`). Testy: `fauna::jay_flight` (plan trasy, odlot, lot z obrotem i
  lądowaniem, utknięcie) i `fauna::live` (ucieczka lotem na gałąź, brak lotu na otwartym polu, dzień między gałęziami
  i ziemią, żołędzie jesienią, skrzek na widok biegnącego gracza i jego alarm, cios i śmierć, wyjście z wody,
  koniec lotu bez postępu, czekanie poza zasięgiem tickowania, `NoAI`, przejęcie skrzeku dźwięku lasu).

## 33. Przegląd fauny ze źródłami Horizon (2026-12-22)

Przegląd commitów `5d8d73a6` (sarna i dzik) i `27109fb9` (poprawki, jaja) ze źródłami Horizon 62e533e. Wszystko bez
gry.

- **Potwierdzone w źródłach:** krowa i świnia, którym zostawiono tylko cel `Float`, idą po ścieżce zadanej przez
  `nav_move_to_path`. `server_ai_step` wykonuje `nav_tick` oraz sterowanie ruchem, wzrokiem i skokiem niezależnie od
  listy celów. Ścieżka ustawiona na haku `level_tick_post` jest chodzona od następnego ticku.
- **Umysły przechodziły do ponownie otwartego świata (poważne).** Horizon liczy numery mobów od zera w każdym
  otwartym świecie. Umysł zapamiętany pod numerem z poprzedniej sesji trafiał na inne ciało i nadawał mu swoją
  nazwę: dzik stawał się sarną, zwierzęta zamieniały się cechami, a nazwa szła do zapisu.
  - `fauna::forget` kasuje umysły, chunki czekające na zwierzęta i jaja przy zamknięciu świata (`close_world`) i
    przy budowie nowego.
  - `FaunaLive::tick` daje świeży umysł, gdy gatunek albo cechy ciała pod danym numerem są inne niż w umyśle.
  - Test: `a_mind_is_not_kept_for_another_animal_under_its_id`.
- **Znacznik z nazwą niszczył zwierzę.** Nazwa moba jest tu etykietą zwierzęcia, więc nazwanie sarny zostawiało
  niemą, nieruchomą krowę. `fauna_interact.rs` przejmuje teraz znacznik. Granica wobec Javy: zwierząt moda nie da się
  nazwać.
- **Złoty mniszek** nie jest już przejmowany: zatrzymuje młode w wieku młodym, jak w Javie (umysł czyta
  `age_locked`).
- **Jaja moda w trybie przygodowym** nie działają, jak jaja wanilii (`may_build`, `can_place_on_in_adventure`).
- **Zwierzę w zagrodzie szukało ścieżki w każdym ticku.** Gdy `Walk` nie dał ścieżki, następny czeka 10 ticków
  (`NO_PATH_HOLD`). Java szuka tam co tick; przerwa jest nasza, dla kosztu. Test:
  `a_walk_that_finds_no_path_is_not_asked_again_at_once`.
- **Ciało świni reagowało jak świnia.**
  - Piorun zamieniał dzika w zombie piglina. Pomocnik `fauna_keep.rs` (hak `living_conversion_pre`) odwołuje
    zamianę ciał moda.
  - Dozownik siodłał dzika, po czym pusta ręka pozwalała go dosiąść. `own_body` zdejmuje siodło (siodło przepada).
- **Drobne:** `minds.retain` używa zbioru zamiast listy.
- **Zostaje do sprawdzenia w grze:** jajo użyte na płocie stawia zwierzę na wysokości bloku, nie na jego czubku;
  wiewiórka poza zasięgiem tickowania bytów nadal dostaje pchnięcia (etap R7-3c zastąpił je własnym umysłem,
  sekcja 34: wiewiórka poza zasięgiem czeka).

## 34. R7-3c: wiewiórka żyje własnym umysłem i chodzi po drzewach

Do R7-3b wiewiórka była królikiem wanilii, którego mod w ucieczce pchał od zagrożenia. Teraz jej ciałem rządzi
`SquirrelMind` Javy, a po drzewach porusza się trybem drzewa Javy (`TreeMotion`): bieg do pnia, wspinaczka,
zejście głową w dół, obejście pnia, skok na sąsiednie drzewo. Żadne zwierzę moda nie jest już pchane.

- **Jak ciało trzyma się pnia** (wybór drogi):
  - Fizyka i nawigacja gry nie znają wspinaczki. W Javie wiewiórka w trybie drzewa ma `noPhysics`, puste `travel`
    i co tick dostaje pozycję (`setPos`) od `TreeMotion`.
  - Port robi to dwiema komendami co tick, dopóki trwa tryb drzewa: `Command::Place { at }` (pozycja) i
    `Command::Fly { velocity: 0, yaw }` (prędkość zero i obrót). Ciało nie dostaje `no_gravity`: to pole idzie do
    zapisu, a tryb drzewa nie jest zapisywany.
  - Ślad w Horizon (62e533e): hak `level_tick_post` biegnie po tickach mobów. W następnym ticku `travel` przesuwa
    ciało o `m.velocity`, czyli o zero, i dopiero potem dolicza grawitację do prędkości. Tę prędkość zeruje następne
    `Fly`, zanim ciało się o nią przesunie. Ciało stoi więc tam, gdzie je postawiono.
  - Umysł pamięta ostatnią nadaną pozycję i obrót (`held`) i w trybie drzewa liczy od niej, nie od migawki ciała.
    Odrzut po ciosie albo pchnięcie przez inny byt przesuwa ciało najwyżej na jeden tick; następne `Place` je cofa.
  - Koniec trybu drzewa to jedno `Place` na wolne miejsce, bez `Fly`. Od następnego ticku ciałem rządzi fizyka gry
    (skok w dół z pnia kończy się więc zwykłym spadkiem albo lądowaniem).
  - `Place` zeruje drogę spadania i ustawia `needs_sync`, więc pozycja idzie do gości co tick. Poprzednia pozycja
    zostaje, więc klient rysuje krok, a nie skok.
- **Ciało jest moda** (`fauna_tick.rs`, `own_squirrel`; co tick, dla każdej wiewiórki):
  - Cele królika są zdejmowane, gdy tylko są: `ClimbOnTopOfPowderSnow`, `Panic`, `Breed`, `Tempt`, trzy
    `RabbitAvoidEntityGoal`, `RaidGardenGoal`, `Stroll`, `LookAtPlayer` oraz `MeleeAttack` królika zabójcy. Zostaje
    `Float` (Java: `FloatToSurfaceOfFluid`). Wiewiórka nie zjada więc marchwi z grządek.
  - Królik zabójca (wariant 99) nie powstaje sam: ciała są przywoływane bez `finalizeSpawn`. Gdyby komenda nadała
    ten wariant, pomocnik go zdejmuje: wariant 0, pancerz 0, bez modyfikatora ataku `minecraft:evil`, bez celu ataku
    i celów namierzania.
  - Pudło ciała to pudło wiewiórki: 0,4 × 0,45, oczy na 0,35 (królik: 0,49 × 0,6). Jak u sójki, ciało dostaje własną
    kopię typu moba (`own_type`, wspólne dla sójki i wiewiórki; jedna kopia dla wszystkich wiewiórek).
  - W tej samej kopii typu są dwa atrybuty Javy, które Horizon trzyma w typie, a nie w atrybutach moba:
    bezpieczny upadek 40 bloków (`safe_fall_distance`) i wysokość kroku 1 (`step_height`).
  - Atrybuty Javy (`RedSquirrel.createAttributes`): zdrowie 4, prędkość 0,3, zasięg 16. Kara ścieżki przez wodę −1.
    Łup: `polishforests:entities/red_squirrel` (nie ma takiej tabeli, więc bez skóry i łapki królika).
  - Gatunek typu zostaje królikiem. Na nim Horizon opiera chód królika (sterowanie ruchem i skokiem,
    `mobs/rabbit.rs`), więc ścieżkę z `Command::Walk` wiewiórka pokonuje skokami. Dźwięku skoku królika nie ma, bo
    ciało jest ciche.
  - Marchew, złota marchew i mniszek nie docierają do ciała: `fauna_interact.rs` przejmuje każdy przedmiot z listy
    pokarmów typu (`kind.food`, u królika tag `rabbit_food`).
- **Tryb drzewa** (`fauna/tree_motion.rs`, port `TreeMotion`; stałe i kolejność sprawdzeń Javy, bez losowań):
  - Kolejka odcinków: bieg (`RUN`, 0,18 bloku na tick), wspinaczka (`CLIMB`) i zejście (`DESCEND`) z prędkością
    0,12 albo 0,24 w ucieczce, skok (`LEAP`, 0,32 w poziomie, po paraboli), trzymanie się (`CLING`).
  - Każdy odcinek jest sprawdzany przy planowaniu co 0,2 bloku i jeszcze raz w każdym ticku: pudło wiewiórki nie
    może trafić w kolizję żadnego bloku poza liśćmi. Przez liście koron wiewiórka przechodzi.
  - Wejście na pień z ziemi: bieg albo skok do miejsca przy korze, na wysokości stóp albo do 1,6 bloku wyżej (nad
    nabiegami korzeniowymi starego drzewa).
  - Obejście pnia: dwa biegi przez punkt przy narożniku. Skok na inny pień: 1–4 bloki w poziomie, najwyżej 3 bloki
    w dół i 1 w górę. Skok w dół: gdy zejście jest zablokowane z każdej strony, na wolne miejsce do 1,5 bloku od
    kory i najwyżej 9 bloków niżej.
  - Odcinek, którego pudło przestało być wolne, kończy kolejkę: wiewiórka trzyma się tam, gdzie jest, bierze pień
    obok (`grab`) albo puszcza (`drop`). Tryb drzewa kończy się tylko tam, gdzie pudło jest wolne także od liści.
  - Nic z trybu drzewa nie jest zapisywane (jak w Javie). Wiewiórka wczytana w powietrzu spada i po 1,5 bloku
    spadku łapie pień w zasięgu 0,8 bloku (`try_catch`). Wczytana w liściach korony bierze pień obok albo wychodzi
    na wolne miejsce (`rescue`, co 10 ticków).
  - Nie przeniesiono liczników testu gry Javy (`CLIMBS`, `LEAPS` i podobnych) ani `setDeltaMovement(krok)` na
    korze: ciało ma tam prędkość zero.
- **Umysł** (`think_squirrel`, `SquirrelMind` co 10 ticków na wiewiórkę; podejście do pnia co tick):
  - Ucieczka: gracz w odległości ucieczki (4 bloki skradający się, 8 idący, 12 biegnący), alarm o sile ucieczki
    albo cios. Na ziemi biegnie (mnożnik 2,2) do najbliższego pnia w 12 blokach, chętniej nie w stronę zagrożenia,
    i wspina się z prędkością 0,24 na 5,5–7,5 bloku nad podstawę pnia.
  - Ucieczka na drzewie: wyżej, aż będzie 4 bloki nad zagrożeniem; gdy wyżej się nie da, na stronę pnia odwróconą
    od zagrożenia; gdy i to się nie da, skok na pień najdalszy od zagrożenia. Bezpieczna stoi czujnie.
  - Bez pnia w pobliżu ucieka po ziemi 12 bloków od zagrożenia (mnożnik 2,0), jak inne zwierzęta.
  - Rytm doby (harmonogram wiewiórki, odcinki po 200–700 ticków): żer na ziemi (6 na 10 żerów) albo w koronie,
    odpoczynek w koronie, ruch koronami skokami z drzewa na drzewo. Na drzewo idzie spokojnie (mnożnik 1,2) do
    jednego z najbliższych pni w 12 blokach; poza arealem domowym (40 bloków) wybiera pnie w stronę domu.
  - Żer na ziemi: postoje z jedzeniem po 40–140 ticków, między nimi przejścia po kilka bloków (mnożnik 1,3) albo
    wskok na leżącą kłodę. W borach i lasach mieszanych je szyszkę, w pozostałych orzech (kości `food_cone`
    i `food_nut` modelu).
  - Zejście: głową w dół po pniu; gdy trzy strony są zablokowane, skok w dół, a po nieudanej próbie 100 ticków
    przerwy.
  - Marsz: `MoveToWalkTarget` Javy nie zmienia trwającej ścieżki, gdy nowy cel leży do 2 bloków od poprzedniego.
    Port robi to samo (`walk_to`). Bieg do pnia trwa najwyżej 240 ticków; pień, którego nie udało się wziąć, jest
    pomijany przez 200 ticków.
  - W wodzie: `LeaveWater` prowadzi ją ścieżką na brzeg (prędkość 1,4, co 41 ticków), o ile nie ucieka i nie jest
    na drzewie.
  - Kalendarz `PolishAnimal.serverTick`: młode poza sezonem dorasta (wiewiórka nie ma młodych, więc dotyczy to
    tylko ciała odmłodzonego komendą).
  - Cios: dźwięk rany wanilii (głośność 1,0) i ucieczka od miejsca ciosu. Śmierć: dźwięk śmierci wanilii, też 1,0.
    Java nie ma własnych dźwięków wiewiórki. Dźwięk śmierci gra teraz każde zwierzę moda.
  - Wiewiórka z `NoAI` albo poza zasięgiem tickowania bytów czeka, jak pozostałe zwierzęta. Uwaga z końca sekcji 33
    (pchnięcia poza zasięgiem tickowania) przestała obowiązywać.
- **Komendy, migawka i nazwa** (`fauna/live.rs`, `fauna/body.rs`):
  - `Body.fall_distance`: droga spadania ciała (`Entity.fallDistance`), potrzebna do łapania pnia w locie.
  - Nazwa ciała dostała szóste pole: rodzaj odcinka trybu drzewa (`RUN`, `CLIMB`, `DESCEND`, `LEAP`, `CLING`).
    Na ziemi pola nie ma. Java synchronizuje ten rodzaj do klientów; tu niesie go nazwa, jak wariant i akcję.
  - `Command::Push` zostaje w kodzie, ale żaden umysł go już nie wysyła. Stary uproszczony umysł (`think`,
    `push_away`, `FLIGHT_PUSH`) został usunięty.
  - `MindFacts.squirrel` (`SquirrelFacts`): rodzaj odcinka; czyta to spis.
- **Kolizje z kształtów** (`World::box_blocked` w `fauna_tick.rs`, port `TreeSpace.collision`):
  - Pytanie „czy pudło trafia w blok” używa teraz kształtu kolizji z gry (`BlockCollisionRegistry::collision_shape`,
    ten sam, o który gra opiera ruch bytów), a nie całego bloku. Cienki pień i gałąź moda zajmują tyle, ile mają.
  - Kolejność Javy: chunk niewczytany blokuje; blok z płynem blokuje (także zalane liście); powietrze i, na życzenie,
    liście są pomijane; reszta blokuje, gdy jej kształt przecina pudło o więcej niż 10⁻⁷.
  - Zmiana dotyczy też planu lotu sójki (sekcja 32): różnica „kolizje liczą bloki, nie kształty” znika.
  - Stan bloku bez kształtu w rejestrze kolizji jest liczony po staremu, od czubka kolizji na całą szerokość bloku.
  - `Block.collision_top` (wysokość stania w zapytaniach umysłów) zostaje przybliżeniem z obrysu.
- **Rysowanie** (`fauna_draw.rs`, `body::tag_animation`): w trybie drzewa animacja z rodzaju odcinka, jak
  `RedSquirrel.animate`: `move.hop` w biegu, `move.climb`, `move.descend`, `move.jump`. Gdy wiewiórka trzyma się
  pnia, `move.climb` stoi na klatce, na której się zatrzymała (`setControllerSpeed(0)`), i rusza dalej od niej.
  Na ziemi bez zmian: `move.walk` albo `move.hop` w ruchu, inaczej animacja akcji.
- **Spis** (`/polishforests fauna`): stan wiewiórki z umysłu, jak `RedSquirrel.state`: wspinaczka (w górę i w dół),
  ruch albo ucieczka w biegu i w skoku, a przy trzymaniu się pnia żer, odpoczynek, czujność albo „na drzewie”.
- **Różnice wobec Javy:**
  - Chód po ziemi jest chodem królika Horizon: skoki wzdłuż ścieżki, między nimi postój 10 ticków przy mnożniku
    prędkości poniżej 2,2 i 3 ticki od 2,2 wzwyż. Wiewiórka Javy idzie ścieżką płynnie. Spokojne dojście do pnia
    i przejścia przy żerze trwają więc dłużej; czy dojście mieści się w 240 tickach, pokaże dopiero gra.
  - Lisy, nieoswojone wilki oraz koty i oceloty Horizon polują na króliki po gatunku typu (`mobs/fox.rs`,
    `mobs/tame.rs`), więc polują też na wiewiórkę. W Javie nic na nią nie poluje. Zatrzymałaby to tylko zmiana
    gatunku w kopii typu, która wyłączyłaby też chód, zapis i synchronizację królika; nie zrobiono tego.
  - `isPushable` Javy (fałsz na drzewie) nie ma odpowiednika: byt, który pcha wiewiórkę na pniu, zmienia jej
    prędkość, a `Fly` ją zeruje co tick.
  - Odrzut po ciosie na drzewie: ciało może przesunąć się o odrzut na jeden tick, po czym `Place` stawia je
    z powrotem. W Javie puste `travel` nie przesuwa go wcale.
  - `Math.cos` i `Math.sin` w `TreeMotion` liczy tu `fdlibm` z `pf-core` (te same wyniki co `StrictMath`; Java
    może na części procesorów różnić się o ostatni bit).
  - Umysł i tryb drzewa nie są zapisywane (w Javie też nie): po wczytaniu wiewiórka zaczyna nowy odcinek dnia, a dom
    to miejsce pierwszego ticku po wczytaniu.
  - Futro (wariant w nazwie) zmienia się w ticku zmiany pory roku. Java odświeża je w kalendarzu zwierzęcia, co
    100 ticków.
  - Wiewiórka wczytana z zapisu przez jeden tick ma pudło i cele królika, zanim pomocnik je zdejmie. Gość LAN widzi
    pudło trafienia królika (wymiary zmienia tylko gospodarz).
  - Skala młodego królika w typie nie jest zmieniana (wiewiórka nie ma młodych).
- **Po przeglądzie (2026-12-23):**
  - `Command::Fly` i `Command::Place` zerują też cel nawigacji i stan sterowania ruchem (`Operation::Wait`):
    królik złapany na pniu w połowie skoku nie ustawia już prędkości i nie odtwarza ścieżki.
  - Znana różnica: ratunek z zajętego miejsca (`TreeStep::Release` poza trybem drzewa) zatrzymuje ścieżkę, w Javie
    nie. Umysł wysyła chód ponownie w następnym ticku.
- **Założenia o Horizon bez śladu do końca:**
  - `travel` królika przesuwa ciało o `m.velocity` przed grawitacją także wtedy, gdy ciało nie stoi na ziemi i ma
    sterowanie ruchem `Custom` (prześledzone dla `travel_in_air`, nie dla każdej gałęzi kodu królika);
  - nic poza `travel` nie przesuwa ciała między hakami na tyle, żeby to było widać (pchanie zmienia prędkość);
  - królik bez ścieżki i bez `on_ground` nie zaczyna skoku (`rabbit::server_ai_step` wymaga `on_ground` i celu
    sterowania), więc na pniu nie skacze sam;
  - `m.fall_distance` rośnie o drogę w dół co tick ruchu i zeruje się na ziemi, jak `fallDistance` wanilii;
    `m.age` to `tickCount`;
  - liście nie duszą ciała, które w nich siedzi (liście wanilii nie duszą; liści moda nie sprawdzono w danych);
  - `collision_shape` z `SceneCollisions { subject: None }` daje dla pni moda ten sam kształt, o który opiera się
    ruch bytów, a pudła z `VoxelShape::boxes()` są względne wobec bloku;
  - synchronizacja pozycji co tick (`needs_sync` z `Place`) nie obciąża nadmiernie gry LAN przy wielu wiewiórkach;
  - zawartość tagu `rabbit_food` nie była czytana z danych (zakładamy marchew, złotą marchew i mniszek);
  - podmiana `Mob.kind` na kopię typu: jak u sójki (sekcja 32).
- **Czego kontrola typów klienta jeszcze nie widziała:** pomocniki `fauna_tick.rs` i `fauna_draw.rs` kompiluje dopiero
  `stage-check-client.sh`, a ten po zmianach R7-3c nie był uruchomiony (nocny zakaz ciężkich budów). Pierwszy raz
  skompilują się wtedy: `m.fall_distance`, `m.extra.variant`, `finalize::remove_modifier` i `Attr::Armor`,
  `MobType.safe_fall_distance` i `step_height`, `game.collision.collision_shape`,
  `horizon_client::collisions::SceneCollisions`, `VoxelShape::boxes`, `Aabb::min_position` i `max_position`.
- Niesprawdzone bez gry: wszystko powyżej działa tylko po testach `pf-horizon-place` i po kontroli typów modułu
  (`stage-check.sh`). Testy: `fauna::tree_motion` (wejście na pień, wspinaczka i zejście, obejście, skok, skok
  w dół albo puszczenie pnia, złapanie pnia w spadku, trzymanie się w głębi korony i puszczenie ściętego pnia,
  blok postawiony na drodze wspinaczki, wskok na leżącą kłodę) i `fauna::live` (ucieczka na pień i na jego
  drugą stronę, skok na sąsiednie drzewo przed bliskim zagrożeniem, żer na ziemi z wejściem na drzewo i zejściem,
  ruch koronami skokami, cios i śmierć, ucieczka po ziemi bez drzew, złapanie pnia w powietrzu i wyjście z liści,
  wyjście z wody, czekanie poza zasięgiem tickowania, `NoAI`), `fauna::body` i `fauna::report` (szóste pole nazwy,
  animacje i stany trybu drzewa).

## 35. R7-3d: żaba trawna i spawner żab

Java: wariant żaby `polishforests:common_frog` (`frog_variant/common_frog.json`), `FrogSpawner`, `FrogSoundMixin`.
Czysta logika była już w `fauna/frog.rs`; ten etap podłącza ją do gry. Wszystko bez gry.

- **Wariant jako nazwa.** Horizon 62e533e ma trzy warianty żab wanilii wpisane w kod (`mobs/finalize.rs`
  `variant_index`, `mobs/render.rs` `climate`) i nie czyta `frog_variant` modów. Żaba trawna to więc żaba wanilii o
  nazwie `polishforests:common_frog|` (`frog::MARK`). Nazwa jest zapisywana, wysyłana do klientów i nigdy nie jest
  pokazywana (`fauna_name_tags.rs`), tak jak etykiety zwierząt moda.
- **Kto zostaje żabą trawną** (`frog_spawned.rs`, hak `mob_spawned`): każda żaba, która pojawia się w biomie z
  `#polishforests:spawns_common_frog` w overworldzie moda: z listy biomu, z kijanki, z jaja i z polecenia. Siedlisko
  daje plan świata „Poland”, a w świecie „Default + Polish Forests” biom poziomu. Żaba wczytana z chunkiem zostaje
  tym, czym była. Hak `entity_join_level` nie nadaje się: Horizon woła go tylko wtedy, gdy załadowany jest mod
  cechowy (`mod_api::mods()`), a paczka nim nie jest.
  - Żaby stawiane przy generacji chunka (lista biomu, `spawn_generation_creatures`) idą przez kod wczytywania
    (`load_mob`) i nie wywołują `mob_spawned`. Dlatego `fauna_tick.rs` `frogs` nazywa żabę bez nazwy stojącą w
    chunku wygenerowanym w ostatniej minucie (`fauna::in_fresh_chunk`, 1200 ticków od `chunk_load` z `new`).
  - Żaba, która przy spawnie ma już nazwę (`/summon` z `CustomName`, kijanka nazwana znacznikiem), zostaje żabą
    wanilii; w Javie wariant nie zależy od nazwy. Nieprześledzone: czy nazwane jajo spawnu nadaje nazwę po haku
    (wtedy nadpisałoby wariant).
- **Tekstura** (`frog_skin.rs`, wstrzyknięcie w `mobs::render::body`, przypięte do rewizji): model żaby wanilii z
  teksturą `polishforests:entity/frog/common_frog` z paczki treści.
- **Rechot** (`fauna_tick.rs` `frogs`): `MobEvent::Sound` gra tylko dźwięki `minecraft:`, więc zegar odgłosu żaby
  trawnej prowadzi mod (`frog::croak_due`, reguła `Mob.baseTick`: los z 1000 przeciw zegarowi, po odgłosie przerwa
  80 ticków, cios cofa zegar). Zegar gry jest trzymany na −1, więc żaba nie wydaje odgłosu wanilii. Pozostałe
  dźwięki (zranienie, śmierć, krok, jedzenie) zostają z wanilii, jak w Javie. Żaba poza zasięgiem tickowania bytów
  milczy. Rechot działa w każdym wymiarze (`croaks` biegnie przed sprawdzeniem overworldu). Po ciosie zegar może
  różnić się od Javy o jeden tick.
- **Spawner** (`frog::FrogLive::round`, co 400 ticków gry, `floorMod(gameTime + 131, 400) == 0`):
  - żaby spawnera dalej niż 128 bloków od wszystkich graczy (także widzów) znikają;
  - od marca do października, przy włączonych `forest_fauna` i `spawn_mobs`, wokół każdego gracza cel to 20 żab na
    hektar ważonej mokrej powierzchni lasu w promieniu 48 bloków, najwyżej 6; liczą się żaby każdego wariantu w
    promieniu 64 bloków;
  - grupa 1–3 żab staje 16–48 bloków od gracza, na kolumnie kraty losowanej według wagi;
  - żaby spawnera noszą nazwę `polishforests:common_frog|s` (Java: znacznik bytu `polishforests.forest_frog`) i są
    trwałe (`persistent`), czyli poza licznikami mobów gry (Java: `MobPersistenceMixin`).
- **Test:** `the_frog_spawner_fills_a_wet_forest_and_clears_far_frogs`,
  `a_common_frog_is_told_by_its_name_and_croaks_by_its_own_clock` (`tests/fauna.rs`).
- **Różnice wobec Javy:**
  - żaby trawnej nie da się nazwać znacznikiem (nazwa jest wariantem; `fauna_interact.rs` przejmuje znacznik);
    karmienie i rozmnażanie działają jak u żab wanilii;
  - `/summon minecraft:frog` z podanym wariantem w biomie z listy i tak daje żabę trawną (pod spodem zostaje wariant
    wanilii, widać go po zdjęciu nazwy);
  - żaby spawnera nie są usuwane przy wyładowaniu chunka (krok HG2 Javy): hak `chunk_unload` przychodzi, gdy byty
    chunka są już poza grą. Zostają w zapisie i liczą się po powrocie gracza, więc ich liczba przy graczu jest
    ograniczona tak samo;
  - los spawnera to własny generator świata, nie los poziomu (w Javie też nie jest odtwarzalny).
- **Cele wstrzyknięć w bibliotece klienta.** Biblioteka klienta to osobny crate `horizon-client-lib`
  (`crates/horizon-client-lib/Cargo.toml`), którego źródła leżą w `crates/horizon-client/src` (`client_lib.rs`).
  Katalog haków nazywa cele w niej `horizon_client_lib::…`, a cele w programie `horizon_client::game::…`. Cele jawne
  `preset_of` (`save::WorldPreset::of_generator`) i `frog_skin` (`mobs::render::body`) mają teraz nazwę crate'a
  biblioteki; `stage-client.py` wskazuje dla niej folder `horizon-client`. Czy `horizon-mixins` przyjmuje ten zapis
  dla celu jawnego, pokaże pierwsza budowa.
- **Nieprześledzone do końca:** czy atlas klienta ma teksturę `polishforests:entity/frog/common_frog` pod tą nazwą
  (to samo założenie co dla tekstur zwierząt moda); czy `spawn_mob` z `persistent = true` wyłącza żabę z liczników
  naturalnego spawnu (odczytane z `natural_spawning.rs`, nie sprawdzone w grze); czy `mob_spawned` przychodzi dla
  żaby z kijanki i z jaja (opis haka to mówi).
- **Przy okazji (dźwięki otoczenia):** stan sprintu gracza jest czytany co tick z serwera (`ambience_tick.rs`), bo hak
  `player_sprint` mówi tylko, o co prosi klient. Sprint przerwany ciosem, głodem, śmiercią albo zmianą wymiaru nie
  zostaje już zagrożeniem dla sójek.
