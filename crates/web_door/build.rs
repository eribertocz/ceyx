//! Embeds the published contracts and tokens (CON-27.4, CON-1.20): writes
//! `$OUT_DIR/published_files.rs`, one static table of each file of `contracts/schemas/`,
//! `contracts/examples/` and `contracts/test-kit/` by its path under `contracts/`, in the order of
//! the paths compared byte by byte, and the bytes of `contracts/design-tokens/
//! ceyx.design_tokens.json` (CON-23). A folder or a name it cannot read fails the build.

use std::env;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// The folder `contracts/`, from the folder of this crate.
const CONTRACTS_PATH: &str = "../../contracts";

/// The folders of `contracts/` served under `/contracts/{version}/` (CON-27.4).
const PUBLISHED_FOLDERS: [&str; 3] = ["schemas", "examples", "test-kit"];

/// The one file served under `/tokens/{version}/` (CON-27.4), under `contracts/`.
const TOKENS_PATH: &str = "design-tokens/ceyx.design_tokens.json";

fn main() -> ExitCode {
    match write_table() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("ceyx-web-door build: {message}");
            ExitCode::FAILURE
        }
    }
}

/// Writes the table of the published files to `$OUT_DIR/published_files.rs`.
fn write_table() -> Result<(), String> {
    let manifest = env::var("CARGO_MANIFEST_DIR").map_err(|error| error.to_string())?;
    let contracts = Path::new(&manifest).join(CONTRACTS_PATH);
    let mut files = Vec::new();
    for folder in PUBLISHED_FOLDERS {
        let path = contracts.join(folder);
        println!("cargo:rerun-if-changed={}", path.display());
        collect(&path, folder, &mut files)?;
    }
    files.sort_by(|first, second| first.0.as_bytes().cmp(second.0.as_bytes()));
    let mut table = String::from(
        "/// Each published file of `contracts/`, by its path under it, with its bytes.\n\
         pub(super) const CONTRACT_FILES: &[(&str, &[u8])] = &[\n",
    );
    for (name, path) in &files {
        writeln!(
            table,
            "    ({name:?}, include_bytes!({:?})),",
            unicode(path)?
        )
        .map_err(|error| error.to_string())?;
    }
    table.push_str("];\n");
    let tokens = contracts.join(TOKENS_PATH);
    println!("cargo:rerun-if-changed={}", tokens.display());
    if !tokens.is_file() {
        return Err(format!("{}: not a file", tokens.display()));
    }
    writeln!(
        table,
        "/// The file `contracts/{TOKENS_PATH}`.\n\
         pub(super) const TOKENS_FILE: &[u8] = include_bytes!({:?});",
        unicode(&tokens)?
    )
    .map_err(|error| error.to_string())?;
    let out = env::var("OUT_DIR").map_err(|error| error.to_string())?;
    fs::write(PathBuf::from(out).join("published_files.rs"), table)
        .map_err(|error| error.to_string())
}

/// The text of `path`.
fn unicode(path: &Path) -> Result<&str, String> {
    path.to_str()
        .ok_or_else(|| format!("{}: not Unicode", path.display()))
}

/// Adds to `files` every file under `folder`, each with its path `prefix/…`.
fn collect(folder: &Path, prefix: &str, files: &mut Vec<(String, PathBuf)>) -> Result<(), String> {
    let entries = fs::read_dir(folder).map_err(|error| format!("{}: {error}", folder.display()))?;
    for entry in entries {
        let entry = entry.map_err(|error| format!("{}: {error}", folder.display()))?;
        let name = entry
            .file_name()
            .into_string()
            .map_err(|name| format!("{}: not Unicode", name.to_string_lossy()))?;
        let path = entry.path();
        let published = format!("{prefix}/{name}");
        if path.is_dir() {
            println!("cargo:rerun-if-changed={}", path.display());
            collect(&path, &published, files)?;
        } else {
            files.push((published, path));
        }
    }
    Ok(())
}
