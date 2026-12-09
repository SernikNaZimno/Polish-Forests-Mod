# Port na Horizon: pierwsza gra (instrukcja dla użytkownika)

Grę, launcher, logowanie i zgodę na kod natywny obsługuje wyłącznie użytkownik. Agent niczego tu nie uruchamia
(dokumentacja Horizon: „trusting native code is the player's decision, never an agent's”).

## 1. Miejsce na dysku

Pierwsza budowa natywna według pomiarów Horizon (docs/native-mods.md, „Cache and disk”): narzędzia Rust launchera
ok. 1,7 GB, `native/target/` ok. 2 GB, do tego źródła Horizon, skrzynki crates.io, zainstalowana gra i jej zasoby.
Zalecane: **co najmniej 20 GB wolnego na C:** przed pierwszą budową (dziś 7 GB). Nasze własne pliki budowy w
`rust/target` i `rust/.horizon-target` (ok. 3 GB) można w razie potrzeby usunąć, odtworzą się przy następnej
kompilacji.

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

- Tworzenie świata: typ „Polish Forests” w wyborze typu świata.
- Teren i gleby, drzewostany różnych siedlisk, runo, martwe drewno, mrowiska.
- Bloki moda mają tekstury (z `--vanilla-jar` także drzwi, klapy, znaki, półki).
- Struktury (wioski): czy nie wiszą lub nie są zasypane (znane ryzyko, `02-adapter.md` §7).
- Nie ma jeszcze: pór roku, dźwięków otoczenia, fauny, jaskiń i rud z naszego generatora, wyższego świata.
