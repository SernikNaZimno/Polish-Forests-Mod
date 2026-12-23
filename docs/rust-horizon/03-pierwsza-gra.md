# Port na Horizon: pierwsza gra (instrukcja dla użytkownika)

Grę, launcher, logowanie i zgodę na kod natywny obsługuje wyłącznie użytkownik. Agent niczego tu nie uruchamia
(dokumentacja Horizon: „trusting native code is the player's decision, never an agent's”).

## 1. Miejsce na dysku

Pierwsza budowa natywna według pomiarów Horizon (docs/native-mods.md, „Cache and disk”): narzędzia Rust launchera
ok. 1,7 GB, `native/target/` ok. 2 GB, do tego źródła Horizon, skrzynki crates.io, zainstalowana gra i jej zasoby.
Zalecane: **co najmniej 20 GB wolnego** na dysku, na którym launcher trzyma swoje pliki, przed pierwszą budową.
Nasze własne pliki budowy w `rust/target` i `rust/.horizon-target` (ok. 7 GB, na D:) można w razie potrzeby usunąć,
odtworzą się przy następnej kompilacji.

## 2. Wersja Horizon: ważne

Mod natywny przypina dokładnie jeden commit Horizon. Launcher buduje go na **commicie oficjalnego Nightly lub
wydania** (Nightly mają tagi `nightly-source/<data>-<skrót>`). Obecne przypięcie D-RH5 (fork `62e533e`) to commit
scalenia z forka, którego w oficjalnych źródłach najpewniej nie ma, więc launcher może go nie znaleźć.

Dlatego kolejność jest taka:

1. Zainstaluj launcher Horizon i najnowszy Nightly (`horizon-launcher install`, `horizon-launcher versions`
   pokazuje wersje).
2. Podaj w czacie nazwę Nightly i jego commit (widać je w launcherze i w `horizon-launcher versions`).
3. Przepnę pakiet na ten commit, pobiorę jego źródła do `rust/.horizon` i sprawdzę adapter od nowa
   (`stage-check.sh`). Dopiero wtedy budowa ma sens.

Awaryjnie `native-build --ignore-pins` buduje na commicie zainstalowanej wersji bez przepinania, ale wstrzyknięcie
do generatora może się wtedy nie nałożyć.

## 3. Mod treści (bloki, tekstury)

Z katalogu `rust/`:

```
cargo run -p pf-content -- build --repo .. --vanilla-jar <ścieżka do Twojego minecraft-client.jar 26.3>
```

Wynik: `rust/target/horizon-mod/polishforests.hmod`, do skopiowania do `horizon-mods/` instancji. Z flagą
`--vanilla-jar` mod zawiera tekstury wyliczone z Twoich plików Minecrafta: tylko do własnego użytku, nie
rozpowszechniać. Szczegóły i lista do sprawdzenia: `01-mod-tresci.md`.

## 4. Mod natywny (generator świata)

Po przepięciu (punkt 2): `rust/crates/pf-horizon/pack.py` składa moduł, a pakiet leży w `rust/horizon-bundle/`.
Budowa (uruchamiasz sam):

```
horizon-launcher native-build <ścieżka do rust/horizon-bundle> --trust-native-code
```

Pierwsza budowa to cała gra (kilka do kilkunastu minut). Błąd budowy wklej w czacie: część nazw pól w
`horizon-mixin.toml` jest zgadnięta (opis narzędzia horizon-mixins nie jest w źródłach), więc pierwsza próba
najpewniej coś poprawi.

## 5. Co sprawdzić w grze

Kolejność od rzeczy, bez których reszta nie ma sensu. Przy każdym punkcie wystarczy „działa” albo opis, co widać
(zrzut ekranu, linia z logu). Opis każdej funkcji i znane różnice wobec Javy: `02-adapter.md` (numer sekcji w nawiasie).

**A. Start i tworzenie świata**

- Gra startuje z modem treści i modem natywnym, w logu nie ma błędów `Polish Forests: ...`.
- W wyborze typu świata są trzy typy: *Poland*, *Poland (Gameplay Scale)* i *Default + Polish Forests* (§13, §27).
- Plik `config/polishforests-common.toml` powstaje przy pierwszym starcie. Zmiana opcji przed utworzeniem świata
  zmienia nowy świat, a istniejącego nie rusza (§22).

**B. Świat *Poland (Gameplay Scale)*: teren**

