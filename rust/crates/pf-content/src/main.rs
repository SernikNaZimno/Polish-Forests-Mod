//! `pf-content build --repo <root> [--out <dir>] [--native] [--vanilla-jar <client.jar>] [--vanilla-assets <dir>] [--no-derive] [--no-pack]`
use pf_content::build::{Options, build};
use pf_content::report;
use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = "\
pf-content: builds the Polish Forests content mod for Horizon (.hmod, API 0.2)

Usage:
  pf-content build --repo <mod root> [--out <dir>] [--native] [--vanilla-jar <client jar>] [--vanilla-assets <dir>]
                   [--no-derive] [--no-pack]

  --repo            the Polish Forests repository (holds gradle.properties and src/); read only
  --out             output directory (default <repo>/rust/target/horizon-mod); gets polishforests/ (the mod folder),
                    polishforests.hmod and pf-content-report.md; never inside <repo>/src
  --vanilla-jar     your own Minecraft 26.3 client jar: its file names check the references into vanilla's namespace
                    (templates, parent models, textures), and the wood set textures (doors, trapdoors, signs, hanging
                    signs, shelves, their items, boat items, sign editor backgrounds) are derived from its textures
  --vanilla-assets  a folder of your own Minecraft 26.3 resources holding assets/minecraft/ (Horizon's prepared
                    resources root or an unpacked client jar): the wood set textures are derived from it
  --no-derive       with --vanilla-jar: check the references only, derive nothing
  --no-pack         write the folder and the report, not the .hmod
  --native          the whole mod, not the content alone: adds the world presets, the biomes and their tags, the
                    mod's code (Cargo.toml and src/) and the [native] table of the manifest. Horizon's launcher builds
                    it from the folder (horizon-launcher native-build <folder> ...), so no .hmod is written

Derived textures are written only into the local output, which is then marked LOCAL ONLY: it contains textures
derived from your own Minecraft files - do not distribute it. Without --vanilla-jar/--vanilla-assets (or with
--no-derive) nothing of vanilla is read for pixels and those textures stay missing (listed in the report).
";

fn run(args: &[String]) -> Result<(), String> {
    let mut it = args.iter();
    match it.next().map(String::as_str) {
        Some("build") => {}
        Some("-h" | "--help" | "help") | None => {
            print!("{USAGE}");
            return Ok(());
        }
        Some(other) => return Err(format!("unknown command {other:?}\n\n{USAGE}")),
    }
    let mut repo = None;
    let mut out = None;
    let mut vanilla_jar = None;
    let mut vanilla_assets = None;
    let mut no_derive = false;
    let mut no_pack = false;
    let mut native = false;
    while let Some(a) = it.next() {
        let mut value = |name: &str| it.next().cloned().ok_or_else(|| format!("{name} needs a value"));
        match a.as_str() {
            "--repo" => repo = Some(PathBuf::from(value("--repo")?)),
            "--out" => out = Some(PathBuf::from(value("--out")?)),
            "--vanilla-jar" => vanilla_jar = Some(PathBuf::from(value("--vanilla-jar")?)),
            "--vanilla-assets" => vanilla_assets = Some(PathBuf::from(value("--vanilla-assets")?)),
            "--no-derive" => no_derive = true,
            "--no-pack" => no_pack = true,
            "--native" => native = true,
            "-h" | "--help" => {
                print!("{USAGE}");
                return Ok(());
            }
            other => return Err(format!("unknown argument {other:?}\n\n{USAGE}")),
        }
    }
    let repo = repo.ok_or_else(|| format!("--repo is required\n\n{USAGE}"))?;
    let out = out.unwrap_or_else(|| repo.join("rust/target/horizon-mod"));
    let derive_textures = !no_derive && (vanilla_jar.is_some() || vanilla_assets.is_some());
    if no_derive && vanilla_assets.is_some() {
        return Err("--vanilla-assets is only read for the derived textures; drop it or --no-derive".into());
    }
    let built = build(&Options { repo, out, vanilla_jar, vanilla_assets, derive_textures, no_pack, native })?;
    let c = report::counts(&built.files);
    println!(
        "pf-content: {} blocks ({} declarations), {} other items, {} blockstates, {} block models, {} item models, {} textures, {} sounds",
        built.blocks.len(),
        c.block_declarations,
        c.item_declarations,
        c.blockstates,
        c.block_models,
        c.item_models,
        c.textures,
        c.sounds
    );
    println!(
        "pf-content: {} warnings, {} model textures still missing (derived by the Java client), vanilla refs checked: {}",
        built.findings.warnings.len(),
        built.findings.derived_missing.len(),
        built.findings.vanilla_checked
    );
    if let Some(d) = &built.derivation {
        println!(
            "pf-content: {} wood textures derived from your {}; {} not placeable, {} missing or failed",
            d.derived().count(),
            d.source.describe(),
            d.textures.iter().filter(|t| matches!(t.outcome, pf_content::derived::Outcome::Unplaceable(_))).count(),
            d.textures.iter().filter(|t| matches!(t.outcome, pf_content::derived::Outcome::Missing(_) | pf_content::derived::Outcome::Failed(_))).count()
        );
    }
    if built.manifest.local_only {
        println!("pf-content: LOCAL ONLY: this build {} (see {})", pf_content::derived::LOCAL_ONLY, pf_content::derived::NOTICE_FILE);
    }
    if let Some(w) = &built.worldgen {
        println!(
            "pf-content: native mod: {} world presets, {} biomes ({} of the biome region with vanilla's carvers; {} placed features kept, {} left to the generator), {} biome tags, {} source files",
            w.presets,
            w.biomes,
            w.carved_biomes,
            w.kept_features.len(),
            w.dropped_features.len(),
            w.biome_tags,
            built.native_files
        );
    }
    if let Some(w) = built.worldgen.as_ref().filter(|w| !w.structure_tags.is_empty()) {
        let empty: Vec<&str> = w.structure_tags.iter().filter(|t| t.1 == 0).map(|t| t.0.as_str()).collect();
        println!(
            "pf-content: {} surface structure tags keep only open biomes; without a biome left: {}",
            w.structure_tags.len(),
            if empty.is_empty() { "none".to_owned() } else { empty.join(", ") }
        );
    }
    println!("pf-content: folder {}", built.mod_dir.display());
    if let Some(h) = &built.hmod {
        println!("pf-content: wrote {}", h.display());
    }
    println!("pf-content: report {}", built.report.display());
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("pf-content: {e}");
            ExitCode::FAILURE
        }
    }
}
