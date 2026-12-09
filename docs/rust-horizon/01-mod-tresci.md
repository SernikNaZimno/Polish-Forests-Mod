# Port Polish Forests do Horizon: mod treści (etap R4)

Stan: 2026-12-09. Crate `rust/crates/pf-content`. Decyzja D-RH1 (00-plan.md, §6): nasze bloki, modele i tekstury w
modzie treści `.hmod`, bez bloków zastępczych z wanilii.

## Co robi generator

`pf-content` czyta repozytorium moda (tylko odczyt) i składa mod treści Horizon w API 0.2:

- **Rejestr** z `src/test/resources/registry_snapshot.txt` (450 bloków z właściwościami i stanem domyślnym, 433
  przedmioty). Rodzaje runa bierze z `GroundPlant.java`.
- **Deklaracje** `data/polishforests/horizon/block/*.json` (450) i `item/*.json` (31). Każdy blok kopiuje najbliższy
  szablon wanilii z tabeli w `mapping.rs`. Właściwości, których szablon nie ma (np. `phase` i `marcescent` liści,
  `parent` i `radius` pni), deklaruje jako `state_properties`, więc nasze blockstate'y nadal się wiążą. Stan domyślny
  jest taki jak w Javie. Pnie dostają własny obrys i kolizję dla każdej pary `parent,radius`. Znaki mają `wall_block`.
  Do tego zakładka kreatywna „Polish Forests” ze wszystkimi przedmiotami.
- **Zasoby i dane** z `src/main/generated` i `src/main/resources`: blockstate'y, modele, opisy przedmiotów,
  tekstury bloków i przedmiotów (z `.mcmeta`), `sounds.json` z plikami `.ogg`, lang, tabele łupów, receptury,
  osiągnięcia oraz tagi własne i wanilii. Ściany znaków dostają kopię tabeli łupów znaku stojącego. Nic z wanilii nie
  trafia do moda.
- **Sprawdzenie**: ścieżki i płot przestrzeni nazw jak w Horizon, limity, parsowanie JSON i identyfikatory `[a-z0-9_]`.
  Każdy blok musi mieć deklarację, blockstate wiążący się z jego stanami, modele, opis przedmiotu i tabelę łupów.
  Każde odwołanie do modelu, tekstury, dźwięku i przedmiotu musi trafiać do moda albo do wanilii. Z `--vanilla-jar`
  odwołania do wanilii, szablony i nazwy dźwięków sprawdza po liście plików jara klienta 26.3 (z niego nic nie
  kopiuje).
- **Wynik**: folder `polishforests/` (`horizon-mod.toml`, `assets/`, `data/`), plik `polishforests.hmod` (zip:
  najpierw manifest, potem pliki, stałe daty, więc te same wejścia dają te same bajty) i raport
  `pf-content-report.md` z liczbami, tabelą szablonów, listą pominiętych wejść i lukami.

## Uruchomienie

```sh
cd rust
cargo run -p pf-content -- build --repo .. --vanilla-jar ~/.gradle/caches/fabric-loom/26.3/minecraft-client.jar
cargo test -p pf-content        # testy jednostkowe + budowa z prawdziwego repozytorium do katalogu tymczasowego
```

Domyślne wyjście to `rust/target/horizon-mod/`. `--out <katalog>` je zmienia, ale nigdy nie może wskazywać do
`src/`. `--no-pack` pomija `.hmod`. Przy błędach sprawdzenia generator zapisuje tylko raport.

Liczby z 2026-12-09: 450 bloków (398 z przedmiotem), 31 innych przedmiotów, 450 blockstate'ów, 2197 modeli bloków,
143 modele przedmiotów, 429 opisów przedmiotów, 247 tekstur (+25 `.mcmeta`), 40 dźwięków (15 zdarzeń), 450 tabel
łupów, 240 receptur, 240 osiągnięć i 141 tagów. W `.hmod` jest 5089 plików, razem 2,4 MB.

## Tabela szablonów

