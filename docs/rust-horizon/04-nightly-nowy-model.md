# Port na Horizon: przejście na Nightly 2026-12-06 (R9)

Stan na 2026-12-23. Ten dokument opisuje, dlaczego warstwa po stronie gry jest pisana od nowa i jak.
Wcześniejszy projekt adaptera (`02-adapter.md`) dotyczy Horizon `62e533e` i zostaje jako zapis historii.

## 1. Co się zmieniło

- **Wersja gracza.** W launcherze zainstalowany i wybrany jest `nightly-2026-12-06-11cd443`
  (commit `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`, oficjalne repozytorium `horizon-rust/horizon`).
  Druga zainstalowana wersja, `nightly-2026-11-22-f1bb66f`, należy do instancji „Modded horizon” z innym modem;
  tej instancji nie ruszamy.
- **Źródła.** `rust/.horizon` wskazuje teraz na `11cd443` (pobrane z oficjalnego repozytorium, tylko do odczytu).
  Stare źródła `62e533e` leżą obok w `rust/.horizon-target/src-62e533e` jako odniesienie.
- **Model modów natywnych jest inny.** W `62e533e` pakiet wstrzykiwał funkcje do źródeł gry i cała gra była
  budowana od nowa. W `11cd443`:
  - mod natywny to osobny crate z `impl mod_api::Hooks`, kompilowany obok gotowej gry (gra nie jest przebudowywana);
  - jeden pakiet zawiera treść (`assets/`, `data/`) i kod (`Cargo.toml`, `src/`), opisany w `horizon-mod.toml`;
  - generator świata ma publiczne API: `ChunkGenerator`, `BiomeSource`, `DensityFunctionType`, typy świata jako
    pliki `worldgen/world_preset` w danych moda;
  - łatanie kodu gry („droga natywna”: `[[native.mixin]]`, `[[native.module]]`, `[[native.bridge]]`) działa tylko
    na funkcjach crate'a gry `horizon_client::game`. W `horizon_world` nie ma ani jednej funkcji oznaczonej jako
    wymienialna, więc dawnego modułu w `horizon_world::worldgen::generator` nie da się już wstawić.
- **Licencja Horizon** to teraz LGPL-3.0-or-later (w `62e533e` było MIT). Mod zależy tylko od `horizon-mod-api`
  i nie zawiera kodu Horizon; nadal niczego z Horizon nie kopiujemy.

Szczegółowe notatki z odczytu źródeł (z numerami linii) są poza repozytorium, w folderze notatek sesji:
`horizon-11cd443-worldgen-api.md`, `horizon-11cd443-gameplay-api.md`, `horizon-11cd443-packaging.md`.

## 2. Decyzje (moje, do zmiany przez użytkownika)

- **D-RH6: tylko publiczne API modów, bez łatania kodu gry.** Powody:
  - kod na publicznym API da się kontrolować typami lokalnie (`cargo check` względem `horizon-mod-api`
    ze źródeł), lekko i bez budowania klienta; pomocników drogi natywnej sprawdza wyłącznie budowa launchera,
    którą uruchamia tylko gracz;
  - pakiet bez tabel `[native.*]` nie jest przywiązany do wewnętrznych nazw jednej wersji gry.
- **D-RH7: generator jako `ChunkGenerator` moda z etapami wanilii.** Teren, gleby, okrywa i dekoracja (drzewa,
  rośliny) są zapisywane dokładnie, blok po bloku, jak dotąd. Alternatywa (teren jako funkcja gęstości w
  `minecraft:noise`) dałaby daleki teren i jaskinie szumowe, ale materiały tylko przez reguły powierzchni w JSON
  i żadnej własnej dekoracji na wątkach generacji, czyli utratę gleb i drzewostanów moda.
- **D-RH8: dekoracja „na żądanie”.** API pozwala generatorowi pisać tylko we własnym chunku i nie daje odczytu
  sąsiadów. Dlatego dla chunka C generator liczy w pamięci dekorację dziewięciu chunków wokół C (każdą na
  czystym terenie z modelu) i zapisuje te bloki, które wypadają w C. Wynik jest deterministyczny i nie zależy
  od kolejności generacji. Różnica wobec Javy: drzewo przy granicy nie widzi drzew sąsiedniego chunka.