- Teren, gleby, rzeki i jeziora, wybrzeże. Tatry sięgają powyżej Y 319 i mają wodospady (§13).
- Drzewostany różnych siedlisk, runo, martwe drewno, korzenie, mrowiska, głazy narzutowe (§10, §16).
- Śnieg i lód na wierzchu w górach (§14). F3 pokazuje biomy `polishforests:...` (§15).
- Jaskinie, rudy i biomy jaskiniowe, gdy `caves` jest włączone (§17, §20).
- Struktury wanilii (wioski, kopalnie): czy nie wiszą i nie są zasypane (§21, §29).
- Daleki teren (poza zasięgiem chunków) wygląda jak Polska, nie jak świat wanilii, a komendy i fauna działają także
  po dłuższym locie (§29).
- Po *Re-Create* świata typ świata to nadal *Poland* (§29).
- Bloki moda mają tekstury (z `--vanilla-jar` także drzwi, klapy, znaki, półki).

**C. Bloki w grze (§25)**

- Sadzonka moda rośnie w drzewo moda: sama po czasie i po mączce kostnej.
- Liście odcięte od pnia szybko opadają.
- Krzew borówki dojrzewa i daje jagody po kliknięciu prawym przyciskiem.
- Siekiera na pniu: zwykłe kliknięcie okorowuje, ze skradaniem ścienia pień.

**D. Pory roku i dźwięk lasu (§25)**

- Kolor liści w biomach moda zmienia się w ciągu roku (`/time add` o kilka dni przyspiesza sprawdzenie).
- W lesie słychać ptaki w dzień i sowy w nocy. `forest_ambience = false` w pliku konfiguracji je wyłącza.

**E. Fauna (§26, §30, §31, §32, §34, §35)**

- Sarny, dziki, wiewiórki i sójki są w lasach i wyglądają jak w modzie Javy (własne modele, nie krowa czy świnia).
- Uciekają przed graczem przodem do kierunku biegu, mają własne głosy, dzik ryje ziemię.
- Nie widać tabliczek z nazwą `polishforests:...` nad zwierzętami, także gdy celownik jest na zwierzęciu.
- Wiadro, pszenica, marchew, siodło i nasiona nie działają na zwierzęta moda (nie da się ich doić, rozmnażać ani
  oswoić).
  Inny przedmiot w ręce (np. miecz, blok) użyty przy zwierzęciu działa zwykle, bez dodatkowego machnięcia ręką.
- Jaja spawnu moda (zakładka *Polish Forests*): użyte na bloku w świecie moda przywołują dorosłe zwierzę, poza
  trybem kreatywnym jajo się zużywa (§31).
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
  - w olsie, łęgu albo grądzie przy wodzie od marca do października po kilku minutach widać żaby; mają brązową
    teksturę żaby trawnej (nie pomarańczową żaby wanilii) i nie mają tabliczki z nazwą;
  - rechot to dźwięk moda, nie rechot wanilii; zranienie i śmierć brzmią jak u żaby wanilii;
  - jeśli żaba jest niewidoczna albo biało-fioletowa, atlas nie ma tekstury pod oczekiwaną nazwą: to do zgłoszenia;
  - żaba z jaja spawnu żaby i z kijanki w lesie moda też jest trawna; w świecie wanilii żaby są zwykłe;
  - przy graczu nie zbiera się więcej niż 6 żab; żaby spawnera znikają dalej niż 128 bloków od graczy;
  - żabę trawną da się nakarmić kulką szlamu i rozmnożyć; znacznik z nazwą na nią nie działa.

**F. Komendy i F3 (§19, §25)**

- `/polishforests here`, `/polishforests list`, `/polishforests find <cel>`, `find biome`, `find zone`, `find stand`,
  `elevation`, `highest`, `fauna`.
- Z otwartym F3 w lewym dolnym rogu jest linia siedliska.

**G. Świat *Default + Polish Forests* (§27, §28)**

- Teren wanilii, a w miejscu lasów wanilii siedliska i drzewostany moda.
- `/polishforests here` i `find` działają, fauna i dźwięk lasu też. Linii siedliska w F3 tu nie ma (jak w Javie).

- Ze struktur wyłączonych przy tworzeniu świata: w dali nie widać wsi, a las blisko nie ma pustych prostokątów
  (§31).
- `/place jigsaw minecraft:village/plains/town_centers minecraft:bottom 5` stawia elementy na ziemi, nie pod nią
  ani w powietrzu (§31).

**H. Świat *Poland* (skala 1:1)**

- Tworzy się i ładuje (zakres budowy do Y 2031). To najcięższy test pamięci i wydajności, na koniec.
