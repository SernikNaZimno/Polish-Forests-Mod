# Port na Horizon: pierwsza gra (instrukcja dla użytkownika)

Grę, launcher, logowanie i zgodę na kod natywny obsługuje wyłącznie użytkownik. Agent niczego tu nie uruchamia
(dokumentacja Horizon: „trusting native code is the player's decision, never an agent's”).

## 1. Wersja Horizon i instancja

Mod jest zrobiony dla **`nightly-2026-12-06-11cd443`** (commit `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`), czyli
wersji zainstalowanej i wybranej w Twoim launcherze. Pakiet przypina dokładnie ten commit.

Instancji „Modded horizon” (na `nightly-2026-11-22-f1bb66f`, z innym modem) nie zmieniamy. Polish Forests dostaje
**osobną instancję**:

```
horizon-launcher instance create "Polish Forests"
```

```
horizon-launcher instance version "Polish Forests" nightly-2026-12-06-11cd443
```

To samo da się zrobić w oknie launchera (nowa instancja, wybór wersji).

## 2. Miejsce na dysku

W tej wersji Horizon gra nie jest przebudowywana: launcher kompiluje sam mod obok gotowej gry. Nasz pakiet używa
tylko API modów, więc launcher pobiera dwie małe części SDK (`runtime` i `api`, razem kilkadziesiąt MB) i, jeśli
jeszcze ich nie ma, własne narzędzia Rust (ok. 1,7 GB). Przy drugim modzie natywnym na tym komputerze narzędzia
najpewniej już są.

Nasze pliki budowy w `rust/target` i `rust/.horizon-target` (kilka GB na D:) można usuwać, odtworzą się.

## 3. Folder moda

Jeden folder zawiera wszystko: bloki i tekstury, dane świata (typy świata, biomy) i kod. Z katalogu `rust/`:

```
cargo run -p pf-content --release -- build --repo .. --native --vanilla-jar <ścieżka do Twojego minecraft-client.jar 26.3>
```

Wynik: folder `rust/target/horizon-mod/polishforests/` (`horizon-mod.toml`, `Cargo.toml`, `src/`, `assets/`,
`data/`) i raport `rust/target/horizon-mod/pf-content-report.md`.

- Z flagą `--vanilla-jar` folder zawiera tekstury drewna wyliczone z Twoich plików Minecrafta (drzwi, klapy,
  znaki, półki). Taki folder jest **tylko do własnego użytku**: nie wysyłaj go nikomu i nie publikuj.
- Bez tej flagi mod też działa, ale te tekstury będą brakujące (fioletowo-czarne).
- Szczegóły części z blokami: `01-mod-tresci.md`.

## 4. Budowa i start (uruchamiasz sam)

```
horizon-launcher native-build "<pełna ścieżka do rust\target\horizon-mod\polishforests>" --instance "Polish Forests" --trust-native-code
```

Flaga `--trust-native-code` oznacza Twoją zgodę na uruchomienie kodu moda z Twoimi uprawnieniami. Tej decyzji
agent nie podejmuje i tego polecenia nie uruchamia.

Potem gra z tej instancji:

```
horizon-launcher play --instance "Polish Forests"
```

Jeśli budowa albo start się nie powiedzie, wklej w czacie komunikat launchera albo końcówkę logu. Kod był
sprawdzany tylko kontrolą typów względem API tej wersji Horizon (`rust/crates/pf-horizon-mod/check-package.sh`),
nigdy w grze, więc pierwsza próba najpewniej coś pokaże.

Po każdej zmianie w repozytorium: punkt 3 i 4 od nowa.

## 5. Co sprawdzić w grze

Kolejność od rzeczy, bez których reszta nie ma sensu. Przy każdym punkcie wystarczy „działa” albo opis, co widać
(zrzut ekranu, linia z logu). Opis funkcji i znane różnice wobec Javy: `02-adapter.md` (numer sekcji w nawiasie;
to projekt starszej warstwy, ale zachowania są te same). Co jest zrobione inaczej w tej wersji Horizon:
`04-nightly-nowy-model.md`.

Najważniejsze są punkty A i B: jeśli świat się nie tworzy, reszty nie ma jak sprawdzić.

**A. Start i tworzenie świata**

