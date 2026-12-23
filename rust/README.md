# Polish Forests in Rust (Horizon port)

Cargo workspace of the Rust port of the Polish Forests mod for [Horizon](https://github.com/horizon-rust/horizon),
the Rust rewrite of Minecraft: Java Edition 26.3. Plan and status: `docs/rust-horizon/00-plan.md` (Polish).

| Crate | Contents |
|---|---|
| `crates/pf-core` | deterministic world-generation core without game types: noise, landscape model (terrain, rivers, coast, Tatras; stage R2), habitat classifier and tree stand planner with the stand map and crown territories (stage R1), per-tree object planners: tree shapes, dead wood, roots, creeping shrubs (stage R3a), ecotones, crown vacancies, transect palettes, column plans and plant layers, anthills, surface plan (`surface`: soil profiles, bank shelf, micro-relief, vertical frame) (stage R3b) |
| `crates/pf-content` | generator of the Horizon content mod (`.hmod`, stage R4): block and item declarations on vanilla templates, the mod's own models, textures, sounds and data; `cargo run -p pf-content -- build --repo ..`; with `--vanilla-jar <your client jar>` it also derives the wood part textures locally (decision D-RH4: local output only, never commit or share it; golden file from `golden/regen-wood.sh`) (docs/rust-horizon/01-mod-tresci.md) |
| `crates/pf-horizon-place` | the pure half of the Horizon adapter (stage R5a): block keys of materials, trunks and leaves, the vanilla stand-in biomes, the world settings and the preset's level stem with the generator gate, `PolandWorld` (chunk plan, quart biome cache, spawn column), column runs and the `TreeVoxels` writer; stage R5b: the chunk decoration (`ChunkObjects::decorate`: soil blend and the tree stand with roots, moss, hop, vanilla-shaped shrubs and the dwarf pine; `tests/stand_golden.rs` against the Java stand golden data); no Horizon types, tested in this workspace |
| `crates/pf-horizon-mod` | the native mod on Horizon's public mod API (stage R9, `docs/rust-horizon/04-nightly-nowy-model.md`), outside this workspace (`exclude`): it needs the pinned Horizon source in `.horizon` (gitignored, nightly-2026-12-06, commit 11cd443). The "Poland" chunk generator, biome source and density function, the world spawn, block parts, seasons, ambience, commands, the debug line, the config and the fauna. `pf-content build --native` packs it with the pure crates into the folder the launcher builds; `bash crates/pf-horizon-mod/check-package.sh` type-checks that folder. |

Golden tests compare the core with the Java mod: `golden/regen.sh` compiles a copy of the mod's pure-Java worldgen
packages with `javac` (no Gradle, no Minecraft) and writes `crates/pf-core/tests/golden/*.txt`, which are committed,
so `cargo test` needs no Java. Sections: `bash golden/regen.sh [noise] [habitat] [stand] [tree] [ecotone] [surface]`
(none = all). `tests/golden_stand.rs` also closes the loop seed → tree codes: Rust samples the model, classifies,
blends and computes the ecotone codes itself and compares them with the recorded ones.

```sh
cd rust
cargo test -p pf-core
PF_SLOW_TESTS=1 cargo test -p pf-core --test golden_terrain   # the Java mod's golden terrain, 1-6 minutes
```

`tests/golden_terrain.rs` is skipped (with a note) unless `PF_SLOW_TESTS=1` is set.

Determinism rules: Java `Math.max/min/clamp` → `pf_core::jmath` (NaN and signed zero as in Java), `long` → `i64`
with wrapping arithmetic, `derive()` salts hashed with Java's `String.hashCode()`, enum order frozen (ordinals are
packed into codes), floating-point expressions kept in Java's evaluation order (no FMA, no algebraic rewrites).
`StrictMath` and the fdlibm functions Java delegates to (`log1p`) → `pf_core::fdlibm`; HotSpot intrinsics
(`Math.exp`, `Math.pow`) → the platform's `exp`/`powf`; `Math.sin/cos` of fixed tables are checked against Java's bits
(the ecotone angle table carries HotSpot's values where fdlibm differs).
