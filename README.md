# Polish Forests (dawniej „Przyrodniczo zgodne lasy”)

<p align="center"><img src="docs/logo/logo_horizontal.png" alt="Polish Forests" width="640"></p>

**Polish Forests** is a Fabric mod for Minecraft 26.3 that generates a procedural Poland: the Baltic coast, outwash plains, moraine uplands with lakes and bogs, river valleys, the foothills, the Beskids and the Tatras. Every column of the world gets a habitat from Polish phytosociology, and the habitat decides the biome, the soil and the plants.

## For players

- **Three world types.** *Poland (1:1 Scale)* has real distances and heights; *Poland (Gameplay Scale)* has smaller landscapes and lower mountains for normal play. *Default + Polish Forests* keeps vanilla terrain, caves and structures, but no biome there plants vanilla trees: the mod's trees grow in their place, and all 18 forest types of the mod occur in it (`/locate biome` does not find the ten added in 1.1; use `/polishforests find biome`). Its *Mod Soils* option (on by default) lays the full soils of the mod there without changing the shape of the terrain.
- **38 habitat biomes**, among them **18 forest types**, with **21 tree species** of the mod (Scots and stone pine, spruce, fir, larch, birch, oak, sessile oak, aspen, hornbeam, linden, beech, ash, Norway maple, sycamore, elm, black and gray alder, white willow, poplar, rowan) and three shrubs. Trees are built of thin trunk blocks and have roots, seasonal leaves and saplings. **15 new kinds of wood** (oak, birch and spruce keep the vanilla wood) have a full set: planks, stairs, doors, signs, shelves, boats and more.
- **Forest floor:** ground flora, mosses, leaf litter, deadwood and windthrows, red wood ant mounds in pine forests. In the *Poland* worlds some managed stands are clear-cuts, plantations in rows or young thickets.
- **Animals and sounds:** four new animals (roe deer, wild boar, red squirrel and Eurasian jay) and the common frog, a new variant of the vanilla frog that the mod also spawns by forest waters; boars, roe deer and squirrels drop raw meat that can be cooked, and boars are neutral but strike back when hit (game rule `polishforests:boar_aggression`); birdsong and other forest sounds. All sounds are synthesized, none is a recording.
- **Seasons:** with [Serene Seasons](https://modrinth.com/mod/serene-seasons) (optional) or the built-in calendar. A new world starts in late spring.
- **Rivers, coast and mountains:** meandering rivers with oxbow lakes, beaches, dunes, cliffs and lagoons, caves as in vanilla, and the Tatras with tarns, waterfalls and scree.
- **Commands:** `/polishforests list` and `here` for everyone; `find <target>`, `find biome|zone|stand <id>` (stands include clearcut, plantation and thicket), `fauna`, `elevation` and `highest` for operators (the target names are listed in the Polish section "W grze" below).
- **Needs** Minecraft 26.3, Fabric Loader 0.19.5+, Java 25, [Fabric API](https://modrinth.com/mod/fabric-api) 0.161.0+, [GeckoLib](https://modrinth.com/mod/geckolib) and [SmartBrainLib](https://modrinth.com/mod/smartbrainlib), on both client and server. Optional: Serene Seasons, [Snow Under Trees](https://modrinth.com/mod/snow-under-trees) (snow under tree crowns in winter; the modpack ships it as 1.7.1 with Serene Seasons 26.1.2.0.12, and with Serene Seasons older than 26.1.2.0.11 use its version 1.7), [FallingTree](https://modrinth.com/mod/fallingtree) or [Tree Harvester](https://modrinth.com/mod/tree-harvester) (fell a whole tree with one cut; see the table of dependencies below).
- **Known limits:** start a new world after updating (in a world made with an earlier version, newly generated chunks can show a seam against the old ones; caves, thin loose cover and the Tatras are only in worlds made with 1.0 or later). New forests are heavier to draw and to generate: [Sodium](https://modrinth.com/mod/sodium), [Lithium](https://modrinth.com/mod/lithium) and [C2ME](https://modrinth.com/mod/c2me-fabric) are recommended, and the gameplay scale suits weaker computers. Keep the render distance at 12-24 chunks (with Nvidium, far above 32 chunks leaves holes in the terrain) and use Distant Horizons for distant views. Dedicated servers and Iris have not been tested yet, and Distant Horizons only in an automated test (see the known issues in `CHANGELOG.md`).

Code: MIT. Art, models and sounds: CC BY 4.0. Source and issues: [GitHub](https://github.com/SernikNaZimno/Polish-Forests-Mod). The rest of this file is the developer documentation, in Polish.

## Stan

Wersja 1.1.0 (przygotowanie, grudzień 2026; zmiany w `CHANGELOG.md`): drzewa moda we wszystkich biomach świata „Domyślny + polskie lasy” i wszystkie 18 typów lasu w nim, osika i dąb bezszypułkowy, zręby, uprawy i młodniki w lesie gospodarczym, mięso dzika, sarny i wiewiórki, umiarkowana agresja dzików, opcja „Gleby moda” w świecie „Domyślny + polskie lasy”. Wersja 1.0.0: świat Polski w skali 1:1 i skali rozgrywki z Tatrami, jaskiniami wanilii, 38 biomami, 18 typami lasu z drzewostanem planera (z typami składu wydzieleń gospodarczych i modrzewiem z DR1), 19 gatunkami drzew moda (w 1.1.0: 21), 15 rodzajami nowego drewna z pełnym zestawem wyrobów, runem, mchami, martwym drewnem, porami roku, czterema nowymi zwierzętami (sarna, dzik, wiewiórka, sójka) i żabą trawną (wanilia) ze spawnerem moda oraz dźwiękami lasu. Typy świata: „Polska (skala 1:1)”, „Polska (skala rozgrywki)” i „Domyślny + polskie lasy”. Kod i teksty w grze są po angielsku (polski jako tłumaczenie), dokumentacja po polsku. Licencja: kod na MIT, grafika i inne zasoby na CC BY 4.0 (niżej). Plan i decyzje są w katalogu `docs` (stan kroków: `docs/BRIEF.md`, plan wydania 1.1: `docs/07-wersja-1-1.md`).

## Dokumentacja

| Plik | Zawartość |
|---|---|
| `docs/00-decyzje-do-podjecia.md` | decyzje projektowe, podjęte i otwarte |
| `docs/01-architektura.md` | architektura i kamienie milowe |
| `docs/02-wydajnosc.md` | pomiary wydajności, zalecana paczka modów i ustawienia |
| `docs/03-m2-biomy.md` | plan kamienia milowego M2: biomy, strefy nadwodne, piętra, gleby, temperatura |
| `docs/06-wersja-1-0.md` | plan wydania 1.0 |
| `docs/07-wersja-1-1.md` | plan wydania 1.1 i stan jego partii |
| `docs/modrinth/` | opis strony Modrinth i instrukcja publikacji |
| `docs/research/` | raporty badawcze: geografia, lasy, fauna, klimat, technika |
| `docs/m1/` | podglądy modelu krajobrazu i zrzuty ekranu z gry po M1 |
| `docs/rzeki-i-morze/` | podglądy i zrzuty po etapie rzek, dolin i morza |
| `docs/m2/` | podglądy siedlisk M2, udziały biomów i stref, pomiary bazowe |

## Wymagania

- JDK 25 lub nowszy (projekt kompiluje się z `--release 25`, np. zainstalowanym JDK 26).
- Gradle nie jest potrzebny, bo projekt zawiera wrapper.

## Polecenia

Wszystkie polecenia uruchamia się w katalogu projektu. Gradle sam używa JDK wskazanego w `gradle.properties` przez `org.gradle.java.home`, niezależnie od domyślnej Javy w systemie. Na innym komputerze trzeba tam wpisać ścieżkę do własnego JDK 25 lub nowszego.

```bash
./gradlew build
```

Kompiluje mod i uruchamia testy jednostkowe modelu krajobrazu. Gotowy plik jest w `build/libs`.

```bash
./gradlew fastTest    # szybkie testy (bez klas oznaczonych @Tag("slow")), ok. 1 min
./gradlew test        # wszystkie testy oprócz pomiaru kosztu, w 3 równoległych procesach
./gradlew costTest    # pomiar kosztu SampleCostTest, sam w jednej JVM
```

Zasady pracy, testy i skrypt `tools/dev/run-tests` (ponowne użycie wyników przy niezmienionym drzewie) opisuje `docs/BRIEF.md`.

```bash
./gradlew landscapePreview
```

Renderuje model krajobrazu do `build/preview/*.png` bez uruchamiania gry i wypisuje statystyki nachyleń gór.

```bash
./gradlew runClientGameTest -Pgametest=all
```

Uruchamia prawdziwego klienta i testy w grze, a zrzuty ekranu zapisuje do `build/run/clientGameTest/screenshots`. Zamiast `all` można podać `ui` (ekran opcji i komendy), `performance` (porównanie z wanilią), `views` (przegląd krajobrazów), `stages` (czasy etapów generacji chunka), `climate` (temperatura i śnieg w obu skalach), `habitats`, `vegetation`, `present_day` (siedliska, roślinność i tryb „dzisiejsza Polska”), `determinism` (ten sam świat z tego samego ziarna) albo `ecotones` (zrzuty granic biomów, tylko z nazwy). Dopisek `-Psites=beach,cliff` ogranicza widoki do wybranych miejsc (nazwy w `PolandWorldClientGameTest`).

```bash
python tools/build_mrpack.py
```

Po `./gradlew build` buduje zalecaną paczkę modów `.mrpack` w `build/distributions`.

```bash
./gradlew runClient
```

Uruchamia grę w trybie deweloperskim. Z flagą `-Poptimization` dołącza mody z zalecanej paczki, z `-PtreeFelling=fallingtree` albo `-PtreeFelling=treeharvester` mod do ścinania całych drzew (krok G1; test w grze: `./gradlew runClientGameTest -Pgametest=slice -Psites=felling -PtreeFelling=…`).

```bash
python tools/art/generate.py   # albo ./gradlew generateArt
./gradlew checkArt
```

Tekstury bloków powstają proceduralnie w `tools/art` (przepisy gatunków, palety ze zdjęć CC0 i z domeny publicznej, lint stylu), a modele zwierząt GeckoLib (`.geo.json`, animacje, tekstury i jaja przyzywające) w `tools/fauna` (opis gatunku w centymetrach, podgląd z kodu: `python tools/fauna/sheet.py`). Dźwięki (pejzaż lasu i głosy zwierząt) syntetyzuje `tools/sound` (przepisy w Pythonie z NumPy, kodowanie do OGG Vorbis: `./gradlew generateSound`; `./gradlew checkSound` porównuje pliki z generatorem po zdekodowaniu i sprawdza manifest licencji). `generateArt` zapisuje je do `src/main/resources/assets/polishforests/` razem z `CREDITS.md`, a `checkArt` sprawdza, czy pliki w repozytorium są dokładnie tym, co dają generatory, i czy przechodzą lint i walidator. Oba zadania potrzebują Pythona 3.10+ z Pillow i NumPy (`pip install pillow numpy`) i nie wchodzą do `build`; inny interpreter wskazuje `-Ppython=<ścieżka>`.

## W grze

Świat tworzy się na zakładce „Świat”. Do wyboru są dwa typy świata „Polska” (niżej) i trzeci, „Default + Polish Forests” (`polishforests:default_polish_forests`, po polsku „Domyślny + polskie lasy”): teren, jaskinie, budowle i biomy wanilii, a zamiast lasów, tajg i bagien wanilii lasy moda.

| Typ świata | Krajobrazy | Wysokości | Dla kogo |
|---|---|---|---|
| Poland (1:1 Scale), po polsku „Polska (skala 1:1)”, `polishforests:poland` | rzeczywiste, makroregiony ok. 64 km | 1:1 do ok. 900 m, Rysy na Y 2000 | wierność i dalekie wyprawy |
| Poland (Gameplay Scale), po polsku „Polska (skala rozgrywki)”, `polishforests:poland_gameplay` | ok. 1,4 km, ok. 2 razy więcej niż biom wanilijny | obniżone proporcjonalnie, Rysy na Y ok. 690 | zwykła gra, słabszy komputer |

Przycisk „Dostosuj” otwiera opcje generowania: skalę, rozmiar regionów, tryb krajobrazu, udział lasów gospodarczych, pokrywę osadów (cienka: na nizinach 4–10 bloków gleby, piasku albo gliny nad kamieniem, domyślna; realistyczna: dziesiątki bloków, jak w światach sprzed tej opcji), jaskinie (jak w zwykłym Minecrafcie, domyślnie włączone; światy sprzed tej opcji są bez jaskiń) i Tatry (domyślnie włączone). W świecie „Domyślny + polskie lasy” ten przycisk ma jedną opcję, „Gleby moda” (domyślnie włączona): pełne gleby moda pod jego lasami i na otwartym terenie bez zmiany kształtu terenu; wyłączona zostawia tylko wierzchni blok, jak w 1.0. Na serwerze dedykowanym opcja jest zawsze włączona.

| Komenda | Działanie |
|---|---|
| `/polishforests find <target>` | najbliższy krajobraz lub forma terenu z klikalnymi współrzędnymi |
| `/polishforests list` | klikalna lista celów `find` w grupach (krajobrazy, piętra górskie, wody, wybrzeże, formy terenu, Tatry, szczegóły Tatr, dno lasu) oraz biomów i stref |
| `/polishforests find biome <biom>`, `find zone <strefa>`, `find stand <typ>` | najbliższe siedlisko (np. `oak_hornbeam_forest`, `fresh_pine_forest`), strefa (np. `bare_rock`) albo wydzielenie gospodarcze danego typu składu (`birch`, `pine_planted`, `spruce_planted`) lub stadium młodego (`clearcut`, `plantation`, `thicket`; tylko świat „Polska”) |
| `/polishforests find anthill` | najbliższe mrowisko rudnicy w borze; we wczytanym chunku kopiec, który tam stoi, w niewczytanym pozycja z planu (po teleporcie ponowne `find anthill` wskaże stojący kopiec) |
| `/polishforests elevation <from> <to>` | najbliższy teren o wysokości w przedziale, w m n.p.m. |
| `/polishforests highest [radius_km]` | najwyższy punkt w okolicy |
| `/polishforests here` | krajobraz, wysokość, podłoże, wody i formy terenu pod graczem |
| `/polishforests fauna [radius]` | zwierzęta moda i wanilii w promieniu (domyślnie 64 bloki) według gatunku i stanu |

Komendy `find`, `elevation`, `highest` i `fauna` wymagają uprawnień operatora (poziom 2; `fauna` od 1.0, V1-d4), `list` i `here` są dla wszystkich.

### Zwierzęta i dźwięki lasu

Zwierzęta moda żyją w lasach moda w obu typach świata „Polska” i w „Default + Polish Forests”, w obu skalach (zwierzęta zawsze w naturalnej wielkości) i obu trybach roślinności. Pojawiają się przy generacji chunka i ze spawnera fauny wokół graczy, w gęstości ok. 20–50 razy większej niż w polskich lasach (inaczej gracz prawie by ich nie spotkał); znikają tylko dalej niż 128 bloków od gracza, nigdy z imieniem ani na smyczy. Zwierzęta wanilii (wilk, lis, królik, żaba) zostają w lasach bez zmian. Sarna, dzik, wiewiórka i sójka mają jaja przyzywające.

| Zwierzę | Gdzie i jak żyje |
|---|---|
| Sarna (`polishforests:roe_deer`) | wszystkie lasy, najwięcej grądy, łęgi i bory mieszane; rytm dnia (żer o świcie i zmierzchu, odpoczynek w gęstwinie), latem pojedynczo albo z koźlętami, zimą w grupach, futro i parostki według pory roku; ucieka przed graczem ze szczekiem i alarmuje inne zwierzęta |
| Dzik (`polishforests:wild_boar`) | lasy liściaste i mieszane, łęgi i olsy (tarzanie w błocie przy wodzie); watahy z lochą i warchlakami, odyńce pojedynczo, rytm nocny; locha z młodymi najpierw szarżuje ostrzegawczo bez obrażeń, a na gracza bliżej niż 2,5 bloku naprawdę; uderzony dorosły dzik oddaje 1–2 ciosy i ucieka, a w obronie warchlaka każdy dzik uderza raz; ryje buchtowiska |
| Wiewiórka pospolita (`polishforests:red_squirrel`) | bory i lasy mieszane, świerczyny, rzadziej grądy; wspina się po pniach i skacze między koronami, żeruje z szyszką, zimą z pędzelkami na uszach |
| Sójka (`polishforests:eurasian_jay`) | grądy, buczyny i lasy mieszane, rzadziej bory; lata pod koronami, siada na gałęziach, jesienią chowa żołędzie; skrzeczy na widok gracza i płoszy sarny i dziki |
| Żaba trawna | wariant żaby wanilii (`polishforests:common_frog`) przy wodzie w olsach, łęgach i przy kałużach w lasach; zimą spawner nie dodaje żab |

Pejzaż dźwiękowy lasu: śpiew ptaków (zięba, kos, rudzik, bogatka, sosnówka, mysikrólik, kukułka), bębnienie i głos dzięcioła, pohukiwanie puszczyka nocą, skrzek sójki; o świcie i zmierzchu gęściej, zimą ciszej. Do tego szczek sarny, chrząkanie i chrapnięcie dzika i rechot żaby trawnej. Wszystkie dźwięki są syntezowane przez `tools/sound` (bez nagrań), z napisami po angielsku i polsku; głośność reguluje suwak „Otoczenie/Środowisko”.

| Reguła gry | Domyślnie | Działanie |
|---|---|---|
| `polishforests:forest_fauna` | `true` | zwierzęta moda (spawn przy generacji i spawner); wyłączona: nowe się nie pojawiają, istniejące zostają |
| `polishforests:boar_aggression` | `true` | dziki oddają atak (1–2 uderzenia gracza, który uderzył dzika lub zwierzę z jego watahy, a w obronie warchlaka jedno; potem ucieczka), locha z warchlakami po ostrzeżeniu szarżuje na zbyt bliskiego gracza; wyłączona: zachowanie jak w 1.0, bez ataków; na *Peaceful* dziki nie atakują |
| `polishforests:boar_rooting` | `true` | dziki ryją buchtowiska (płaty ziemi gruboziarnistej i ukorzenionej); wyłącza je też `mob_griefing false` |
| `polishforests:forest_ambience` | `true` | pejzaż dźwiękowy lasu (zwierzęta zostają) |

### Drewno, łodzie i mrowiska

Gatunki drzew moda z własnym drewnem mają pełny zestaw wyrobów: kłody, drewno, okorowane pnie, deski, schody, płyty, płoty, furtki, płyty naciskowe, przyciski, drzwi, klapy, półki, tabliczki i tabliczki wiszące, łodzie i łodzie ze skrzynią (w zakładkach i książce receptur obok wyrobów wanilii). Tekstury desek i wyrobów z nich gra liczy przy wczytywaniu zasobów z tekstur wanilii (przebarwienie), więc w modzie nie ma pikseli Minecrafta.

Mrowiska rudnicy (kopce z igliwia, 1–2 bloki wysokości) stoją na skrajach borów, w lukach i w widnych starych borach, w lesie mieszanym rzadko. Łopata zbiera je warstwami, stawiane warstwy rosną jak śnieg, mrowisko się pali; za dnia od kwietnia do października po kopcu chodzą mrówki.

Do M2-9 komendy i cele miały polskie nazwy (`/polskielasy znajdz <cel>` itd.); zestawienie dawnych nazw jest w `docs/01-architektura.md`, sekcja 14.

Cele:
- krajobrazy: outwash_plain, moraine_plateau, old_glacial_plain, foothills, beskids, sea, coastland;
- piętra górskie: lower_montane, upper_montane;
- wody i mokradła: river, lake, tunnel_valley_lake, kettle_pond, peatland, stream, headwaters, oxbow_lake, lagoon, river_mouth;
- wybrzeże morskie: beach, coastal_dunes, cliff;
- formy terenu: river_valley, valley_slope, tunnel_valley, inland_dunes, end_moraine, ridge, summit, mountain_pass, mountain_valley;
- Tatry (w światach z Tatrami): tatra, high_tatra, western_tatra, podhale, tatra_foreland, foreland_gorge, cirque, u_valley, tarn, pinnacle, gully, scree, moraine, snow_patch;
- szczegóły Tatr: karst_spring, cave_mouth, waterfall, shepherd_hut (szałasy tylko w trybie „dzisiejsza Polska”);
- dno lasu: anthill.

Rzeki meandrują zależnie od spadku terenu, zostawiają starorzecza i uchodzą do morza. Wybrzeże ma plaże, klify, wydmy i zalewy.

Informacje o krajobrazie są też na ekranie F3.

## Zależności

| Mod | Wersja | Status |
|---|---|---|
| Fabric API | 0.161.0+26.3 | wymagany |
| GeckoLib | 5.5.7 | wymagany |
| SmartBrainLib | 2.0.3 | wymagany |
| Serene Seasons (+ GlitchCore) | 26.1.2.0.12 (+ 26.3.0.0.3) | opcjonalny, bez niego działa własny kalendarz |
| FallingTree | 26.3-26.3.0.4 | opcjonalny, ścina całe drzewo jednym cięciem (w paczce `.mrpack` jako opcjonalny) |
| Tree Harvester (+ Collective) | 26.3.0-10.3 | opcjonalny, ścina całe drzewo jednym cięciem (w kucki) |
| Snow Under Trees (+ Forge Config API Port) | v1.7.1 (+ 26.3.1) | opcjonalny, śnieg pod koronami drzew zimą (w paczce `.mrpack`); 1.7.1 wymaga Serene Seasons 26.1.2.0.11+, ze starszym Serene Seasons tylko 1.7 |

Nowy świat zaczyna się późną wiosną (maj). Własny kalendarz moda ma 12 dni gry na podsezon. Z Serene Seasons ten sam start i długość roku daje plik `config/sereneseasons/seasons.toml` z `starting_sub_season = 3` i `sub_season_duration = 12` w sekcji `[time_settings]`; paczka `.mrpack` go zawiera (`tools/modpack/config/`).

Mody do ścinania całych drzew (krok G1): FallingTree i Tree Harvester ścinają drzewa moda po grafie „rodziców” cienkich pni (klasa zgodności ładowana tylko z modem, bez twardej zależności): całe drzewo z gałęziami i nabiegami, bez sąsiednich drzew, krzewów i korzeni w gruncie; martwe drewno (kłody, wykroty) — po jednym bloku. Odcięte liście moda opadają same w ciągu 1–3 s, liście trzymane przez sąsiednią koronę zostają. FallingTree domyślnie nie ścina drzew większych niż 100 bloków drewna, a drzewa moda mają ich do ok. 360: zalecana konfiguracja `tools/modpack/config/fallingtree.json` (w paczce `.mrpack`) podnosi limit do 2048, zrzuca łup w miejscu cięcia i zmniejsza zużycie siekiery (0,2 na blok). Tree Harvester nie ma limitu; zużywa 1 punkt siekiery na blok drewna (w jego konfiguracji `loseDurabilityModifier` można to zmniejszyć) i sadzi sadzonkę u podstawy. Grube drewno daje kłody, cienkie gałęzie patyki; drągowina — także drzewo wyrosłe z sadzonki moda — daje same patyki, bez kłód (`docs/00` G.25 G1-j, pytanie do CP-C). Wyniki testu w grze: `docs/04-pionowy-wycinek.md`, „Stan po G1”.

Snow Under Trees (krok F3 planu 1.0): mod kładzie śnieg pod liśćmi z tagu `minecraft:leaves`, schodząc przez liście i `minecraft:logs` do gruntu; liście, cienkie pnie, nabiegi i kłody moda są w tych tagach. Hak zgodności (`SnowUnderTreesSnowMixin`, ładowany tylko z modem) nie pozwala mu zastąpić śniegiem bloku moda: runo i ściółka zostają (bez haka zima z Serene Seasons zamieniłaby je w śnieg, a odwilż w powietrze), śnieg leży na gołej ziemi, trawie i mchu między roślinami. W biomach moda mod nie dodaje śniegu przy generowaniu świata (żaden nie ma temperatury poniżej 0,15), więc wygenerowany świat się nie zmienia.

## Licencja

Kod (Java, skrypty budowania, narzędzia, w tym `tools/art` i `tools/fauna`) jest na licencji MIT (`LICENSE`). Zasoby moda, czyli tekstury, modele, animacje i dźwięki w `src/main/resources/assets/polishforests/` i `src/main/generated/assets/polishforests/`, są na licencji Creative Commons Uznanie autorstwa 4.0 (CC BY 4.0, `LICENSE-assets`): można je wykorzystywać i przerabiać, także w innych modach i paczkach zasobów, z podaniem autorstwa („Polish Forests by SernikNaZimno” z odnośnikiem do repozytorium). `CREDITS.md` wymienia źródła zewnętrzne (zdjęcia CC0 i z domeny publicznej, z których mierzono same kolory palet) i opisuje dźwięki, wszystkie syntetyzowane przez `tools/sound`, bez nagrań. Mod nie zawiera plików Minecrafta: do tekstur i modeli wanilii odwołuje się tylko po identyfikatorach, a tekstury desek i wyrobów z drewna moda (drzwi, klapy, półki, tabliczki, łodzie) liczy klient gry z tekstur wanilii gracza przy wczytywaniu zasobów, więc nie są plikami moda ani nie obejmuje ich licencja zasobów. Obie licencje są też w pliku moda (`LICENSE_polishforests`, `LICENSE-assets_polishforests`, `CREDITS_polishforests.md`).

## Logo

Znak: liść dębu szypułkowego z wyciętym w nerwach świerkiem, na pniu w kolorze kory sosny. Pliki w `docs/logo/` (logo poziome i pionowe, na jasne i ciemne tło, bez hasła; znak w SVG), ikona moda w `src/main/resources/assets/polishforests/` (16–512 px; 16 i 32 px rysowane ręcznie jako pixel art). Źródła: `tools/logo/` (`python tools/logo/build.py`, czcionka Bahnschrift z Windows).