- Gra startuje z modem. Jeśli launcher albo gra odrzuca mod, potrzebny jest dokładny komunikat (np. „requested
  unknown block ...” oznacza nazwę bloku, której gra nie zna).
- W wyborze typu świata są dwa typy moda: *Poland (1:1 Scale)* i *Poland (Gameplay Scale)*.
  Typu *Default + Polish Forests* nie ma: lasy moda w zwykłych światach daje region biomów (punkt G).
- Świat *Poland (Gameplay Scale)* się tworzy i gracz staje na lądzie, nie w morzu.
- Jeśli świat się nie otwiera z komunikatem o cechach, których gra nie umie postawić („asks for features the
  game cannot place”), potrzebna jest nazwa cechy z komunikatu.

**B. Świat *Poland (Gameplay Scale)*: teren**

- Teren, gleby, rzeki i jeziora, wybrzeże. Tatry sięgają powyżej Y 319 i mają wodospady (§13).
- Drzewostany różnych siedlisk, runo, martwe drewno, korzenie, mrowiska, głazy narzutowe (§10, §16).
- Śnieg i lód na wierzchu w górach (§14). F3 pokazuje biomy `polishforests:...` (§15).
- Rudy, geody i lochy pod ziemią są (stawia je gra z list biomów).
- Jaskinie (własne moda, `04-nightly-nowy-model.md` §11): pod lądem są tunele i komory, suche, na samym dole
  świata z lawą. Na powierzchni wejścia są rzadkie (kilkanaście na kilometr kwadratowy): opisz, jak wygląda wejście
  i czy przy nim nie wiszą drzewa ani runo. Pod rzeką, jeziorem i morzem jaskinia nie przebija dna. W jaskiniach
  powinien być porost świecący i gdzieniegdzie źródło wody albo lawy: napisz, czy są. Granice chunków w jaskini nie
  powinny być widoczne. Jeśli jaskiń jest za dużo, za mało albo są za ciasne, napisz: to kilka stałych.
- Struktury wanilii: wioski są tylko w biomach otwartych (łąka, pole, wrzosowisko), bo w lesie gra stawiałaby je
  na koronach drzew. Sprawdź, czy wioska stoi na ziemi. Grunt pod nią nie jest wyrównywany: opisz, jak to wygląda.
  Kopalnie i komnaty prób pod ziemią są wszędzie.
- Zwierzęta wanilii (krowy, owce, lisy) stoją stadami w części nowych chunków: szczegóły w punkcie E.
- Daleki teren (poza zasięgiem chunków): w tej wersji generator moda nie daje dalekiego terenu, więc horyzont
  może być pusty albo inny niż blisko. Opisz, co widać.
- Granice chunków: czy korony drzew przechodzą przez granicę bez ucięcia i czy nie ma pustych pasów.
- Wydajność: czy teren ładuje się płynnie przy locie (każdy chunk liczy plan dziewięciu chunków).
- Po *Re-Create* świata typ świata to nadal *Poland*.
- Opcje nowego świata: ustaw `agriculture = true` w `config/polishforests-common.toml` (folder instancji) i utwórz
  nowy świat *Poland (Gameplay Scale)*: na nizinach mają być pola i łąki zamiast samych lasów. W zapisie świata
  jest wtedy plik `horizon-mod-data/polishforests/world-options.toml`. Przywróć `agriculture = false` i otwórz
  ten sam świat: ma dalej generować pola (nowe chunki pasują do starych, bez szwu).
- Bloki moda mają tekstury (z `--vanilla-jar` także drzwi, klapy, znaki, półki).

**C. Bloki w grze (§25)**

- Sadzonka moda rośnie w drzewo moda: sama po czasie i po mączce kostnej. Jeśli wyrasta drzewo wanilii albo
  nic, to znaczy, że gra nie oddaje ticku bloku modowi: napisz, co wyrosło.
- Liście odcięte od pnia szybko opadają i zostawiają to, co liście (sadzonka, patyk), bez dźwięku łamania.
- Krzew borówki dojrzewa i daje jagody po kliknięciu pustą ręką prawym przyciskiem.
- Siekiera na pniu: zwykłe kliknięcie okorowuje, ze skradaniem ścienia pień; siekiera się zużywa, ręka macha.
  Z tarczą w drugiej ręce zwykłe kliknięcie podnosi tarczę zamiast okorowywać.
  W trybie przygodowym siekiera na pniach moda nie działa (znana różnica wobec Javy).

