#!/usr/bin/env bash
# Regenerates the golden file of the wood part textures (pf-content, decision D-RH4) from the Java mod: compiles a copy of
# the two pure classes WoodPartTexture and PlanksTexture (read-only use of src/main/java) with javac, no Gradle, no
# Minecraft, plus wood.WoodTextureDump, which feeds synthetic images through them (no Minecraft texture is read).
#
# Usage: bash rust/golden/regen-wood.sh
# On this machine run it through the slot tool, from the worktree root:
#   slot.sh run light -- bash rust/golden/regen-wood.sh > rust/golden/regen-wood.log 2>&1
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/../.." && pwd)"
jdk="${PF_JDK:-$(sed -n 's/^org.gradle.java.home=//p' "$root/gradle.properties")}"
# A subfolder of its own under the ignored build folder (regen.sh owns the rest of rust/golden/build).
build="$here/build/wood"
rm -rf "$build"
mkdir -p "$build/src/pl/polishforests/block" "$build/src/wood" "$build/classes"
for cls in WoodPartTexture PlanksTexture; do
	cp "$root/src/main/java/pl/polishforests/block/$cls.java" "$build/src/pl/polishforests/block/"
done
cp "$here/java/wood/WoodTextureDump.java" "$build/src/wood/"
# javac runs on Windows: give it Windows paths, quoted in the argument file (the repository path has spaces).
win() { if command -v cygpath >/dev/null; then cygpath -m "$1"; else printf '%s' "$1"; fi; }
find "$build/src" -name '*.java' | while read -r f; do printf '"%s"\n' "$(win "$f")"; done > "$build/sources.txt"
"$jdk/bin/javac" -encoding UTF-8 -Xlint:none -d "$(win "$build/classes")" @"$(win "$build/sources.txt")"
out="$root/rust/crates/pf-content/tests/golden"
"$jdk/bin/java" -cp "$(win "$build/classes")" wood.WoodTextureDump "$(win "$root/src/main/java/pl/polishforests/block/WoodSet.java")" "$(win "$out")"
ls -l "$out"
