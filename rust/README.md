# Polish Forests in Rust (Horizon port)

Cargo workspace of the Rust port of the Polish Forests mod for [Horizon](https://github.com/horizon-rust/horizon),
the Rust rewrite of Minecraft: Java Edition 26.3. Plan and status: `docs/rust-horizon/00-plan.md` (Polish).

| Crate | Contents |
|---|---|
| `crates/pf-core` | deterministic world-generation core without game types: noise, landscape model (terrain, rivers, coast, Tatras; stage R2), habitat classifier and tree stand planner with the stand map and crown territories (stage R1), per-tree object planners: tree shapes, dead wood, roots, creeping shrubs (stage R3a) |
| `crates/pf-content` | generator of the Horizon content mod (`.hmod`, stage R4): block and item declarations on vanilla templates, the mod's own models, textures, sounds and data; `cargo run -p pf-content -- build --repo ..`; with `--vanilla-jar <your client jar>` it also derives the wood part textures locally (decision D-RH4: local output only, never commit or share it; golden file from `golden/regen-wood.sh`) (docs/rust-horizon/01-mod-tresci.md) |

Golden tests compare the core with the Java mod: `golden/regen.sh` compiles a copy of the mod's pure-Java worldgen
packages with `javac` (no Gradle, no Minecraft) and writes `crates/pf-core/tests/golden/*.txt`, which are committed,
so `cargo test` needs no Java.

```sh
cd rust
cargo test -p pf-core
```

Determinism rules: Java `Math.max/min/clamp` → `pf_core::jmath` (NaN and signed zero as in Java), `long` → `i64`
with wrapping arithmetic, `derive()` salts hashed with Java's `String.hashCode()`, enum order frozen (ordinals are
packed into codes), floating-point expressions kept in Java's evaluation order (no FMA, no algebraic rewrites).
