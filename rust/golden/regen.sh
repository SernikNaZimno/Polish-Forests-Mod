#!/usr/bin/env bash
# Regenerates the golden files of the Rust port from the Java mod (read-only use of src/main/java).
# Compiles a copy of the pure-Java worldgen packages with javac (no Gradle, no Minecraft) plus GoldenDump.
#
# Usage: bash rust/golden/regen.sh [sections...]   (sections: noise habitat stand tree ecotone surface tatra climate season; default all)
# On this machine run it through the slot tool: slot.sh run light -- bash rust/golden/regen.sh
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/../.." && pwd)"
jdk="${PF_JDK:-$(sed -n 's/^org.gradle.java.home=//p' "$root/gradle.properties")}"
build="$here/build"
rm -rf "$build"
mkdir -p "$build/src/pl/polishforests/worldgen" "$build/classes"
for pkg in landscape habitat memo tree surface norms; do
	cp -r "$root/src/main/java/pl/polishforests/worldgen/$pkg" "$build/src/pl/polishforests/worldgen/"
done
# The planners of feature/plan; SubSeason (java.time only) for the norms package of TransectPalettes; the vertical
# mappings and the loose cover of the chunk package for the surface package.
mkdir -p "$build/src/pl/polishforests/worldgen/feature" "$build/src/pl/polishforests/season" "$build/src/pl/polishforests/worldgen/chunk"
cp -r "$root/src/main/java/pl/polishforests/worldgen/feature/plan" "$build/src/pl/polishforests/worldgen/feature/"
# The planners of the Tatra details (feature/tatra) and the accessor of their package-private parts.
cp -r "$root/src/main/java/pl/polishforests/worldgen/feature/tatra" "$build/src/pl/polishforests/worldgen/feature/"
cp "$root/src/main/java/pl/polishforests/season/SubSeason.java" "$build/src/pl/polishforests/season/"
# The pure season rules and the forest ambience rules for the season section (Minecraft names only in code the dump never
# runs: the level, the mod loader and the sound events, compile stubs in java/stubs); GroundPlant is pure.
for f in Seasons SeasonProvider FallbackCalendar SeasonPhase FoliageCurve LeafFall TreeFruit VanillaLeafPhase GroundPhases; do
	cp "$root/src/main/java/pl/polishforests/season/$f.java" "$build/src/pl/polishforests/season/"
done
mkdir -p "$build/src/pl/polishforests/block" "$build/src/pl/polishforests/sound"
cp "$root/src/main/java/pl/polishforests/block/GroundPlant.java" "$build/src/pl/polishforests/block/"
cp "$root/src/main/java/pl/polishforests/sound/AmbienceRules.java" "$root/src/main/java/pl/polishforests/sound/ForestVoice.java" "$build/src/pl/polishforests/sound/"
# The climate of a "Poland" world (pure: the vertical mapping and the noise).
mkdir -p "$build/src/pl/polishforests/climate"
cp "$root/src/main/java/pl/polishforests/climate/PolandClimate.java" "$build/src/pl/polishforests/climate/"
for f in LooseCover VerticalScale PolandDimension; do
	cp "$root/src/main/java/pl/polishforests/worldgen/chunk/$f.java" "$build/src/pl/polishforests/worldgen/chunk/"
done
# Compile stubs of the few Minecraft types and the one Minecraft-bound mod class (PolandScale) those three name in code
# the dump never runs (codecs, the level height check).
cp -r "$here/java/stubs/." "$build/src/"
cp -r "$here/java/golden" "$build/src/"
cp -r "$here/java/access/." "$build/src/"
# javac runs on Windows: give it Windows paths, quoted in the argument file (the repository path has spaces).
win() { if command -v cygpath >/dev/null; then cygpath -m "$1"; else printf '%s' "$1"; fi; }
find "$build/src" -name '*.java' | while read -r f; do printf '"%s"\n' "$(win "$f")"; done > "$build/sources.txt"
# Compile-time libraries of the mod's pure packages (annotations, primitive maps, the codecs of TreeForm and TreeSize
# in the tree package) and Gson for the palette of the stand section, read from the Gradle cache.
cache="${GRADLE_USER_HOME:-$HOME/.gradle}/caches/modules-2/files-2.1"
cp=""
for lib in org.jspecify/jspecify it.unimi.dsi/fastutil com.mojang/datafixerupper com.google.code.gson/gson; do
	jar="$(find "$cache/$lib" -name '*.jar' ! -name '*sources*' 2>/dev/null | sort | tail -1)"
	[ -n "$jar" ] || { echo "missing $lib in $cache" >&2; exit 1; }
	cp="$cp${cp:+;}$(win "$jar")"
done
"$jdk/bin/javac" -encoding UTF-8 -nowarn -cp "$cp" -d "$(win "$build/classes")" @"$(win "$build/sources.txt")"
out="$root/rust/crates/pf-core/tests/golden"
palette="$root/src/main/generated/data/polishforests/worldgen/feature/tree_stand.json"
"$jdk/bin/java" -Dpolishforests.treePalette="$(win "$palette")" -cp "$(win "$build/classes");$cp" golden.GoldenDump "$(win "$out")" "$@"
ls -l "$out"
