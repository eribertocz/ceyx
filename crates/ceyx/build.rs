//! Embeds the browser application (CIN-4.6, ADM-8.1): writes `$OUT_DIR/application_files.rs`,
//! the static table of the files `npm run build` writes in the folder `CEYX_APPLICATION` names,
//! each with its Brotli and gzip forms, in a fixed order (ENG-4.1). Without `CEYX_APPLICATION`
//! the table is empty and the executable serves an empty entry document. A relative folder is
//! read from the folder of this crate. A folder that is not a built application fails the build.

#[path = "src/server/embedding.rs"]
mod embedding;

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

/// The variable that names the folder of the built application.
const APPLICATION_VARIABLE: &str = "CEYX_APPLICATION";

fn main() -> ExitCode {
    match write_table() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("ceyx build: {message}");
            ExitCode::FAILURE
        }
    }
}

/// Writes the table of the application to `$OUT_DIR/application_files.rs`.
fn write_table() -> Result<(), String> {
    println!("cargo:rerun-if-env-changed={APPLICATION_VARIABLE}");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/server/embedding.rs");
    let source = match env::var_os(APPLICATION_VARIABLE) {
        None => embedding::EMPTY_TABLE.to_owned(),
        Some(folder) => {
            let folder = PathBuf::from(folder);
            println!("cargo:rerun-if-changed={}", folder.display());
            let files = embedding::listed(&folder)?;
            for file in &files {
                println!("cargo:rerun-if-changed={}", file.path.display());
            }
            embedding::table(&files)?
        }
    };
    let out = env::var("OUT_DIR").map_err(|error| error.to_string())?;
    fs::write(PathBuf::from(out).join("application_files.rs"), source)
        .map_err(|error| error.to_string())
}