**D. Pory roku i dźwięk lasu (§25)**

- Kolor liści zmienia się w ciągu roku osobno dla każdego gatunku (`/time add` o kilka dni przyspiesza
  sprawdzenie): jesienią brzoza żółknie wcześniej niż dąb, buk i grab brązowieją, sosna i świerk zostają zielone
  i tylko ciemnieją zimą. Drzewa jednego gatunku nie zmieniają barwy wszystkie naraz (cztery fazy).
- Zimą (grudzień–marzec kalendarza gry) korony liściaste pokazują gołe gałązki zamiast liści; młode dęby, graby
  i buki zostają z suchymi brązowymi liśćmi. Jeśli w miejscu liści jest pusto (widać tylko pień i gałęzie),
  tekstury gałązek nie trafiły do atlasu: napisz to. Jeśli gałązki są czarne albo jaskrawe, też.
- Jarzębina od połowy sierpnia ma na części liści grona owoców (pomarańczowe, od września czerwone), także po
  zrzuceniu liści. Czy grona nie migoczą na tle liści.
- Jesienią spod koron liściastych lecą liście w barwie korony, najgęściej tuż przed zrzuceniem liści; latem nie
  lecą wcale, zimą bardzo rzadko. Czy gra nie zwalnia w gęstym lesie (mod czyta wtedy około 1300 bloków na takt).
- Borówka i orlica zmieniają odcień zieleni z porą roku; łodygi kwiatów runa mają kolor trawy, kwiaty swój.
- Jeśli liście moda są szare albo białe, źródła barw nie działają: napisz to.
- W lesie słychać ptaki w dzień i sowy w nocy. `forest_ambience = false` w pliku
  `config/polishforests-common.toml` (w folderze instancji) je wyłącza.
- Zmiana koloru liści przebudowuje widoczny teren (36 razy w roku gry): czy widać wtedy przycięcie obrazu.

**E. Fauna (§26, §30, §31, §32, §34, §35)**

Zwierzęta wanilii: w nowo wygenerowanych chunkach świata *Poland* stoją czasem stada lisów, wilków i królików
(w lesie) albo krów, świń, owiec i kur (na łąkach i polach), mniej więcej w co dziesiątym chunku. Jeśli nie ma
żadnych, napisz to; jeśli stoją w wodzie, w drzewie albo pod ziemią, też.

W tej wersji Horizon fauna działa na publicznych hakach (`04-nightly-nowy-model.md` §9). Najpierw trzy rzeczy,
od których zależy reszta:

- Czy zwierzęta w ogóle są i mają własne modele. Jeśli w lesie stoją krowy, świnie, króliki i papugi z dziwną
  nazwą, mod nie rysuje modeli: napisz to. Jeśli zwierzęta są niewidoczne, tekstura modelu nie trafiła do gry.
- Czy stoją w miejscu jak posągi, czy zachowują się jak krowa i świnia (wtedy gra nie oddała modowi celów zwierząt).
- Znane różnice tej wersji: zwierzęta moda nie mają cienia pod sobą ani płomieni, gdy się palą, i nie widać na nich
  smyczy; żaba trawna ma teksturę żaby wanilii (brak drogi do własnej); sójka po ziemi przemieszcza się krótkimi
  lotami zamiast skoków; sarna i dzik idą do pierwszego miejsca, do którego gra znajdzie ścieżkę.

- Sarny, dziki, wiewiórki i sójki są w lasach i wyglądają jak w modzie Javy (własne modele, nie krowa czy świnia).
- Uciekają przed graczem przodem do kierunku biegu, mają własne głosy, dzik ryje ziemię.
- Nie widać tabliczek z nazwą `polishforests:...` nad zwierzętami, także gdy celownik jest na zwierzęciu.
- Wiadro, pszenica, marchew, siodło i nasiona nie działają na zwierzęta moda (nie da się ich doić, rozmnażać ani
  oswoić).
  Inny przedmiot w ręce (np. miecz, blok) użyty przy zwierzęciu działa zwykle, bez dodatkowego machnięcia ręką.