- **D-RH9: fauna zostaje na ciałach wanilii z własnym umysłem i rysowaniem.** Własne typy bytów istnieją tylko
  jako kopie kilku szablonów (kot, papuga, wieśniak, wędrowny handlarz, wilk, zombie), bez krowy, świni, królika
  i żaby, i bez własnego rozmiaru.

## 3. Co tracimy względem portu na `62e533e` (do odzyskania osobno)

| Rzecz | Powód | Możliwa droga |
| --- | --- | --- |
| Daleki teren (LOD) w świecie „Poland” | generator moda nie dostaje próbnika dalekiego terenu | droga natywna: własny próbnik w `make_streaming`; albo prośba do Horizon |
| Jaskinie wanilii pod lądem (ich kształt, wodonośce i jeziora podziemne), biomy jaskiniowe, pasma siarki | wypełnianie terenu jest nasze, API nie daje gęstości wanilii | zamiast nich własne jaskinie moda (decyzja użytkownika z 2026-12-24, §11); biomów jaskiniowych i siarki nie ma |
| Grunt wyrównany pod strukturami (`StructureGround`) | generator nie zna kawałków struktur przy wypełnianiu | brak drogi publicznej |
| Struktury naziemne w biomach leśnych (wioski tajgowe, dwór leśny, obozy, ruiny szlaku, posterunek w lesie) | gra stawia struktury po zapisaniu drzew i czyta wysokość razem z koronami, więc ulice wioski leżałyby na drzewach; generator nie może oczyścić miejsca | tagi `has_structure` w pakiecie zostawiają tym strukturom tylko biomy otwarte (łąka, pole, wrzosowisko, wydmy…); powrót, gdy API da etap po strukturach |
| Skrzynia bonusowa w świecie „Poland” | gra pomija ją, gdy mod sam wskazał punkt startu | brak (albo rezygnacja z własnego punktu startu) |
| Osobny typ świata „Default + Polish Forests”, kępy drzew moda na równinach wanilii, zwierzęta przy generacji w chunkach wczytanych z zapisu | region biomów dotyczy wszystkich nowych światów wanilii, a mod sadzi tylko we własnych biomach (§8) | prośba do Horizon o listę cech biomu zależną od typu świata |
| Typ świata moda na serwerze dedykowanym z `level-type` | serwer zna tylko typy wbudowane; SDK tej wersji ma serwer tylko dla Linuksa x86-64 | świat utworzony w grze jednoosobowej i skopiowany na serwer, albo paczka danych z `dimension/overworld.json` |
| Sezonowe modele runa, gałązki i opadanie liści na liściach wanilii | API nie ma modelu zależnego od miejsca i pory roku, a bloków wanilii mod nie przejmuje | brak drogi publicznej (§7) |

## 4. Układ kodu

- `rust/crates/pf-core`, `rust/crates/pf-horizon-place`: bez zmian (czysta logika, testy złote).
- `rust/crates/pf-horizon-mod`: nowy crate moda (haki, generator, bloki, fauna) na `mod_api`. Poza workspace,
  bo potrzebuje `rust/.horizon`; sprawdzany osobno.
- `rust/crates/pf-content`: buduje część treści pakietu (bloki, zasoby, dane), teraz także biomy i typy świata
  w danych moda.
- Pakiet dla launchera (folder moda) składa `pf-content build --native` (moduły `worldgen.rs` i `native.rs`).
  Reguły pakietu: zależność od API dokładnie jako `.horizon/sdk/api/crates/horizon-mod-api`, żadnych ścieżek poza
  folder moda, bez `[workspace]` i skryptów budowy, pod `src/` tylko pliki `.rs`. Dlatego trzy crate'y repozytorium
  stają się w folderze jednym: `pf-core` i `pf-horizon-place` jako moduły `pf_core` i `place`, a każdy
  `include_str!` jest zastąpiony treścią pliku. Bez dodatkowych crate'ów launcher pobiera tylko część `api` SDK
  i nie potrzebuje pliku `Cargo.lock`.
- `rust/crates/pf-horizon-mod/check-package.sh` buduje ten folder i sprawdza typy spakowanego kodu względem API
  z `rust/.horizon` (bez gry i bez launchera).
