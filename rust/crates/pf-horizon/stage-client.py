"""Stages the whole pinned Horizon workspace with the native bundle applied the way horizon-mixins would apply it, so that
`cargo check -p horizon-client` type-checks every helper and module of the bundle (stage-check.sh checks horizon-world
alone). Without horizon-mixins: each [[injection]] of rust/horizon-bundle/horizon-mixin.toml is written into its target
function by hand (HEAD: the helper's call as the body's first statement; cancellable: `if let Break(r) = helper(..) {
return r; }`), the helper as a private module at the end of the target's file, the [[module]] as `#[path] pub mod`, and
the [[crate]] as a path dependency of its dependent package.

The copy lives in rust/.horizon-target/client-stage and is synced file by file (unchanged files keep their times, so
Cargo rebuilds only what the bundle touches). rust/.horizon stays untouched.

Usage: stage-check-client.sh (through the slot tool).
"""

import json
import re
import subprocess
import sys
import tomllib
from pathlib import Path

HERE = Path(__file__).resolve().parent
RUST = HERE.parent.parent
SRC = RUST / ".horizon"
STAGE = RUST / ".horizon-target" / "client-stage"
BUNDLE = RUST / "horizon-bundle"
SKIP = {".git", "target", "launcher", "benchmarks", "packaging"}


def sync(src: Path, dst: Path, out: dict) -> None:
    """Copies `src` over `dst`, the bundle's files `out` in place of their originals, writing only files whose bytes
    differ. The staged Cargo.lock is kept once made (Cargo adds pf-core to it)."""
    dst.mkdir(parents=True, exist_ok=True)
    for entry in src.iterdir():
        if entry.name in SKIP:
            continue
        target = dst / entry.name
        if entry.is_dir():
            sync(entry, target, out)
            continue
        if target == STAGE / "Cargo.lock" and target.exists():
            continue
        data = out.get(target)
        if data is None:
            data = entry.read_bytes()
        if not target.exists() or target.read_bytes() != data:
            target.write_bytes(data)


def module_file(crate: str, modules: list) -> Path:
    """The file of module `crate::a::b` (src/lib.rs for the root; src/a.rs or src/a/mod.rs, then src/a/b.rs ...)."""
    # The client's library crate (`horizon-client-lib`) keeps its sources in the folder of the binary
    # (`../horizon-client/src/client_lib.rs`); the hook catalog names targets in it by the library's name.
    folder = "horizon-client" if crate == "horizon_client_lib" else crate.replace("_", "-")
    base = STAGE / "crates" / folder / "src"
    if not modules:
        return base / "lib.rs"
    path = base
    for m in modules[:-1]:
        path = path / m
    last = modules[-1]
    for candidate in (path / f"{last}.rs", path / last / "mod.rs"):
        if (SRC / candidate.relative_to(STAGE)).exists():
            return candidate
    raise SystemExit(f"no file for module {crate}::{'::'.join(modules)}")


def target_file(target: str):
    """(file, function name) of a target such as `horizon_client::game::native_hooks::Game<'_>::native_frame`."""
    parts = re.sub(r"<[^>]*>", "", target).split("::")
    crate, rest = parts[0], parts[1:]
    name, modules = rest[-1], rest[:-1]
    if modules and modules[-1][:1].isupper():  # a method: drop the type
        modules = modules[:-1]
    return module_file(crate, modules), name


def hook_targets() -> dict:
    catalog = json.loads((SRC / "native-hooks.json").read_text(encoding="utf-8"))
    hooks = catalog if isinstance(catalog, list) else catalog.get("hooks", catalog)
    items = hooks if isinstance(hooks, list) else list(hooks.values())
    return {f"{h['name']}@{h['version']}": h["target"] for h in items}


def body_start(text: str, name: str) -> int:
    """The index just after the `{` that opens the body of `fn name(`."""
    m = re.search(rf"\bfn {re.escape(name)}\b\s*(<[^{{(]*?>)?\s*\(", text)
    if not m:
        raise SystemExit(f"fn {name} not found")
    depth, i = 0, m.end() - 1
    while True:
        c = text[i]
        if c == "(":
            depth += 1
        elif c == ")":
            depth -= 1
            if depth == 0:
                break
        i += 1
    return text.index("{", i) + 1


def apply() -> dict:
    out = {}
    manifest = tomllib.loads((BUNDLE / "horizon-mixin.toml").read_text(encoding="utf-8"))
    hooks = hook_targets()
    edits = {}
    for inj in manifest.get("injection", []):
        target = inj.get("target") or hooks[f"{inj['hook']}@{inj['hook_version']}"]
        file, name = target_file(target)
        edits.setdefault(file, []).append((name, inj))
    for module in manifest.get("module", []):
        edits.setdefault(STAGE / module["file"], []).append(("", module))
    for file, items in edits.items():
        text = (SRC / file.relative_to(STAGE)).read_text(encoding="utf-8")
        tail = []
        for name, item in items:
            if not name:  # [[module]]
                packed = (BUNDLE / item["source"]).read_text(encoding="utf-8")
                out[file.parent / f"{item['name']}_module.rs"] = packed.encode("utf-8")
                tail.append(f'#[path = "{item["name"]}_module.rs"]\npub mod {item["name"]};\n')
                continue
            helper = (BUNDLE / item["helper"]).read_text(encoding="utf-8")
            fn = re.search(r"^fn (\w+)", helper, re.M).group(1)
            helper = re.sub(rf"^fn {fn}\b", f"pub(super) fn {fn}", helper, count=1, flags=re.M)
            mod = f"polish_forests_injection_{item['id']}"
            args = ", ".join(b["value"] for b in item.get("bindings", []))
            call = f"{mod}::{fn}({args})"
            if item.get("cancellable"):
                stmt = f"if let ::std::ops::ControlFlow::Break(r) = {call} {{ return r; }}"
            else:
                stmt = f"{call};"
            at = body_start(text, name)
            text = text[:at] + f"\n        // [[injection]] {item['id']} (stage-client.py)\n        {stmt}\n" + text[at:]
            tail.append(f"#[allow(dead_code)]\nmod {mod} {{\n{helper}\n}}\n")
        text += "\n// The bundle, emulated by stage-client.py.\n" + "\n".join(tail)
        out[file] = text.encode("utf-8")
    for crate in manifest.get("crate", []):
        dependent = crate.get("dependent", "horizon-client")
        cargo = STAGE / "crates" / dependent / "Cargo.toml"
        text = (SRC / "crates" / dependent / "Cargo.toml").read_text(encoding="utf-8")
        dep = f'pf-core = {{ path = "{(RUST / "crates" / "pf-core").as_posix()}" }}\n'
        out[cargo] = text.replace("[dependencies]\n", "[dependencies]\n" + dep, 1).encode("utf-8")
    return out


def main() -> None:
    if not (SRC / "Cargo.toml").exists():
        raise SystemExit("no pinned Horizon source in rust/.horizon")
    subprocess.run([sys.executable, str(HERE / "pack.py"), str(BUNDLE / "polish_forests" / "module.rs")], check=True)
    out = apply()
    sync(SRC, STAGE, out)
    for path, data in out.items():  # files the original has not (the packed module)
        if not path.exists() or path.read_bytes() != data:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(data)
    print("staged", STAGE)


if __name__ == "__main__":
    main()
