//! The `.hmod` archive: a zip holding `horizon-mod.toml` first, then the content files by path
//! (`horizon_mods::manifest::Package::write_files`), deflated. Entry times are fixed, so the same inputs give the same
//! bytes.
use crate::files::ModFiles;
use std::io::Write;
use std::path::Path;

/// The zip bytes of a content mod.
pub fn hmod_bytes(manifest: &str, files: &ModFiles) -> Result<Vec<u8>, String> {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .last_modified_time(zip::DateTime::default());
    let err = |e: zip::result::ZipError| e.to_string();
    zip.start_file("horizon-mod.toml", options).map_err(err)?;
    zip.write_all(manifest.as_bytes()).map_err(|e| e.to_string())?;
    for path in files.files.keys() {
        let bytes = files.read(path)?;
        zip.start_file(path.as_str(), options).map_err(err)?;
        zip.write_all(&bytes).map_err(|e| e.to_string())?;
    }
    Ok(zip.finish().map_err(err)?.into_inner())
}

/// Writes the `.hmod`: to a `.partial` file first, then renamed, so a running game never reads half a file.
pub fn write_hmod(path: &Path, manifest: &str, files: &ModFiles) -> Result<(), String> {
    let bytes = hmod_bytes(manifest, files)?;
    let partial = path.with_extension("hmod.partial");
    std::fs::write(&partial, bytes).map_err(|e| format!("{}: {e}", partial.display()))?;
    std::fs::rename(&partial, path).map_err(|e| format!("{}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::Source;
    use std::io::Read;

    #[test]
    fn manifest_first_then_files_and_reproducible() {
        let mut files = ModFiles::default();
        files.insert("data/polishforests/b.json".into(), Source::Bytes(b"{}".to_vec())).unwrap();
        files.insert("assets/polishforests/a.json".into(), Source::Bytes(b"{\"a\":1}".to_vec())).unwrap();
        let a = hmod_bytes("id = \"polishforests\"\n", &files).unwrap();
        let b = hmod_bytes("id = \"polishforests\"\n", &files).unwrap();
        assert_eq!(a, b);
        let mut zip = zip::ZipArchive::new(std::io::Cursor::new(a)).unwrap();
        let names: Vec<String> = (0..zip.len()).map(|i| zip.by_index(i).unwrap().name().to_string()).collect();
        assert_eq!(names, ["horizon-mod.toml", "assets/polishforests/a.json", "data/polishforests/b.json"]);
        let mut text = String::new();
        zip.by_name("assets/polishforests/a.json").unwrap().read_to_string(&mut text).unwrap();
        assert_eq!(text, "{\"a\":1}");
    }
}