| Klasa w Javie | Szablon Horizon | Bloki | Własne właściwości |
|---|---|---|---|
| `TrunkBlock` (pnie, pnie okorowane, korzeń) | `mangrove_roots` | 42 | `parent`, `radius` + obrys |
| `RootFlareBlock` (nabiegi korzeniowe) | `mangrove_roots` | 19 | `parent`, `radius` + obrys |
| `RotatedPillarBlock` (kłoda, drewno, okorowane) | `oak_log`, `oak_wood`, `stripped_oak_log`, `stripped_oak_wood` | 60 | – |
| deski, schody, płyta, płot, furtka, płyta naciskowa, przycisk | `oak_planks` … `oak_button` | 105 | – |
| drzwi, klapa, półka | `oak_door`, `oak_trapdoor`, `oak_shelf` | 45 | – |
| znaki stojące, ścienne, wiszące, wiszące ścienne | `oak_sign`, `oak_wall_sign`, `oak_hanging_sign`, `oak_wall_hanging_sign` | 60 | – |
| `SpeciesLeavesBlock` / `MarcescentLeavesBlock` | `oak_leaves` | 22 | `phase`, `marcescent` |
| `SpeciesSaplingBlock` | `oak_sapling` (bez losowych ticków) | 22 | – |
| `FlowerPotBlock` z sadzonką | `potted_oak_sapling` | 22 | – |
| `BerryShrubBlock` (borówki) | `bush` | 2 | `berries`, `mossy` |
| `SeasonalPlantBlock` (kwiaty w kępach) | `pink_petals` | 17 | – |
| `GroundCoverBlock` (ściółka, porosty) | `leaf_litter` | 3 | `mossy` |
| `DoublePlantBlock` (orlica) | `large_fern` | 1 | – |
| `SeasonalHerbBlock` (zioła, turzyce, paprocie) | `bush` | 15 | – |
| `SeasonalTallHerbBlock` (wysoka pokrzywa, kosaciec) | `tall_grass` | 2 | – |
| `ClimberBlock` (chmiel) | `ladder` | 1 | – (szablon dodaje `waterlogged`) |
| `CarpetBlock` (mchy) | `moss_carpet` | 2 | – |
| bielicowa z mchem, torfowiec | `coarse_dirt` | 2 | – |
| skały Tatr / piargi / rędzina | `stone` / `clay` / `dirt` | 4 / 2 / 1 | – |
| `AnthillBlock` (mrowisko) | `snow` (bez topnienia) | 1 | – |

Twardość, dźwięki i kolory mapy różne od szablonu ustawia `properties` zgodnie z `ModBlocks`. Przedmioty: borówki
na szablonie `apple` z jedzeniem 2/0,4, łodzie na `oak_boat` i `oak_chest_boat`. 4 jaja spawnu pominięto, bo
Horizon nie ma jeszcze żywych bytów z modów (fauna to R7).

## Luki: co dołoży mod natywny

1. **Tekstury pochodne (165).** Drzwi, klapy, znaki, wiszące znaki, półki oraz ikony drzwi, znaków, łodzi i łodzi ze
   skrzynią każdego z 15 gatunków klient Javy wylicza przy ładowaniu z tekstur wanilii gracza (`DerivedWoodSource`,
   `WoodPartTexture`). W modzie nie ma ich jako plików, więc Horizon pokaże w tych miejscach teksturę brakującą.
   Rozwiązanie: wyliczać je w Rust na maszynie gracza z jego jara (krok launchera lub moda natywnego). Gotowego
   pliku z takimi teksturami nie wolno publikować. **Do decyzji użytkownika.**
2. Pory roku: fazy liści, krzywe koloru gatunków, opadanie liści, fazy runa (R6). Na razie liście barwi kolor
   listowia biomu z szablonu.
3. Wzrost sadzonek w drzewa planera (losowe ticki są wyłączone, ale mączka kostna wciąż wyhoduje dąb z wanilii),
   dojrzewanie i zbiór borówek, okorowywanie siekierą i przerzedzanie pni, ramiona pni do sąsiadów, leżące nabiegi
   (tu przybliżone pudełkiem pnia), podpora chmielu, cząstki mrówek.
4. Generacja świata (R5), fauna i jaja spawnu (R7), reguły dźwięków otoczenia (dźwięki są w modzie, ale nic ich nie
   odtwarza).
5. Kolory mapy drewna według gatunku (na razie dębowe), tło edytora znaków (dębowe, bo tekstura jest pochodna).
   Palność, kompost i paliwo zależą od tego, czy Horizon kopiuje wiersze szablonu (niesprawdzone).

Pominięte wejścia (szczegóły w raporcie): `worldgen` i tagi biomów (R5), `sereneseasons` (obca przestrzeń nazw),
atlasy `derived_*` (kod klienta Javy), GeckoLib i tekstury bytów (R7), cząstki, ikony Fabric, typy wymiarów, wariant
żaby.

## Jak wypróbować w Horizon (robi to użytkownik)

1. Zbuduj mod (polecenie wyżej).
2. Skopiuj `rust/target/horizon-mod/polishforests.hmod` do `horizon-mods/` w folderze gry (tym z `options.txt`).
   Włącz go w Options > Mods i uruchom grę ponownie.
3. Albo, z narzędziem `cargo-horizon-mod` zainstalowanym samodzielnie: `cd rust/target/horizon-mod/polishforests`,
   potem `cargo horizon-mod check ../polishforests.hmod` (te same sprawdzenia co rejestr) i `cargo horizon-mod run`
   (zbuduje własny `.hmod` z tego folderu i uruchomi `horizon-client --dev-mod`).
4. Sprawdź w świecie kreatywnym:
   - zakładka „Polish Forests” jest w ekwipunku kreatywnym;
   - pnie, kłody, deski, liście, sadzonki, runo, mchy i skały mają nasze tekstury;
   - stawianie kłód w osiach, schodów, płyt, płotów i drzwi działa;
   - znak stawiany na ścianie staje się naszym znakiem ściennym;
   - pień z ekwipunku stoi w grubości domyślnej (`radius=4`) i ma węższy obrys niż pełny blok.
5. Jeśli mod się nie załaduje, Horizon pokazuje powód na czerwono w wierszu moda (Options > Mods) i w logu. Ten
   tekst trzeba przekazać dalej.
