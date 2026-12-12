//! Embeds the schemas of `contracts/schemas/` for `ceyx schema` (ADM-7.7): writes
//! `$OUT_DIR/schema_files.rs`, one static table of each file name with its bytes, in the order
//! of the names compared byte by byte. A folder or a name it cannot read fails the build.

use std::env;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// The folder of the schemas, from the folder of this crate.
const SCHEMAS_PATH: &str = "../../contracts/schemas";

/// The end of the name of every schema file.
const SCHEMA_SUFFIX: &str = ".schema.json";

fn main() -> ExitCode {
    match write_table() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("ceyx-commands build: {message}");
            ExitCode::FAILURE
        }
    }
}

/// Writes the table of the schema files to `$OUT_DIR/schema_files.rs`.
fn write_table() -> Result<(), String> {
    let manifest = env::var("CARGO_MANIFEST_DIR").map_err(|error| error.to_string())?;
    let folder = Path::new(&manifest).join(SCHEMAS_PATH);
    println!("cargo:rerun-if-changed={}", folder.display());
    let files = schema_files(&folder)?;
    let mut table = String::from(
        "/// Each schema file of `contracts/schemas/`, by name, with its bytes.\n\
         pub(crate) const SCHEMA_FILES: &[(&str, &[u8])] = &[\n",
    );
    for (name, path) in &files {
        println!("cargo:rerun-if-changed={}", path.display());
        let absolute = path
            .to_str()
            .ok_or_else(|| format!("{}: not Unicode", path.display()))?;
        writeln!(table, "    ({name:?}, include_bytes!({absolute:?})),")
            .map_err(|error| error.to_string())?;
    }
    table.push_str("];\n");
    let out = env::var("OUT_DIR").map_err(|error| error.to_string())?;
    fs::write(PathBuf::from(out).join("schema_files.rs"), table).map_err(|error| error.to_string())
}

/// The schema files of `folder`, each with its name, sorted by name byte by byte.
fn schema_files(folder: &Path) -> Result<Vec<(String, PathBuf)>, String> {
    let entries = fs::read_dir(folder).map_err(|error| format!("{}: {error}", folder.display()))?;
    let mut files = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|error| format!("{}: {error}", folder.display()))?;
        let name = entry
            .file_name()
            .into_string()
            .map_err(|name| format!("{}: not Unicode", name.to_string_lossy()))?;
        if !name.ends_with(SCHEMA_SUFFIX) {
            return Err(format!("{name}: not a schema file"));
        }
        files.push((name, entry.path()));
    }
    files.sort_by(|first, second| first.0.as_bytes().cmp(second.0.as_bytes()));
    Ok(files)
}
