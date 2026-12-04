# Wydajność i zalecana paczka modów

Stan: 2026-09-29, uzupełniony po M2 (2026-10-14). Pomiary z testów w grze (`./gradlew runClientGameTest -Pgametest=performance`), to samo ziarno, zasięg widzenia 12 chunków, okno 854 × 480, kamera 30 bloków nad lasem 4,2 km od startu.

## Skąd bierze się obciążenie

- **Renderowanie wysokiego świata.** Wanilijny renderer co klatkę przegląda sekcje 16 × 16 × 16 w zasięgu widzenia, także puste sekcje powietrza. Świat w skali rzeczywistej ma 131 sekcji w kolumnie, w skali rozgrywki 52, a wanilijny 24. Sodium zastępuje ten fragment renderera i usuwa większość kosztu.
- **Generacja terenu.** Nasz model krajobrazu kosztuje ok. 1,3–2,6 ms na chunk (od etapu rzek, dolin i morza; wcześniej ok. 0,5 ms), a wypełnianie bloków 1,5–3 ms. Resztę czasu zajmują wanilijne dekoracje, czyli drzewa, rudy i geody z biomów zastępczych, oraz obliczanie światła. Dekoracje znikną lub zmienią się w M2, gdy świat dostanie własne biomy.

## Pomiary

FPS zależą od obciążenia komputera w danej chwili, więc porównywać należy tylko liczby z jednego przebiegu.

| Przebieg | Świat | Wczytanie nowego terenu | FPS średnio |
|---|---|---|---|
| bez modów optymalizacyjnych | wanilia | 6,1 s | 1752 |
| bez modów optymalizacyjnych | Polska, skala rzeczywista | 15,5 s | 1708 |
| bez modów optymalizacyjnych | Polska, skala rozgrywki | 14,3 s | 1448 |
| z zalecaną paczką | wanilia | 2,0 s | 1529 |
| z zalecaną paczką | Polska, skala rzeczywista | 6,8 s | 1439 |
| z zalecaną paczką | Polska, skala rozgrywki | 4,2 s | 1261 |

Wnioski:
- **Paczka przyspiesza wczytywanie nowego terenu 2,3–3,4 raza.** Najwięcej daje C2ME, który rozkłada generację na wszystkie rdzenie.
- **Skala rozgrywki wczytuje się szybciej** niż rzeczywista, bo świat jest niższy i ma mniej sekcji do wygenerowania i oświetlenia.
- **FPS w skali rozgrywki wyszły niższe.** Kamera w tym trybie widzi więcej drzew i rzeźby, bo krajobrazy są gęściej upakowane, więc to nie jest porównanie tej samej sceny. Przy Sodium wysokość świata ma już niewielki wpływ na FPS.

### Po M2 (krok S10, 2026-10-14)

Ten sam pomiar wczytania nowego terenu (`-Pgametest=performance`) z zalecaną paczką. M1 pochodzi z migawki `migawki/m1-z-narzedziami-S0.tar`, po 3 przebiegi na przemian w jednej sesji, a klienta sprawdzaliśmy co 2 ticki. Liczba to czas, po którym klient ma 90% z 625 chunków, w nawiasie mediana chunków na sekundę.

| Świat | M1 z paczką | M2 z paczką | M2 / M1 (chunki na s) |
|---|---|---|---|
| wanilia (kontrola) | 1,5–1,7 s | 1,7–1,9 s | – |
| Polska, skala rzeczywista | 3,9–4,7 s (128) | 4,1–4,2 s (137) | 1,07 |
| Polska, skala rozgrywki | 3,6–3,8 s (154) | 3,0–3,3 s (178) | 1,16 |

M2 z 36 biomami, glebami, półką brzegową i roślinnością wczytuje się z paczką co najmniej tak szybko jak M1 (cel S10: ≥ 0,9 × M1). Czasy etapów generacji chunka, budżety M2 i determinizm z C2ME i bez niego opisuje `docs/03-m2-biomy.md` §12.5. Teren i dekoracja przy jednej kolejności generacji są identyczne z C2ME i bez niego, a teren także przy generacji współbieżnej w dowolnej kolejności (runda 1 poprawek S10). Przy zwykłej, wielowątkowej generacji drzewa i rośliny na granicach chunków zależą od kolejności, jak w wanilii.

### Zmiany w samym modzie

