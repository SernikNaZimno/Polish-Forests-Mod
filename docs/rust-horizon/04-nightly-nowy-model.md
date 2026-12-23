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
| Jaskinie szumowe wanilii pod lądem, biomy jaskiniowe, pasma siarki | wypełnianie terenu jest nasze, API nie daje gęstości wanilii | własny port gęstości jaskiń w `pf-core` |
| Grunt wyrównany pod strukturami (`StructureGround`) | generator nie zna kawałków struktur przy wypełnianiu | brak drogi publicznej |
| Zwierzęta wanilii przy generacji chunka | Horizon nie stawia ich na terenie generatora moda | hak `chunk_load` z `new` |
| Typ świata moda na serwerze dedykowanym z `level-type` | serwer zna tylko typy wbudowane | paczka danych z `dimension/overworld.json` |

## 4. Układ kodu

- `rust/crates/pf-core`, `rust/crates/pf-horizon-place`: bez zmian (czysta logika, testy złote).
- `rust/crates/pf-horizon-mod`: nowy crate moda (haki, generator, bloki, fauna) na `mod_api`. Poza workspace,
  bo potrzebuje `rust/.horizon`; sprawdzany osobno.
- `rust/crates/pf-content`: buduje część treści pakietu (bloki, zasoby, dane), teraz także biomy i typy świata
  w danych moda.
- Pakiet dla launchera (folder moda) składa skrypt z powyższych; reguły pakietu: zależność od API dokładnie jako
  `.horizon/sdk/api/crates/horizon-mod-api`, żadnych ścieżek poza folder moda, bez `[workspace]` i skryptów
  budowy, pliki danych włączane przez `include_str!` muszą leżeć w `src/`.
- `rust/horizon-bundle/`, `rust/crates/pf-horizon`: stara warstwa dla `62e533e`; zostaje do czasu, aż nowa ją
  pokryje, potem do usunięcia.

## 5. Kolejność prac (R9)

1. R9-1: szkielet crate'a moda i lokalna kontrola typów względem API.
2. R9-2: generator „Poland” (teren, biomy siedlisk, dekoracja na żądanie), typy świata, wysoki świat.
3. R9-3: bloki (ticki, mączka kostna, siekiera, borówki), pory roku, dźwięk lasu, komendy, konfiguracja, F3.
4. R9-4: fauna.
5. R9-5: typ „Default + Polish Forests”.
6. R9-6: pakiet dla launchera, instrukcja pierwszej gry, usunięcie starej warstwy.

Nic z tego nie było uruchomione w grze. Budowę natywną i zgodę na kod natywny wykonuje wyłącznie gracz.
