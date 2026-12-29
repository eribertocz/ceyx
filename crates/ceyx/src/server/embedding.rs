//! What `build.rs` embeds of the browser application (CIN-4.6): the files `npm run build` writes,
//! listed in a fixed order, and the source of their static table. The build script includes this
//! file as its own module; the crate compiles it only for its tests.

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

/// The name of the entry document in the folder of the application.
const ENTRY_DOCUMENT: &str = "index.html";

/// The folder of the hashed static files, served at `GET /assets/{file}` (ADM-8.7).
const ASSETS: &str = "assets";

/// The file of the build that names each hashed file of the entry, used by the build only.
const MANIFEST: &str = "manifest.json";

/// The ends of the names of the Brotli and gzip forms of a file (ADM-8.12).
const COMPRESSED_SUFFIXES: [&str; 2] = [".br", ".gz"];

/// The media type of a file of the application, by the end of its name.
const MEDIA_TYPES: [(&str, &str); 8] = [
    (".html", "text/html; charset=utf-8"),
    (".js", "text/javascript; charset=utf-8"),
    (".css", "text/css; charset=utf-8"),
    (".woff2", "font/woff2"),
    (".woff", "font/woff"),
    (".svg", "image/svg+xml"),
    (".png", "image/png"),
    (".webmanifest", "application/manifest+json"),
];

/// A file of the application to embed, with its Brotli and gzip forms.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Listed {
    /// Its name in the folder, `index.html` or `assets/<file>`.
    pub(crate) name: String,
    /// Its media type.
    pub(crate) media_type: &'static str,
    /// Its path.
    pub(crate) path: PathBuf,
}

/// The files of the application in `folder`: the entry document first, then every file of
/// `assets/` in the order of their names compared byte by byte.
///
/// # Errors
///
/// A message when the folder has no entry document, a file of another kind than those of
/// [`MEDIA_TYPES`], a file without its Brotli or gzip form, a folder inside `assets/`, a file
/// outside `assets/` other than the entry document and the manifest, or cannot be read.
pub(crate) fn listed(folder: &Path) -> Result<Vec<Listed>, String> {
    let top = names(folder)?;
    if !top.iter().any(|(name, _)| name == ENTRY_DOCUMENT) {
        return Err(format!("{}: no {ENTRY_DOCUMENT}", folder.display()));
    }
    let mut files = vec![one(folder, ENTRY_DOCUMENT, &top)?];
    for (name, is_folder) in &top {
        let known = [ENTRY_DOCUMENT, MANIFEST].contains(&name.as_str()) || is_compressed(name);
        if name == ASSETS && *is_folder {
            let assets = folder.join(ASSETS);
            let inside = names(&assets)?;
            for (asset, asset_is_folder) in &inside {
                if *asset_is_folder {
                    return Err(format!("{}: a folder", assets.join(asset).display()));
                }
                if !is_compressed(asset) {
                    let mut file = one(&assets, asset, &inside)?;
                    file.name = format!("{ASSETS}/{asset}");
                    files.push(file);
                }
            }
        } else if !known {
            return Err(format!(
                "{}: not a file of the application",
                folder.join(name).display()
            ));
        }
    }
    Ok(files)
}

/// The source of the static table of `files`, `APPLICATION_FILES`, each file with its bytes
/// and its Brotli and gzip forms, in the order of `files`.
///
/// # Errors
///
/// A message when a path is not Unicode.
pub(crate) fn table(files: &[Listed]) -> Result<String, String> {
    let mut source = String::from(
        "/// The files of the browser application inside the executable (CIN-4.6).\n\
         pub(crate) const APPLICATION_FILES: &[EmbeddedFile] = &[\n",
    );
    for file in files {
        let plain = unicode(&file.path)?;
        let [brotli, gzip] = COMPRESSED_SUFFIXES.map(|suffix| format!("{plain}{suffix}"));
        writeln!(
            source,
            "    EmbeddedFile {{ name: {:?}, media_type: {:?}, bytes: include_bytes!({plain:?}), \
             brotli: include_bytes!({brotli:?}), gzip: include_bytes!({gzip:?}) }},",
            file.name, file.media_type,
        )
        .map_err(|error| error.to_string())?;
    }
    source.push_str("];\n");
    Ok(source)
}

/// The source of the table of an executable without the browser application.
pub(crate) const EMPTY_TABLE: &str = "/// No browser application inside the executable (CIN-4.6).\n\
     pub(crate) const APPLICATION_FILES: &[EmbeddedFile] = &[];\n";

/// The file `name` of `folder`, whose entries are `entries`, with its media type.
fn one(folder: &Path, name: &str, entries: &[(String, bool)]) -> Result<Listed, String> {
    let path = folder.join(name);
    let media_type = MEDIA_TYPES
        .iter()
        .find(|(suffix, _)| name.ends_with(suffix))
        .map(|(_, media_type)| *media_type)
        .ok_or_else(|| format!("{}: no media type", path.display()))?;
    for suffix in COMPRESSED_SUFFIXES {
        let form = format!("{name}{suffix}");
        if !entries
            .iter()
            .any(|(entry, is_folder)| *entry == form && !is_folder)
        {
            return Err(format!("{}: no {form}", folder.display()));
        }
    }
    Ok(Listed {
        name: name.to_owned(),
        media_type,
        path,
    })
}

/// Whether `name` is the Brotli or gzip form of a file.
fn is_compressed(name: &str) -> bool {
    COMPRESSED_SUFFIXES
        .iter()
        .any(|suffix| name.ends_with(suffix))
}

/// The entries of `folder`, each a name and whether it is a folder, sorted byte by byte.
fn names(folder: &Path) -> Result<Vec<(String, bool)>, String> {
    let read = |error: std::io::Error| format!("{}: {error}", folder.display());
    let mut entries = Vec::new();
    for entry in fs::read_dir(folder).map_err(read)? {
        let entry = entry.map_err(read)?;
        let is_folder = entry.file_type().map_err(read)?.is_dir();
        let name = entry
            .file_name()
            .into_string()
            .map_err(|name| format!("{}: not Unicode", name.to_string_lossy()))?;
        entries.push((name, is_folder));
    }
    entries.sort();
    Ok(entries)
}

/// `path` as text.
fn unicode(path: &Path) -> Result<&str, String> {
    path.to_str()
        .ok_or_else(|| format!("{}: not Unicode", path.display()))
}