| Zmiana | Efekt |
|---|---|
| Skala rozgrywki z niższym wymiarem (Y do 767 zamiast 2031) | ok. 2,5 raza mniej sekcji w kolumnie: szybsze wczytywanie, mniej pamięci i światła |
| Sekcje jednolite zapisywane jedną wartością, mieszane pakowane od razu do palety | etap terenu ok. 13 razy szybszy niż w pierwszej wersji |
| Decyzja o istnieniu oczka liczona raz na oczko i buforowana | mniej obliczeń w strefach oczek |
| Komendy szukające terenu działają w tle | serwer nie zacina się podczas wyszukiwania |
| Głębokie sekcje jednej skały zapisywane jedną wartością palety bez wyboru materiału blok po bloku (M2, S10) | wypełnianie terenu o 10–30% tańsze; czas etapu TERRAIN całego obszaru 1,00–1,09 × M1 na spokojnej maszynie (do 1,16 przy obciążeniu), średni koszt próbki i wypełniania 1,16–1,22 × M1 (decyzja M2-26) |

### Znane problemy

- **`/locate structure` dla struktury nieobecnej w pobliżu** (od S5, biomy moda) blokuje wątek serwera na 5–30 s. Pomiar recenzji S5: igloo 30,2 s w skali rozgrywki bez wyniku i 5,4 s w skali rzeczywistej, obóz w świerczynie 12,3 s (wynik 27,9 km), oceaniczny zrujnowany portal 12,5 s. W skali rozgrywki to głównie budowanie zimnych kafli siatek modelu w promieniu ok. 51 km. Wanilia wypisuje wtedy „0 bloków” dla wyników dalszych niż ok. 46 km (przepełnienie liczby całkowitej). Które struktury są rzadkie w trybie roślinności naturalnej: `docs/03-m2-biomy.md` §10.1. `/locate biome` ma własne szybkie wyszukiwanie (ok. 0,6–2 s w najgorszym przypadku).

## Zalecana paczka modów

Plik `.mrpack` buduje skrypt:

```bash
python tools/build_mrpack.py
```

Wynik trafia do `build/distributions`. Paczkę importuje się w Modrinth App, Prism Launcher lub ATLauncher. Przeszukano wszystkie 369 modów z kategorii optymalizacji w Modrinth, które mają wersję Fabric na 26.3. Wybrano te, które realnie pomagają przy tym modzie, nie dublują się i nie kolidują ze sobą.

| Mod | Rola | Strona |
|---|---|---|
| Sodium 0.9.2 | szybki renderer, kluczowy przy wysokim świecie | klient |
| Sodium Extra | dodatkowe ustawienia wydajności grafiki | klient |
| Lithium | optymalizacja logiki gry i serwera | obie |
| FerriteCore | mniejsze zużycie pamięci | obie |
| ModernFix | szybsze uruchamianie i mniej pamięci | obie |
| C2ME | wielowątkowa generacja i zapis chunków | obie |
| ScalableLux | szybsze obliczanie światła | obie |
| Chunky | pregeneracja świata z wyprzedzeniem | obie |
| Ksyxis | szybsze wczytywanie świata bez stałych chunków spawnu | obie |
| Structure Layout Optimizer | szybsza generacja wiosek i innych struktur | obie |
| zFastNoise | szybsza generacja Netheru i Endu | obie |
| Packet Fixer | większe limity pakietów, potrzebne przy wysokich chunkach | obie |
| Debugify | poprawki błędów gry wpływających na wydajność | obie |
| Alternate Current | wydajniejszy redstone | obie |
| AsyncLogger | zapis logów w tle | obie |
| Clumps | łączenie kul doświadczenia | obie |
| ImmediatelyFast | szybsze rysowanie interfejsu i encji | klient |
| EntityCulling | pomija niewidoczne encje, ważne, gdy dojdą zwierzęta | klient |
| MoreCulling | pomija niewidoczne ściany bloków, np. liści | klient |
| Better Block Entities | szybsze skrzynie, tabliczki i inne bloki z encją | klient |
| AsyncParticles | cząsteczki liczone poza głównym wątkiem | klient |
| BadOptimizations | drobne optymalizacje klienta | klient |
| Dynamic FPS | mniej klatek, gdy okno jest w tle | klient |
| FastQuit | zapis świata w tle po wyjściu do menu | klient |
| RRLS | przeładowanie zasobów w tle | klient |
| Force Close Loading Screen | krótszy ekran wczytywania świata | klient |
| Nvidium | szybsze renderowanie dużego zasięgu, tylko karty NVIDIA | klient, opcjonalny |
| Distant Horizons | daleki widok gór | klient, opcjonalny |

Biblioteki: Fabric API, GeckoLib, SmartBrainLib, Serene Seasons z GlitchCore, Cloth Config, Resourceful Config, zConfig, Mod Menu z Placeholder API.