- `rust/horizon-bundle/`, `rust/crates/pf-horizon`: stara warstwa dla `62e533e`, usunięta z gałęzi 2026-12-23
  (jest w historii gita do commita „Port the fauna to Horizon's mod API”). Jej projekt i opis zachowań zostaje
  w `02-adapter.md`.

## 5. Kolejność prac (R9)

1. R9-1: szkielet crate'a moda i lokalna kontrola typów względem API.
2. R9-2: generator „Poland” (teren, biomy siedlisk, dekoracja na żądanie), typy świata, wysoki świat.
3. R9-3: bloki (ticki, mączka kostna, siekiera, borówki), pory roku, dźwięk lasu, komendy, konfiguracja, F3.
4. R9-4: fauna.
5. R9-5: lasy moda w światach wanilii (region biomów zamiast typu „Default + Polish Forests”).
6. R9-6: pakiet dla launchera, instrukcja pierwszej gry, usunięcie starej warstwy.

Nic z tego nie było uruchomione w grze. Budowę natywną i zgodę na kod natywny wykonuje wyłącznie gracz.

## 6. Generator „Poland” na API modów (R9-2): jak jest zrobiony

- **Rejestracja.** Dla każdej skali osobny generator i osobne źródło biomów o tym samym identyfikatorze co typ
  świata: `polishforests:poland` (1:1) i `polishforests:poland_gameplay`. Jeden typ funkcji gęstości
  `polishforests:terrain` z polami `scale` i `value` (`density` albo `surface_level`).
- **Typy świata** to pliki `data/polishforests/worldgen/world_preset/*.json` w danych moda i wpis w tagu
  `minecraft:normal`. Typ wymiaru (zakres budowy −64…2031 albo −64…767) i ustawienia szumu są wpisane w plik
  typu świata, bo Horizon nie czyta ich z danych moda. Router szumu wskazuje na naszą funkcję gęstości, więc
  wysokość terenu, którą gra czyta poza generatorem (struktury, punkt startu), zgadza się z modelem.
- **Etapy wanilii:** struktury i cechy włączone, reguła powierzchni i drążenie wyłączone (powierzchnię i gleby
  pisze generator; Java też nie używa drążenia wanilii).
- **Biomy.** 38 biomów moda trafia do danych moda z listami cech przyciętymi do tego, co Horizon umie postawić:
  cechy wanilii (rudy, geody, lochy) i `polishforests:deep_lava_lake` (zbudowana z typów wanilii). Odpadają
  wszystkie cechy o własnych typach (stawia je generator) oraz `minecraft:freeze_top_layer` (zamarzanie liczy
  generator z klimatu Polski). Cecha, której gra nie umie zdekodować, uniemożliwia otwarcie świata, dlatego
  żadne pliki `worldgen/feature` z własnymi typami nie są dołączane.
- **Bloki.** Przy rejestracji mod prosi o powietrze, materiały terenu i własne bloki (nieznana nazwa odrzuca mod
  przy starcie, więc lista jest pewna). Pełną tablicę bloków czyta przed startem serwera.
- **Rozpoznanie świata.** Horizon podaje modowi zakres budowy i ziarno poziomu, ale nie jego generator. Świat
  „Poland” jest rozpoznawany po zakresie budowy (żaden poziom wanilii nie ma 2096 ani 832 bloków wysokości).
- **Punkt startu** nowego świata: pierwsza sucha kolumna modelu na spirali wokół (0, 0), jak w Javie.
- **Opcje świata** (ekran *Customize* Javy: skala regionów, rolnictwo, udział lasów gospodarczych, okrywa luźna,
  Tatry): nowy świat bierze je z `config/polishforests-common.toml` i zapisuje w swoim zapisie, w folderze danych
  moda (`horizon-mod-data/polishforests/world-options.toml`, razem z wersją generatora). Świat otwierany ponownie
  czyta własny plik, więc zmiana konfiguracji nie zmienia istniejącego świata. Plik jest czytany w haku
  `level_load` pierwszego poziomu serwera: zapis jest wtedy otwarty, a żaden chunk nie jest jeszcze generowany.
  Opcja `caves` włącza albo wyłącza własne jaskinie moda (§11). Świat innego typu nie dostaje pliku.
- **Jaskinie** są własne moda: tunele i komory z własnych wzorów, suche, z lawą na dnie świata (§11).

## 7. Bloki w działającym świecie (R9-3)

Zachowanie sadzonek, liści, borówek i siekiery jest w czystym module `pf-horizon-place/src/live.rs` nad cechą
`LiveLevel`, która mówi nazwami bloków i właściwościami (bez identyfikatorów stanu gry), i jest testowane na
poziomie trzymanym w mapie. Po stronie gry części bloków (`BlockPart`) tylko podają mu poziom z haka.

**Barwy pór roku** (`pf-horizon-mod/src/seasons.rs`, krzywe w `pf-horizon-place/src/season/`). Liście każdego
gatunku moda idą własną krzywą barw Javy (`FoliageCurve`): blok liści ma źródło barwy
(`register_block_tint_sources`), które liczy kolor z gatunku, fazy drzewa (`phase`), suchych liści (`marcescent`)
i surowego koloru liści biomów wokół bloku (własny resolver `register_color_resolvers`, mieszany przez grę jak
kolory wanilii). Borówka i orlica mają sezonową barwę nad surowym kolorem trawy. Biomy moda nie zmieniają już
koloru liści z porą roku (tak było w R6b-2, gdy Horizon nie miał barw na blok); liście wanilii w biomach moda
zostają zielone, jak w Javie.

Gra przebudowuje siatki sekcji tylko wtedy, gdy zmienił się kolor biomu. Przy zmianie kroku barw (36 razy w roku)
mod prosi o ponowne pobranie kolorów biomów i oznacza krok w najniższych bitach koloru suchych liści swoich biomów
(różnica do 7/255 na kanał, niewidoczna). To wymusza przebudowę, a przebudowa pyta źródła barw od nowa.

**Gołe gałązki.** To, czy blok liści jest bezlistny, wynika z gatunku, fazy drzewa i suchych liści, czyli z samego
stanu bloku. Mod ukrywa takie stany przed budową siatki (`block_render_visibility`, pytane od nowa przy zmianie
kroku barw) i dorysowuje w siatce sekcji sześcian gałązek gatunku (`add_section_geometry`): tekstura
`<gatunek>_twigs`, barwa gałązek gatunku, bez cieniowania, światło z sąsiedniego bloku, obrót tekstury losowany
z pozycji (`pf-horizon-place/src/season/twigs.rs`). Java podmienia model; wynik jest ten sam, tylko obrót przy
danym bloku jest inny. Suche liście młodych dębów, grabów i buków zostają.

**Opadanie liści** (`pf-horizon-mod/src/leaf_fall.rs`). Blok moda nie ma w Horizon taktu animacji (szablon go nie
przekazuje), więc liście moda same z siebie nie opadają wcale. Mod co takt okna losuje bloki wokół gracza tak, jak
gra robi to dla swoich bloków (667 w zasięgu 16 i 667 w zasięgu 32), i dla liścia moda dodaje cząsteczkę liścia
z szansą Javy (`LeafFall.chance`: nic w lecie, coraz więcej jesienią, rzadki suchy liść zimą, rzadka igła)
w barwie, którą blok właśnie ma. Bez kropli wody z liści w deszczu.

**Grona jarzębiny.** Nakładka owoców Javy (`template_fruit_overlay`: sześcian o 0,1 piksela większy od bloku)
jest dorysowana w siatce sekcji nad tymi blokami liści jarzębiny, które niosą owoce (22% pozycji, ta sama funkcja
pozycji co w Javie), od połowy sierpnia niedojrzałe, od września dojrzałe, także na gołych gałązkach. Ściana
nakładki wystająca poza sekcję jest rysowana przez sąsiednią sekcję, bo kwadrat musi leżeć w swojej sekcji.

Czego nie ma, bo API nie daje modelu zależnego od miejsca i pory roku: sezonowych modeli runa (zawilec bez
kwiatów i schowany pod ziemią, kwiaty borówki; ich fazy zależą od miejsca, nie od stanu) i liści konwalii. Liście wanilii w świecie „Poland” zostają jak
w grze bez moda (Java daje im gałązki i sezonowe opadanie).

## 8. Lasy moda w światach wanilii: region biomów (R9-5)

W Javie i w porcie na `62e533e` typ świata „Default + Polish Forests” podmieniał lasy wanilii na drzewostany
moda wewnątrz generatora gry. Publiczne API `11cd443` nie pozwala zrobić tego tylko w jednym typie świata.
Użytkownik wybrał 2026-12-23 **regiony biomów** (`declare_biome_region`) zamiast modyfikatora biomów i zamiast
odłożenia sprawy. To inny efekt niż w Javie:

- nie ma osobnego typu świata. Region dotyczy każdego nowego zwykłego świata (generator `minecraft:noise` z
  układem biomów wanilii) utworzonego z zainstalowanym modem. Świat „Poland” go nie ma, bo ma własne źródło biomów;
- Horizon dzieli świat na obszary szerokie na ok. 512 bloków. Każdy obszar należy do jednego regionu. Region moda
  ma wagę 10, tyle co układ wanilii, więc dostaje około połowy obszarów;
- w obszarze moda ląd to osiem siedlisk leśnych moda (grąd, las mieszany, buczyna niżowa, bór mieszany, bór
  świeży, świerczyna górska, buczyna górska, ols). Lasy wanilii zostają w obszarach wanilii, obok;
- teren, jaskinie, rudy i struktury są wanilii. Morza, rzeki, plaże, równiny i szczyty w obszarze moda to biomy
  wanilii;
- stary świat dostaje region tylko wtedy, gdy gracz wybierze w *Edit World* „Use Installed Biome Regions”. Świat
  zapisany z regionem pyta przed otwarciem, gdy moda brakuje.

**Punkty klimatu** (`pf-horizon-place/src/regions.rs`, własna tabela): pudełka w pięciu parametrach klimatu
(temperatura, wilgotność, kontynentalność, erozja, „weirdness”), które się nie nakładają i pokrywają każdy
klimat. Granice pasm są takie jak w wanilii, żeby siedlisko trafiało na ten rodzaj terenu, który wanilia daje
danemu klimatowi. Test sprawdza na siatce, że każdy klimat ma dokładnie jeden punkt.

**Biomy w paczce:** osiem biomów regionu dostaje rzeźbiarzy wanilii (jaskinie i kaniony), bo w świecie wanilii
pochodzą one z listy biomu. W świecie „Poland” etap rzeźbienia jest wyłączony, więc tam nic się nie zmienia.

**Sadzenie** (`pf-horizon-mod/src/regions.rs`, `regions_world.rs`; czysta część w
`pf-horizon-place/src/regions_planting.rs` i `vanilla_forests.rs`). Biomy moda nie mają w paczce cech z drzewami,
bo gra nie umie postawić cech moda, więc chunk przychodzi z generatora jako goła trawa. Mod sadzi go na serwerze:

1. `chunk_load` z `new` tylko zapisuje chunk do kolejki. Reszta dzieje się w `level_tick_post` Overworldu, z
   budżetem czasu na takt (3 ms sortowania, 8 ms sadzenia, co najmniej jeden krok każdego rodzaju).
2. Sortowanie: kilka kolumn generatora (`terrain_surface`) mówi, czy chunk ma w ogóle biom moda. Jeśli nie, mod
   o nim zapomina. Dlatego biomy wanilii i światy bez regionu zostają nietknięte.
3. Chunk z biomem moda dostaje znacznik w swoich zapisanych danych (załącznik `polishforests:planting`) i czeka,
   aż załaduje się osiem sąsiadów, bo korony sięgają do nich. Znacznik przeżywa wyjście z gry.
4. Sadzenie: siedliska dziewięciu chunków z kolumn generatora, kody biomów w promieniu 96 bloków dla mieszania
   lasów (czytane z generatora, także z chunków niezaładowanych), kopia bloków 48×48 kolumn jednym odczytem,
   czysta dekoracja (gleba, drzewostan, runo, szron i śnieg, mrowiska) do tej kopii i jeden zapis hurtowy
   `edit_blocks`.
5. Kolumna, w której wysokość załadowanego chunka różni się od wysokości z generatora, nie dostaje niczego: tam
   coś postawiono albo wykopano po terenie (kawałek struktury, drzewo wanilii z sąsiedniego biomu, jezioro, wylot
   jaskini).

**Fauna i komendy** (`fauna.rs`, `commands.rs`, `region_search.rs`, czysta część w
`pf-horizon-place/src/commands/region.rs`). Świat jest „światem regionu”, gdy nie jest światem „Poland” i mod
zobaczył w nim biom siedliska: przy sortowaniu chunków albo w próbie co 100 taktów (wyszukiwanie biomu gry w
promieniu 2048 bloków od gracza; w świecie bez regionu gra odmawia od razu). Do tego czasu fauna jest wyłączona.

- Fauna: zwierzęta przy generacji przychodzą razem z lasem, po posadzeniu chunka. Chunk wczytany z zapisu ich
  nie dostaje (jak w starej warstwie). Spawner, umysły, głosy, łupy, jajka i żaby czytają biom poziomu.
- `here`: biom pod graczem, klimat punktu, a w biomie moda linia siedliska.
- `find biome <siedlisko>` i `find sea|river|beach`: przez wyszukiwanie biomów gry, rozłożone na takty (do 4 ms
  na takt, limit 60 s). Morze, rzeka i plaża to stała lista biomów wanilii.
- `find anthill`: z planu mrowisk, na wątku z własną kopią lasu; takt doczytuje ziemię po 1024 kolumny. Przy
  braku lasu w pobliżu pełny promień 2000 bloków może nie zmieścić się w 60 s.
- `find zone`, `find stand`, `elevation`, `highest`: stałe odmowy, jak w Javie. `list` działa wszędzie.

**Znane różnice i braki:**

- las pojawia się chwilę po chunku, nie razem z nim (gracz może zobaczyć gołą trawę, zanim wyrosną drzewa);
- równiny w obszarze moda to zwykłe `minecraft:plains` bez kęp drzew moda. Gra nie mówi, czy równina leży w
  obszarze moda, więc mod nie rusza żadnego biomu wanilii;
- linii siedliska w F3 nie ma (jak w Javie w typie „Default + Polish Forests”). Dźwięk lasu, kolory pór roku
  i zachowanie bloków moda (opadanie liści, owoce) zależą od biomu i bloku, więc działają też w biomach regionu;
- teksty komend `vanilla_here` i `vanilla_absent` nazywają region biomów: pakowacz podmienia je w plikach
  językowych paczki (`pf-content/src/worldgen.rs`, `REGION_TEXTS`); reszta tekstów jest z Javy;
- chunk posadzony w późniejszej grze widzi pnie sąsiadów jako kolumny bez gleby, więc układ drzew przy tej
  granicy może się lekko różnić od sadzenia w jednej grze;
- temperatura z wysokością (szron i śnieg) jest policzona według wzoru wanilii, bez porównania z grą;
- koszt nie jest zmierzony: odczyt 221 184 bloków i jeden zapis na posadzony chunk, krok sadzenia nie jest
  dzielony i może przekroczyć 8 ms.

## 9. Fauna na publicznych hakach (R9-4)

Zwierzęta moda to nadal ciała wanilii (krowa, świnia, królik, papuga) z gatunkiem i stanem w nazwie własnej
(D-RH9). Umysł i reguły są w czystym module `pf-horizon-place/src/fauna/`; po stronie gry są dwa pliki:
`pf-horizon-mod/src/fauna.rs` (serwer) i `fauna_draw.rs` (okno).

| Rzecz | Jak jest zrobiona | Czego nie ma |
| --- | --- | --- |
| Tick umysłu | `level_tick_post` Overworldu świata „Poland”, raz na tick gry; migawka graczy i ciał z rejestru identyfikatorów (wejście i wyjście z poziomu, przegląd co 100 ticków) | upadek, ostatni cios, blokada wieku i śmierć śledzi mod, bo API ich nie podaje |
| Polecenia umysłu | przywołanie, nazwa, stop, spojrzenie, skok, wiek, pchnięcie, lot, przeniesienie, usunięcie, dźwięk, blok | marsz: `move_to` szuka i idzie w jednym wywołaniu, więc ciało idzie do pierwszego miejsca, do którego jest ścieżka |
| Cele wanilii | zdejmowane przy wejściu do poziomu, po przywołaniu i co 20 ticków (zostaje tylko pływanie); atrybuty gatunku ustawiane na ciele | nawigacja po ziemi dla papugi (sójka skacze krótkimi lotami) |
| Rysowanie | `render_living_pre` rysuje model GeckoLib z `fauna::geo` i odwołuje rysowanie ciała wanilii | cień, płomienie i smycz zwierzęcia (znikają razem z ciałem wanilii) |
| Tabliczki z nazwą | `render_name_tag` chowa nazwy ciał moda i żab trawnych | |
| Spawn | chunk świeżo wygenerowany (`chunk_load` z `new`) trafia do kolejki umysłu; runda spawnera i znikanie są w ticku | spawn tylko w świecie „Poland” |
| Jaja spawnu | `use_item_on_block`: zwierzę dorosłe, jajo zużyte poza trybem kreatywnym | jajo na wodzie, na spawnerze i w dozowniku; tryb przygodowy |
| Interakcje | `entity_interact` zjada kliknięcia wiadrem, siodłem, znacznikiem, ciastkiem, nasionami i karmą ciała | lista karmy jest stała (paczki danych jej nie zmienią) |
| Przemiany i łupy | `living_conversion_pre` odwołuje przemianę (piorun), `living_drops` czyści łup ciała wanilii | |
| Żaba trawna | znakowanie nowych żab w siedlisku, runda spawnera, rechot moda zamiast rechotu wanilii | tekstura żaby trawnej (rejestr wariantów żaby czyta tylko warianty wanilii) |
| Rozmiary | `entity_size` daje pudełka sójki i wiewiórki po stronie serwera | pudełko po stronie okna zostaje wanilii |
| Spis | `/polishforests fauna [promień]` | |
| Dźwięk lasu | skrzek sójki z dźwięku lasu alarmuje zwierzęta | działa tylko tam, gdzie serwer jest w tym samym procesie |
| Przełączniki | `forest_fauna` i `boar_rooting` w `config/polishforests-common.toml` | |
| Stada wanilii przy generacji | w świecie „Poland” mod sam losuje stada z listy `creature` biomu (lisy, wilki, króliki, zwierzęta gospodarskie) dla każdego nowego chunka, z ziarnem dekoracji chunka i regułami miejsca wanilii (grunt z tagu gatunku, światło, miejsce na pudełko); czysta część w `fauna/packs.rs`; wyłącza je tylko reguła gry `spawn_mobs` | wspólnych danych stada (młode jako drugi i dalszy członek), sprawdzania innych bytów |

Dokumentacja Horizon pokazuje też mod treści z własnym typem zwierzęcia (`template` i `attributes`). Prawdziwe
typy dałyby prawdziwe jaja spawnu, rozmiary i brak stanu w nazwie; szablonów jest jednak tylko kilka (kot, papuga,
wieśniak, wędrowny handlarz, wilk, zombie), więc sarna i dzik nie mają na czym stanąć. To możliwa dalsza praca.

## 10. Stan R9 (2026-12-23)

| Krok | Stan |
| --- | --- |
| R9-1 szkielet i kontrola typów | zrobione (`check-package.sh`) |
| R9-2 generator „Poland”, typy świata, punkt startu | zrobione; przegląd względem źródeł Horizon bez błędu blokującego; struktury naziemne tylko w biomach otwartych |
| R9-3 bloki, pory roku, dźwięk lasu, komendy, F3, konfiguracja, opcje nowego świata | zrobione |
| R9-4 fauna | zrobione (tabela w §9) |
| R9-5 lasy moda w światach wanilii | zrobione regionem biomów (decyzja użytkownika, §8), z fauną i komendami w biomach regionu |
| R9-6 pakiet, instrukcja, usunięcie starej warstwy | pakiet i instrukcja zrobione; stara warstwa usunięta z gałęzi |
| R9-8 jaskinie | własne jaskinie moda w świecie „Poland” (§11), z porostem świecącym i źródłami wanilii |
| R9-7 odzyskane po R9-5 | stada zwierząt wanilii przy generacji w świecie „Poland” (§9), barwy liści na gatunek, sezonowe barwy runa, gołe gałązki, grona jarzębiny i sezonowe opadanie liści (§7), teksty komend dla regionu (§8) |

Wszystko sprawdzone kontrolą typów względem API `11cd443` i testami czystych modułów. Nic nie było uruchomione
w grze: lista założeń do potwierdzenia jest w kodzie pod znacznikiem „In game:” i w `03-pierwsza-gra.md`.

## 11. Jaskinie w świecie „Poland”: własne wzory moda (R9-8)

**Dlaczego nie jaskinie wanilii.** Java buduje jaskinie z funkcji gęstości wanilii (ser, spaghetti, makaron,
filary, wejścia), które bierze z rejestru gry po identyfikatorach, i z wodonośca wanilii. Na publicznym API Horizon
`11cd443` tej drogi nie ma:

- generator moda (`build_terrain`) dostaje tylko chunk; nie może policzyć funkcji gęstości z rejestru ani routera;
- własny typ funkcji gęstości nie może brać innych funkcji jako wejścia;
- hak `data_pack_files` tylko dokłada pliki, niczego nie czyta, a rejestry paczek danych, które mod czyta, to tylko
  jego własne;
- etap drążenia wanilii (`carvers`) działa po naszym wypełnieniu i po naszych drzewach: zostawiałby wiszące drzewa
  i przecinał koryta rzek, a bez wodonośca zalewałby wszystko poniżej poziomu morza.

Wpisanie wzorów i stałych jaskiń wanilii do kodu odpada, bo to dane Mojanga. Użytkownik wybrał 2026-12-24 własne
jaskinie moda zamiast czekania na API Horizon.

**Jak są zbudowane** (`pf-horizon-place/src/own_caves.rs`, wpięte w `build_terrain` po terenie, przed obiektami):

- **Tunele.** Dwa pola szumu 3D (fala 56 bloków, w pionie spłaszczona do 0,7). Blok jest tunelem tam, gdzie oba pola
  są blisko zera. Szerokość zmienia się z miejscem (szum 2D), tunele zwężają się ku powierzchni.
- **Komory.** Trzecie pole szumu 3D (fala 72 bloki, w pionie 0,5). Komora jest tam, gdzie pole jest wysokie, nie
  płycej niż 24 bloki pod wierzchem. W głąb, do 90 bloków, komory są coraz większe i częstsze.
- **Okrywa.** Górne 10 bloków gruntu zostaje zamknięte. Otwiera je tylko pole wejść (szum 2D, około 3% powierzchni
  lądu), a w strefie wejścia tunele do 40 bloków głębokości są szersze. Pomiar na 1 km² świata w skali gry
  (ziarno 20260523): jaskinie zajmują 2,3% gruntu (0,5% w górnych 16 blokach, około 3% od 80 bloków w dół),
  wejścia są w 14 chunkach, razem 521 kolumn.
- **Obszary bez jaskiń.** Pole obfitości (szum 2D, fala 420 bloków) wygasza jaskinie na części lądu.
- **Woda.** Jaskinie są suche. Strop pod dnem każdej wody (4 bloki, z sąsiednimi kolumnami) zostaje z Javy, więc
  jaskinia nie przebija rzeki, jeziora ani morza. Na dole świata, do 10 bloków nad dnem, wydrążone bloki to lawa.
  Najniższe 5 bloków nad dnem zostaje nietknięte.
- **Kras Tatr.** W wapieniu tunele są szersze, komory częstsze, a wejść jest więcej (ta sama miara krasu co w Javie).
- **Wykończenie** jak w Javie: strop z piasku staje się piaskowcem, ze żwiru kamieniem, a dno otwartego szybu pod
  trawą albo bielicą dostaje ten sam blok wierzchni.

Pola szumu są próbkowane na siatce co 4 bloki, wyrównanej do świata, i interpolowane. Każdy blok zależy tylko od
ziarna i położenia, więc chunki łączą się bez szwów w dowolnej kolejności generacji. Koszt: około 1 ms na chunk.

**Dekoracja.** Plan chunka niesie jaskinie tylko tam, gdzie otwierają grunt (`ChunkPlan::caves`). Siedliska
dostają z nich kolumny otwarte (`cave_opened`, jak w Javie), więc na otworze nic nie rośnie, a planowanie obiektów
widzi w otworze powietrze. Jaskinie pod okrywą liczy dopiero generator, bo żaden obiekt ich nie widzi.

**Cechy wanilii w jaskiniach.** Biomy w paczce zachowują trzy cechy Javy z grupy `cave/`: porost świecący, źródła
wody i źródła lawy. Paczka niesie ich kopie bez bramki `polishforests:caves` (to modyfikator moda, którego Horizon
nie zdekoduje). Stawia je etap cech wanilii, który czyta już wydrążony chunk.

**Czego nie ma:**

- kształtu jaskiń Javy (to inne wzory) i jaskiń makaronowych, filarów, kanionów;
- wodonośców: nie ma podziemnych jezior ani zalanych jaskiń, woda pojawia się tylko ze źródeł;
- biomów jaskiniowych wanilii (bujne, naciekowe, siarkowe, głęboki mrok) i pasm siarki, więc także starożytnych
  miast: reguła biomów Javy czyta klimat wanilii, którego API nie daje;
- jaskiń w funkcji gęstości terenu, którą czytają struktury wanilii: kopalnia albo wioska nie wie o jaskini;
- pozostałych cech `cave/` Javy (podziemne jeziora lawy z odstępem od wód, magma pod wodą, skamieliny): mają
  modyfikatory moda.

**Do potwierdzenia w grze:** czy etap cech wanilii stawia porost i źródła w naszych jaskiniach (zależy od mapy
wysokości chunka po `build_terrain`), czy lawa na dnie stoi, czy wejścia wyglądają naturalnie i czy jest ich tyle,
ile trzeba. Liczby (szerokość tuneli, udział wejść, okrywa) to stałe na początku `own_caves.rs`.
