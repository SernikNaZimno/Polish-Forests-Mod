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
  odwołania do wanilii, szablony i nazwy dźwięków sprawdza po liście plików jara klienta 26.3. Nic z
  jara nie kopiuje, czyta z niego tylko tekstury bazowe do wyliczeń z D-RH4.
- **Tekstury pochodne drewna (decyzja D-RH4, przyjęta domyślnie)**: z `--vanilla-jar` albo `--vanilla-assets`
  generator liczy tekstury drewna, które klient Javy wylicza przy ładowaniu (opis niżej).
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

Opcje tekstur pochodnych:

- `--vanilla-jar <jar>`: sprawdza odwołania do wanilii i liczy tekstury pochodne z tekstur tego jara;
- `--vanilla-assets <folder>`: liczy je z folderu z `assets/minecraft/` (przygotowane zasoby Horizon albo
  rozpakowany jar klienta); jeśli podano oba, tekstury pochodzą z folderu, a sprawdzenie z jara;
- `--no-derive`: z `--vanilla-jar` tylko sprawdza, nic nie liczy (budowa do udostępnienia).

## Tekstury pochodne drewna (D-RH4)

Klient Javy wylicza przy ładowaniu zasobów tekstury części drewna każdego z 15 gatunków z tekstur wanilii gracza
(`DerivedWoodSource`, `DerivedSignScreens`, `WoodPartTexture`): bazą jest dąb albo świerk (`WoodSet.partsBase()`),
a piksele drewna dostają paletę desek gatunku według jasności. W Horizon ten kod nie działa. Dlatego `pf-content`
robi to samo przy budowie moda na maszynie gracza:

1. Czyta po identyfikatorze tekstury części drewna bazowego i jego desek z własnych plików Minecrafta 26.3 gracza
   (`assets/minecraft/textures/block/oak_door_top.png`, `.../oak_planks.png` itd.).
2. Liczy je portem `WoodPartTexture` (`rust/crates/pf-content/src/wood.rs`). Port jest wierny 1:1: te same działania
   na liczbach `double` w tej samej kolejności, `Math.round`, `Math.floor` i `Math.max/min` jak w Javie, bez FMA.
   Paletę i bazy czyta z `WoodSet.java`.
3. Zapisuje PNG tylko do lokalnego wyjścia budowy, pod ścieżkami, których szukają modele moda.

| Część (Java `Part`) | Plik w modzie | Liczba |
|---|---|---|
| drzwi góra/dół, klapa, znak, wiszący znak, półka | `assets/polishforests/textures/block/<gatunek>_<część>.png` | 6 × 15 = 90 |
| ikony drzwi, znaku, wiszącego znaku, łodzi, łodzi ze skrzynią | `assets/polishforests/textures/item/<gatunek>_<część>.png` | 5 × 15 = 75 |
| tła edytora znaku i wiszącego znaku | `assets/polishforests/textures/gui/signs/<gatunek>.png`, `.../hanging_signs/<gatunek>.png` | 2 × 15 = 30 |
| tekstury bytów łodzi i łodzi ze skrzynią | **nie da się umieścić** | 2 × 15 = 30 |

Razem 195 z 225 tekstur. Obejmuje to wszystkie 165 tekstur, których brakowało modelom. Przy wyliczonych tłach
znaki (stojące, ścienne, wiszące i wiszące ścienne) dostają `"wood_type": "polishforests:<gatunek>"`, więc edytor
znaku pokazuje tło gatunku zamiast dębowego. Tekstur bytów łodzi nie ma gdzie dać: mod treści nie deklaruje
własnych typów łodzi (typy bytów kopiują tylko `minecraft:snowball`). Łodzie z moda stawiają więc dębową łódź
szablonu z dębową teksturą wanilii. Zrobi to dopiero mod natywny. Tych tekstur generator nawet nie liczy. Jeśli mod
ma już własny plik w danym miejscu, zostaje on (tak jak własna tekstura z paczki zasobów w Javie). Brak tekstury
bazowej w plikach gracza zostawia teksturę brakującą i trafia do raportu.

**Tylko lokalnie.** Wyliczone tekstury to przekolorowane tekstury Mojanga. Dlatego:

- nigdy nie trafiają do repozytorium (budowa z wyliczaniem odmawia wyjścia w repozytorium poza ignorowanym
  `rust/target`), nie są commitowane ani publikowane;
- wyjście jest oznaczone: plik `LOCAL-ONLY-DO-NOT-DISTRIBUTE.txt` obok folderu moda i w nim, komentarz i dopisek
  w opisie w `horizon-mod.toml` (widać go w Options > Mods), ramka na początku raportu i komunikat w konsoli:
  „contains textures derived from your own Minecraft files - do not distribute”;
- do udostępnienia moda trzeba zbudować go bez `--vanilla-jar`/`--vanilla-assets` (albo z `--no-derive`); każdy
  gracz liczy wtedy tekstury ze swojej kopii gry;
- testy nie używają żadnego obrazu wanilii. Złoty test karmi Javę i Rust tymi samymi syntetycznymi obrazami.