- Jaja spawnu moda (zakładka *Polish Forests*): użyte na bloku w świecie moda przywołują dorosłe zwierzę, poza
  trybem kreatywnym jajo się zużywa (§31). Jajo użyte na wodzie albo na spawnerze: opisz, co się dzieje (gra może
  je potraktować jak jajo nieznanego zwierzęcia).
- Wyjście do menu i ponowne wejście do tego samego świata bez zamykania gry: zwierzęta zostają tym, czym były
  (dzik nie staje się sarną, samica samcem) (§33).
- Znacznik z nazwą nie działa na zwierzęta moda; złoty mniszek użyty na młodym zatrzymuje je w wieku młodym (§33).
- Piorun nie zamienia dzika w zombie piglina (§33).
- Po wyjściu ze świata moda i wejściu do świata płaskiego nie ma tam zwierząt moda, dźwięku lasu ani odpowiedzi
  `/polishforests here` (§31).
- `forest_fauna = false` i `boar_rooting = false` w pliku konfiguracji działają.
- Sarna i dzik (§30):
  - nie zachowują się jak krowa i świnia: nie idą za pszenicą ani marchewką, nie patrzą na gracza z bliska;
  - uciekają biegiem po ścieżce, omijają przeszkody i wodę, zmieniają kierunek co sekundę; zatrzymują się daleko
    za graczem;
  - uderzone wydają dźwięk rany i uciekają w panice; zabite wydają dźwięk śmierci i zostawiają tylko doświadczenie
    (bez skóry, wołowiny i schabu);
  - dzik ma 10 serc, sarna 5;
  - w spokoju na zmianę żerują, odpoczywają (leżą, najchętniej w krzakach) i przechodzą kawałek; nie odchodzą
    daleko od miejsca, w którym były;
  - po wejściu do wody wychodzą na brzeg;
  - dziki trzymają się w watasze: gdy przywódczyni odejdzie, reszta idzie za nią; w ucieczce biegną gęsiego;
  - dzik w lesie wilgotnym (ols, łęg) kładzie się przy wodzie i czasem zostawia błoto;
  - wiosną locha z warchlakami nie ucieka od razu: podbiega do gracza, staje, prycha, potem ucieka; nie rani;
  - po wyjściu ze świata i powrocie zwierzęta zachowują się tak samo (nie wracają do zachowań krowy i świni);
  - `/polishforests fauna` pokazuje watahę jako jedną grupę.
- Sójka (§32):
  - nie zachowuje się jak papuga: nie lata bez celu, nie siada na ramieniu, nie tańczy przy szafie grającej, nie
    naśladuje głosów, nie da się jej oswoić nasionami;
  - jest mała (trafia się ją trudniej niż papugę) i ma 2,5 serca;
  - w lesie lata pod koronami, prostymi odcinkami od gałęzi do gałęzi albo na ziemię; nie wylatuje ponad korony i
    nie przelatuje przez liście ani pnie;
  - w locie macha skrzydłami, a przy opadaniu szybuje; obraca się w stronę lotu; ląduje dokładnie na gałęzi albo
    na ziemi, bez podskoku i bez zawisania;
  - przed graczem ucieka lotem na gałąź kilkanaście bloków dalej, po drugiej stronie niż gracz, i stamtąd patrzy
    czujnie; skradającego się gracza dopuszcza bliżej (6 bloków) niż idącego (11) i biegnącego (16);
  - na otwartym polu (bez koron) nie odlatuje, tylko stoi czujnie: tak jest też w Javie;
  - w spokoju na zmianę siedzi na gałęzi, je i przelatuje kawałek; na ziemi żeruje krótkimi skokami z postojami;
    nocą siedzi na gałęzi; nie oddala się daleko od swojego miejsca;
  - jesienią (wrzesień–listopad) w lesie z dębami podnosi żołądź z ziemi, leci z nim w dziobie kilkanaście bloków
    i wciska go w ziemię; żołądź widać w dziobie tylko wtedy;
  - gdy gracz biegnie w jej polu widzenia (do 24 bloków, bez przeszkody między nimi), skrzeczy głośno, a sarny i
    dziki w pobliżu uciekają; nie skrzeczy częściej niż co 10–20 sekund ani zza ściany;
  - uderzona wydaje dźwięk rany i odlatuje; zabita wydaje dźwięk śmierci i nie zostawia piór;
  - po wejściu do wody wychodzi albo odlatuje;
  - po wyjściu ze świata i powrocie zachowuje się tak samo (nie wraca do zachowań papugi);
  - `/polishforests fauna` pokazuje stany sójki: lot, siedzenie na gałęzi, chowanie żołędzia;
  - do sprawdzenia szczególnie: czy sójka w gęstych koronach z cienkimi gałęziami znajduje trasy (od §34 plan
    liczy kształt kolizji pnia, nie cały blok) i czy lot nie szarpie (ciało przesuwa się o prędkość ustawianą co
    tick).
