# Port do Rust: adapter Horizon (etap R5)

Stan na 2026-12-09 (R5a). Plan całości: `00-plan.md`. Mod treści: `01-mod-tresci.md`.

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
| martwe drewno, korzenie, krzewy płożące, runo, mrowiska | ta sama droga (`PlacedObject`). W R5a tylko typ `Tree`, a plan obiektów chunka jest pusty (R5b) | `place::decoration::ChunkObjects::plan` |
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

Klucze sprawdza test z migawką rejestru Javy (`src/test/resources/registry_snapshot.txt`). Martwe drewno, rośliny i
mrowiska dojdą w R5b, razem z ich mapowaniem.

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
  ustawienia, preset z bramką, `PolandWorld` (plan chunka, biomy kwartów, spawn), przebiegi kolumn i zapis drzew na
  `ObjectWorld`.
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
4. **Struktury.** Starty i wysokości struktur liczy potok wanilii, który zna swój teren szumu, a nie nasz. Wioski i
   inne struktury mogą wisieć lub tonąć, a dopasowania terenu (beardifier) nie ma.
5. **Jaskinie.** Brak wycinaczy, jaskiń szumowych i akwiferów. Ustawienie `caves` jest czytane, ale nie działa (R5d).
6. **Wydajność.** Plan chunka liczy próbkę modelu i klasyfikację dla 256 kolumn. `BlockKey` alokuje się przy
   każdym bloku obiektu, ale stany są w pamięci podręcznej. Biomy kwartów mają pamięć podręczną. Pomiar dopiero w
   grze.
7. **`arbitrary_precision`.** `pf-core` włącza tę cechę `serde_json`. W budowie gry ujednolicenie cech włączy ją
   też dla Horizon, a to zmienia reprezentację liczb JSON w całym kliencie. Propozycja: przejść w `pf-core` na
   `RawValue` (Horizon już ma `raw_value`).
8. **Serwer dedykowany.** Rejestracja presetu jest w kliencie. Serwer czyta pień z `level.dat`, a ścieżka
   `server.properties` dla presetu nie jest sprawdzona.
9. **Zapis bez modu.** Pień ma `settings: minecraft:overworld`, więc świat otwarty bez pakietu dostanie teren
   wanilii na nowych chunkach. Bez ostrzeżenia, ale też bez awarii.
10. **Etykieta presetu** to klucz tłumaczenia (`generator.polishforests.poland`), który musi być w plikach języków
    moda treści.

## 8. Podetapy R5

| Podetap | Zakres | Stan |
|---|---|---|
| R5a | ten projekt, `pf-horizon-place` (testy), `pf-horizon` (sprawdzony z Horizon), szkielet pakietu (sprawdzony w kopii `horizon-world`), teren, biomy zastępcze, LOD, zapis drzew, preset | **zrobione 2026-12-09** |
| R5b | `ChunkObjects::plan`: orkiestracja `TreeStandFeature`, `DeadwoodFeature`, `PlantLayerFeature`, `AnthillFeature`, `CreepingShrubFeature`, `TreeRoots`, `TreeMoss`, `TreeHop` z `pf-core`; mapowanie bloków martwego drewna, korzeni, roślin i mrowisk; złote chunki z Javy (te same bloki) | następny |
| R5c | własne biomy (hak `Biomes::load` i `GeneratorData`); rudy, lochy i geody przez dekoder typów `polishforests:*` albo przez cechy wanilii w naszych biomach; `freeze_top_layer` | |
| R5d | wysoki świat (pakiet danych kształtu), jaskinie, struktury na naszym terenie, pełniejsza próbka LOD | |
| R5e | pierwsza budowa `horizon-launcher` u użytkownika, sprawdzenie w grze, pomiar wydajności | wymaga użytkownika |

## 9. Do decyzji użytkownika

- Biomy zastępcze wanilii na czas R5a–R5b (domyślnie tak).
- Wysoki świat: pakiet danych ze zmienionym kształtem `minecraft:overworld` dołączony do pakietu, czy na razie
  -64..319.
- Zgoda na przypięcie do forka 62e533e (gracz buduje klienta z tej wersji).
- `pf-core`: zamiana `arbitrary_precision` na `RawValue` przed pierwszą budową gry.
- Czy zostawić zapasowy pień wanilii (`settings: minecraft:overworld`), czy wymagać modu (świat bez modu się nie
  otworzy).