**Złoty test.** `rust/golden/regen-wood.sh` (uruchamiać przez narzędzie slotów) kompiluje `javac` kopię dwóch
czystych klas (`WoodPartTexture`, `PlanksTexture`) w `rust/golden/build/wood/` razem z
`rust/golden/java/wood/WoodTextureDump.java`. Wynik zapisuje do `rust/crates/pf-content/tests/golden/wood_parts.txt`:
tabelę gatunków z `WoodSet.java`, części, skróty 225 wyników na deterministycznych obrazach syntetycznych (w tym
pasek animacji desek i łódź ze skrzynią dzieloną z łodzią), cztery pełne obrazy 16×16, `derive` na wszystkich
2^24 kolorach dla dwóch gatunków oraz przebiegi `wood`, `luminance` (bity), `tone` i `ramp`. `tests/wood_golden.rs`
odtwarza te same obrazy w Rust i porównuje: wszystko równe bit w bit. `tests/wood_parts.rs` przenosi testy z
`WoodPartTextureTest`.

Liczby z 2026-12-09: 450 bloków (398 z przedmiotem), 35 innych przedmiotów (od 2026-12-22 z 4 jajami spawnu), 450 blockstate'ów, 2197 modeli bloków,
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
na szablonie `apple` z jedzeniem 2/0,4, łodzie na `oak_boat` i `oak_chest_boat`. 4 jaja spawnu to zwykłe przedmioty na szablonie `paper`: mod treści nie
ma typów żywych bytów, więc użycie jaja obsługuje mod natywny (bez niego jajo nic nie robi).

## Luki: co dołoży mod natywny

1. **Tekstury pochodne.** Rozwiązane lokalnie przez D-RH4 (sekcja wyżej): z `--vanilla-jar`/`--vanilla-assets`
   brakuje już tylko 30 tekstur bytów łodzi, bo łodzie z moda są dębowymi łodziami szablonu. Własne typy łodzi da
   dopiero mod natywny. Bez flagi 165 tekstur modeli zostaje brakujących, jak wcześniej.
2. Pory roku. Mod natywny robi fazy runa, zrzucanie i odrastanie liści oraz sezonowy kolor listowia biomu
   (`02-adapter.md`, sekcje o R6). Zostaje granica Horizon: kolor liści osobno dla gatunku i cząstki opadających
   liści (silnik nie ma haków na barwę bloku ani cząstki z modu treści).
3. Zachowania bloków. Mod natywny robi wzrost sadzonek w drzewa planera (także po mączce kostnej), dojrzewanie i
   zbiór borówek, okorowywanie i przerzedzanie pni siekierą. Zostają granice kształtu bloku w modzie treści: ramiona
   pni do sąsiadów, leżące nabiegi (tu przybliżone pudełkiem pnia), podpora chmielu, a także cząstki mrówek.
4. Generacja świata (R5), fauna (R7) i reguły dźwięków otoczenia są w modzie natywnym. Bez niego mod treści daje
   same bloki i przedmioty, a jaja spawnu nic nie robią.
5. Kolory mapy drewna są według gatunku (od 2026-12-22): pień i nabieg mają kolor kory, pień okorowany kolor
   gołego drewna, w zestawie drewna blok „drewno" ma kolor kory, a kłoda, deski i wyroby kolor gołego drewna
   (tabele `mapping::TRUNK_BARK`, `TRUNK_BARE`, `WOOD_SET_TRUNKS`, test `the_wood_map_colors_are_javas` porównuje
   je z `TreeTrunk.java`, `StrippedTrunk.java` i `WoodSet.java`). Granica: kłoda w Javie ma dwa kolory (goły przekrój
   na stojącej, kora na leżącej), a blok modu treści jeden, więc bierze kolor stojącej.
   Tło edytora znaków jest dębowe tylko w budowie bez tekstur pochodnych.
   Palność, kompost i paliwo zależą od tego, czy Horizon kopiuje wiersze szablonu (niesprawdzone).

Pominięte wejścia (szczegóły w raporcie): `worldgen` i tagi biomów (R5), `sereneseasons` (obca przestrzeń nazw),
atlasy `derived_*` (kod klienta Javy), GeckoLib i tekstury bytów (R7), cząstki, ikony Fabric, typy wymiarów, wariant
żaby (Horizon go nie czyta; żabę trawną robi mod natywny, `02-adapter.md` sekcja 35, a jej tekstura idzie z
`textures/entity`).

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
   - pień z ekwipunku stoi w grubości domyślnej (`radius=4`) i ma węższy obrys niż pełny blok;
   - przy budowie z `--vanilla-jar`: drzwi, klapy, znaki, wiszące znaki i półki każdego gatunku oraz ich ikony i ikony
     łodzi mają kolor drewna gatunku (nie fioletowo-czarną teksturę brakującą), a edytor znaku pokazuje tło
     gatunku; łódź postawiona na wodzie jest dębowa (tak ma być: patrz D-RH4);
   - `polishforests.hmod` z taką budową zostaje u Ciebie (opis moda w Options > Mods ma dopisek „LOCAL BUILD”).
5. Jeśli mod się nie załaduje, Horizon pokazuje powód na czerwono w wierszu moda (Options > Mods) i w logu. Ten
   tekst trzeba przekazać dalej.