- Wiewiórka (§34):
  - nie zachowuje się jak królik: nie idzie za marchewką ani mniszkiem, nie zjada marchwi z grządek, nie patrzy na
    gracza z bliska, nie ucieka w panice po ziemi, gdy obok jest drzewo;
  - jest mała (pudło 0,4 × 0,45) i ma 2 serca; zabita wydaje dźwięk śmierci i zostawia tylko doświadczenie (bez
    skóry i łapki królika);
  - przed graczem ucieka do najbliższego pnia, wbiega po nim kilka bloków w górę i przechodzi na stronę odwróconą
    od gracza; skradającego się gracza dopuszcza na 4 bloki, idącego na 8, biegnącego na 12;
  - gdy gracz wejdzie wysoko obok niej (np. po sąsiednim drzewie albo słupku z bloków), wspina się wyżej albo
    skacze na sąsiednie drzewo;
  - bez drzewa w pobliżu ucieka po ziemi jak inne zwierzęta;
  - na pniu trzyma się kory przy samej powierzchni pnia, także cienkiego pnia moda: nie wisi w powietrzu obok
    i nie wchodzi w pień; nie zsuwa się, nie drga i nie spada, gdy stoi w miejscu;
  - wspina się głową w górę, schodzi głową w dół; w miejscu trzyma pozę wspinaczki bez ruchu łap;
  - w spokoju na zmianę żeruje na ziemi (krótkie przejścia z postojami, czasem wskok na leżącą kłodę; trzyma
    szyszkę w borze, orzech w lesie liściastym), wchodzi na drzewo, odpoczywa w koronie i przechodzi koronami,
    skacząc z drzewa na drzewo (do 4 bloków); przez liście przechodzi, przez pnie i gałęzie nie;
  - z drzewa schodzi po pniu, a gdy gałąź blokuje zejście, zeskakuje; upadek z korony jej nie rani;
  - uderzona na ziemi wydaje dźwięk rany i ucieka na drzewo; uderzona na pniu zostaje na nim i ucieka wyżej;
  - zrzucona z wysoka obok pnia (np. `/tp` w powietrze przy drzewie) łapie pień w locie;
  - po wejściu do wody wychodzi na brzeg;
  - po wyjściu ze świata i powrocie zachowuje się tak samo (nie wraca do zachowań królika); wiewiórka zapisana na
    pniu po powrocie spada i łapie pień albo ląduje bez obrażeń;
  - `/polishforests fauna` pokazuje stany wiewiórki: wspinaczka, na drzewie, żer i odpoczynek w koronie;
  - znane różnice: po ziemi porusza się skokami królika z krótkimi postojami (w Javie płynnie); lisy, wilki i koty
    polują na nią jak na królika;
  - do sprawdzenia szczególnie: czy dobiega do pnia skokami królika, zanim minie czas na dojście (12 sekund);
    czy na pniu nie opada i nie szarpie (ciało jest stawiane co tick); czy w liściach korony się nie dusi; czy gość
    LAN widzi ją płynnie na pniu.

- Żaba trawna (§35):
  - w olsie, łęgu albo grądzie przy wodzie od marca do października po kilku minutach widać żaby; nie mają
    tabliczki z nazwą (brązowej tekstury żaby trawnej w tej wersji nie ma, żaba wygląda jak żaba wanilii);
  - rechot to dźwięk moda, nie rechot wanilii; zranienie i śmierć brzmią jak u żaby wanilii;
  - żaba z jaja spawnu żaby i z kijanki w lesie moda też jest trawna; w świecie wanilii żaby są zwykłe;
  - przy graczu nie zbiera się więcej niż 6 żab; żaby spawnera znikają dalej niż 128 bloków od graczy;
  - żabę trawną da się nakarmić kulką szlamu i rozmnożyć; znacznik z nazwą na nią nie działa.