### Testy zgodności

Wszystkie testy zgodności to gametesty klienta z modami z tabeli, uruchamiane przez Gradle w wersjach zgodnych z paczką `.mrpack` (wersje modów z `tools/build_mrpack.py` i `build.gradle`). Samej paczki w Modrinth App ani launcherze nie uruchamiano, więc „cała paczka” oznacza tu te same mody w środowisku deweloperskim.

**Cała paczka (R-14, 2026-12-04).** Gametesty z Sodium, C2ME, Lithium, Serene Seasons, FallingTree, Mod Menu, Dynamic FPS, Nvidium i resztą modów paczki (125–128 modów), w trzech typach świata (Polska 1:1, Polska w skali rozgrywki, „Default + Polish Forests”):
- ekran opcji i komendy (`ui`, obie skale „Polski”), spis lasów „Default + Polish Forests” (`vanilla_forests`, bez Dynamic FPS), przeloty z wczytywaniem nowych chunków i ścinanie drzew z FallingTree: wszystko zakończone bez awarii, bez zawieszeń i bez błędów naszego moda w logu; 84 ścinki FallingTree bez problemów;
- test fauny i dźwięku z upływem czasu (Serene Seasons) we wszystkich trzech typach świata: jedyna porażka to kontrola żab w grądzie świata „Default + Polish Forests” (jedyna żaba w promieniu 96 bloków stała w rzece, nie w biomie grądu). To słabość kontroli, nie paczki ani moda (DP-219); żaby w olsach są we wszystkich trzech światach;
- w logu pojawiają się ostrzeżenia i błędy innych modów (ModernFix, Sodium Workarounds, Async Particles, konflikt `@Overwrite` `Biome#getTemperature` między Lithium i ModernFix). Nie dotyczą naszego moda i nie wpłynęły na grę w teście;
- wynik: sprawdzone ze znanymi problemami.

**Distant Horizons (R-15, 2026-12-04).** Distant Horizons 3.3.2 uruchamia się z naszym generatorem świata, buduje LOD i pozwala na przeloty, bez żadnego wyjątku z `PolandChunkGenerator` ani z `pl.polishforests`. Każdy przebieg kończy się jednak zawieszeniem zatrzymania serwera przy zamykaniu świata w teście (DP-221). Nvidium nie jest przyczyną. Zachowania u gracza przy wychodzeniu ze świata nie ustalono, więc wynik to **niesprawdzone**. Mod Menu pokazuje dostępną aktualizację 3.4.0, której nie sprawdzano.

**Nie sprawdzono:**
- **Serwer dedykowany (R-17):** niesprawdzone, chyba że użytkownik wykona test na własnym serwerze.
- **Iris i shadery:** niesprawdzone; Iris nie wchodzi do paczki.
- Placeholder API: uruchomione tylko jako zależność Mod Menu, bez osobnego testu. Dynamic FPS był tylko w teście `ui` (R-14a).

### Odrzucone

| Mod | Powód |
|---|---|
| Smooth Join | obniża zasięg widzenia do 2 chunków przy wejściu do świata i w teście nie podniósł go przez 4 minuty |
| Moonrise | niezgodny z C2ME, a C2ME daje więcej przy generacji |
| Sodium 0.9.3 (alfa) | zastąpiony stabilnym 0.9.2, którego wymaga też Nvidium |
| zFastSurface, Noisium i podobne | przyspieszają tylko wanilijny generator, którego świat Polska nie używa |
| ServerCore, VMP | przeznaczone dla serwerów z wieloma graczami |
| Cull Fewer Leaves, OptiLeaves | dublują MoreCulling |
| LazyAI i podobne | zmieniają zachowanie mobów; wrócimy do nich przy zwierzętach (M6) |

ModernFix w wersji oryginalnej i Krypton nie mają wersji na 26.3.

## Zalecane ustawienia

- Skala rozgrywki na słabszym komputerze.
- Zasięg widzenia 10–12 chunków i zasięg symulacji 6–8.
- Pregeneracja okolicy przed grą przez Chunky, np. `/chunky radius 2000` i `/chunky start`. Potem wędrówka nie obciąża procesora generacją.
- Distant Horizons zamiast dużego zasięgu widzenia, jeśli chcesz widzieć góry z daleka.

## Środowisko deweloperskie

```bash
./gradlew runClient -Poptimization
```

Flaga `-Poptimization` dołącza mody z paczki do gry uruchamianej z projektu. Flaga `-Pprofile` przy testach w grze nagrywa profil JFR do `build/profile.jfr`.
