# Publikacja na Modrinth

Wersje publikuje przepływ GitHub Actions `Release` (`.github/workflows/release.yml`): buduje moda, uruchamia szybkie testy, wysyła plik `.jar` na Modrinth i tworzy wydanie na GitHubie. Lista zmian każdej wersji pochodzi z sekcji `## [wersja]` w `CHANGELOG.md`.

## Jednorazowe przygotowanie (robi właściciel konta)

1. **Projekt na Modrinth:** modrinth.com, „Create a project”, typ *Mod*, nazwa `Polish Forests`, slug `polish-forests` (wolny 2026-10-15), krótki opis z niżej.
2. **Strona projektu:**
   - opis: treść `docs/modrinth/description.md`;
   - ikona: `src/main/resources/assets/polishforests/icon.png` (512 px);
   - kategorie: *Worldgen* (główna), *Adventure*;
   - środowisko: klient *Required*, serwer *Required*;
   - licencja: *MIT* (w opisie jest zdanie o zasobach na CC BY 4.0);
   - linki: źródła i zgłoszenia błędów na GitHubie;
   - galeria: zrzuty według `docs/modrinth/galeria.md`.
3. **Token:** Modrinth, „Settings” → „Personal access tokens”, nowy token z uprawnieniem *Create versions* (wystarczy to jedno).
4. **GitHub:** repozytorium, „Settings” → „Secrets and variables” → „Actions”:
   - w zakładce *Secrets* nowy sekret `MODRINTH_TOKEN` z tokenem z punktu 3;
   - w zakładce *Variables* nowa zmienna `MODRINTH_PROJECT_ID` z identyfikatorem projektu (8 znaków, widoczny na stronie projektu Modrinth w menu z trzema kropkami, „Copy ID”).

Token trafia tylko do sekretów GitHuba; nie wklejaj go do czatu ani do plików repozytorium.

**Krótki opis (summary, 214 znaków, limit Modrinth 256):** treść pliku `docs/modrinth/summary.md` (wersja 1.0, bez „Alpha”).

## Wydanie wersji

1. W `CHANGELOG.md` sekcja `## [1.0.0]` (lub `## [x.y.z-kanał.n]`) z listą zmian po angielsku. Przepływ wycina ją awkiem; bez niej kończy się błędem.
2. Wydanie 1.0 idzie z gałęzi `release/1.0.0` (od commitu po przeglądzie, jak przy alpha.2); na niej tylko changelog, teksty i poprawki z wieczoru gry, potem scalenie do `main`.
3. GitHub, zakładka „Actions” → „Release” → „Run workflow”: wersja (`1.0.0`) i kanał (*release*). Wersje próbne `1.0.0-rc.N` są lokalnymi paczkami do gry i nie są publikowane. Kanał domyślny to *release*. Zaznaczone wejście `dry_run` wycina changelog, uruchamia `fastTest` i buduje jar, ale pomija krok publikacji (bez wysyłki na Modrinth i GitHub, bez tagu); próbę uruchamia użytkownik (V1-d17).
4. Pierwsza wersja nowego projektu czeka na zatwierdzenie przez moderatorów Modrinth (czas nieznany, dlatego projekt zakładamy wcześniej); kolejne pojawiają się od razu.
5. Przepływ uruchamia tylko właściciel konta, po tym jak agenci zamkną listę wydania (`docs/06-wersja-1-0.md` §6). Przepływ `Tests` na commicie wydania ma być zielony, repozytorium publiczne.

Wydajemy tylko z commitów, które przeszły pełny zestaw testów i wieczór gry użytkownika (punkty kontrolne CP-1.0-1 i CP-1.0-2). Commity „(WIP)” mogą mieć niedokończone bloki.

## Kategorie i środowisko (1.0)

Kategorie: *Worldgen* (główna), *Adventure*; do rozważenia *Mobs* (fauna) i *Decoration* (drewno i bloki). Środowisko: klient *Required*, serwer *Required*. Zależności na Modrinth: fabric-api, geckolib, smartbrainlib (wymagane); serene-seasons, fallingtree, tree-harvester (opcjonalne).

## Teksty strony

- opis: `docs/modrinth/description.md` (kopia do wklejenia w polu opisu; zawiera sekcję „Settings, game rules and commands” i „Known issues”);
- krótki opis: `docs/modrinth/summary.md`;
- galeria: `docs/modrinth/galeria.md` (miejsca przez `/polishforests find …` i pora roku; zrzuty robi użytkownik, G.36);
- zgłoszenie DP-213 dla autorów Serene Seasons: `docs/modrinth/dp-213-serene-seasons.md` (wysyła użytkownik).

Pseudonim publiczny w `authors` w `fabric.mod.json` wybiera użytkownik (V1-5); dziś jest tam `henke`, a w `LICENSE` właścicielem praw jest `SernikNaZimno`. Ujednolicić przed wydaniem.