**F. Komendy i F3 (§19, §25)**

- `/polishforests here`, `/polishforests list`, `/polishforests find <cel>`, `find biome`, `find zone`, `find stand`,
  `elevation`, `highest`, `fauna` odpowiadają w świecie *Poland*. Wyszukiwanie (`find`, `highest`) liczy się w tle
  i odpowiada po chwili.
- Z otwartym F3 jest linia siedliska moda (tylko w grze jednoosobowej i u gospodarza LAN; na zdalnym serwerze jej
  nie ma).

**G. Zwykły świat (*Default*) z regionem biomów moda (`04-nightly-nowy-model.md` §8)**

Osobnego typu *Default + Polish Forests* nie ma. Każdy nowy zwykły świat utworzony z modem dostaje region
biomów: mniej więcej co drugi obszar szeroki na ok. 512 bloków ma na lądzie siedliska leśne moda zamiast biomów
wanilii. Lasy wanilii zostają w pozostałych obszarach.

- Nowy świat typu *Default* się tworzy i otwiera. Jeśli gra odrzuca region, w logu jest linia „Polish Forests:
  the biome region was refused” z powodem.
- Ekran F3 pokazuje w lesie moda biom `polishforests:...` (np. `oak_hornbeam_forest`, `mixed_forest`,
  `fresh_pine_forest`, `lowland_beech_forest`, `alder_carr`, `montane_spruce_forest`). Jeśli gra ma komendę
  `/locate biome`, `polishforests:oak_hornbeam_forest` powinien się znaleźć w promieniu kilku tysięcy bloków.
  Jeśli w nowym świecie nie ma żadnego biomu moda, region nie działa.
- W biomie moda rosną drzewa moda z runem, a nie goła trawa. Drzewa pojawiają się chwilę po wygenerowaniu chunka:
  ważne, ile to trwa przy szybkim locie i czy gra przy tym przycina.
- W obszarze moda morza, rzeki i plaże są pod wodą i na brzegu tam, gdzie trzeba: nie ma lasu na dnie morza ani
  plaży w środku lądu.
- Na granicy z biomem wanilii las moda rzednie, a drzewa nie rosną przez domy wsi ani w jeziorach.
- Pod biomami moda są jaskinie i rudy wanilii.
- Po wyjściu z gry i powrocie chunki na skraju wygenerowanego terenu, które były gołe, zostają posadzone, gdy
  gracz do nich podejdzie.
- Biomy wanilii (lasy, równiny) wyglądają jak w grze bez moda.
- W logu nie ma linii „Polish Forests: the forest asked for the land at ...” ani „... cannot be read”.
- Stary świat sprzed moda otwiera się bez zmian. Region dostaje dopiero po *Edit World* → *Use Installed Biome
  Regions*, i tylko w nowych chunkach.
- W biomie moda słychać dźwięk lasu, a liście drzew moda zmieniają barwę z porami roku jak w świecie *Poland*.
- `/polishforests here` w zwykłym świecie nazywa go „zwykły świat z regionem biomów polskich lasów”, nie
  „Domyślny + polskie lasy”.
- W lesie moda są zwierzęta moda (sarna, dzik, wiewiórka, sójka, żaba trawna). Przychodzą razem z drzewami, po
  posadzeniu chunka; w biomach wanilii ich nie ma.
- `/polishforests here` w lesie moda pokazuje biom, klimat i linię siedliska; w biomie wanilii tylko biom i klimat.
- `/polishforests find biome oak_hornbeam_forest`, `find river` i `find anthill` odpowiadają w ciągu minuty
  linkiem do teleportu; `find zone` i `elevation` odmawiają.
- Znane braki: linii siedliska w F3 nie ma (jak w Javie); równiny nie mają kęp drzew moda; teksty komend nazywają
  ten świat „Default + Polish Forests”.

**H. Świat *Poland* (skala 1:1)**

- Tworzy się i ładuje (zakres budowy do Y 2031). To najcięższy test pamięci i wydajności, na koniec.
