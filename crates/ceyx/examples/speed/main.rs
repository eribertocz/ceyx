//! What `just speed-budgets` counts (PRF-7.2): the instructions of the work of Ceyx that does not
//! depend on the load of the machine, each on a fixture of PRF-2. The program does the work once;
//! `scripts/ci/check_speed.py` runs it under Callgrind, which counts only what is inside the
//! function the work is in, and compares the count with the committed one (`perf/counts/`).
//!
//! `speed canonical_form <definition>` writes the canonical form of a dashboard (CON-1.5) from
//! its document, which is read before and not counted. `speed planner <definition>` plans the
//! queries of all its panels (CON-9.3). `speed context_calculations <definition>` calculates over a
//! result of as many rows as PRF-3.4 allows, in which the definition has no part. The issue that
//! builds the fingerprint adds its work here.

mod calculating;
mod planning;

use std::error::Error;
use std::hint::black_box;
use std::process::ExitCode;

use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentLimits, MaxDepth, MaxDocumentBytes, Node, ReadDocument,
    canonical_bytes, read_document,
};
use ceyx_contracts::generated::read_dashboard;
use ceyx_text::normalization::is_nfc;

/// The most bytes of a definition that is read.
const MOST_BYTES: u64 = 2 * 1_024 * 1_024;

/// The most levels of a definition that is read.
const MOST_LEVELS: u32 = 32;

/// Why a definition is not counted.
const NOT_A_DASHBOARD: &str = "the definition is not a dashboard of Ceyx";

/// How the program is asked.
const USAGE: &str = "usage: speed canonical_form|planner|context_calculations <definition>";

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match run(&arguments) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("speed: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Does the work that `arguments` name, once.
fn run(arguments: &[String]) -> Result<(), Box<dyn Error>> {
    let [work, path] = arguments else {
        return Err(USAGE.into());
    };
    let document = read(&std::fs::read(path)?)?;
    match work.as_str() {
        "canonical_form" => {
            black_box(counted_canonical_form(black_box(document.tree())));
        }
        "planner" => planning::run(&document)?,
        "context_calculations" => calculating::run()?,
        _ => return Err(USAGE.into()),
    }
    Ok(())
}

/// The document of the definition `bytes`, read strictly as Ceyx reads one: a fixture that is
/// not a dashboard of Ceyx is never counted.
fn read(bytes: &[u8]) -> Result<ReadDocument, Box<dyn Error>> {
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(MOST_BYTES).ok_or("no such limit of bytes")?,
        depth: MaxDepth::new(MOST_LEVELS).ok_or("no such limit of levels")?,
    };
    let versions = [ContractVersion::parse("1.0.0").ok_or("no such version")?];
    let document = read_document(bytes, ContractName::Dashboard, &versions, limits, &is_nfc)
        .map_err(|_| NOT_A_DASHBOARD)?;
    read_dashboard(&document).map_err(|_| NOT_A_DASHBOARD)?;
    Ok(document)
}

/// The canonical form of `definition`: what is counted, never put inside its caller.
#[inline(never)]
fn counted_canonical_form(definition: &Node) -> Vec<u8> {
    canonical_bytes(definition)
}
