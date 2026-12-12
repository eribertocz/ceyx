//! The measurement that closes storage (STO-12), part 1: three users of the storage of a server
//! in one program against a real S3-compatible store (STO-12.1, TST-3.3), run by the workflow
//! `storage-load` (CIN-2.1) through `just storage-load`.
//!
//! It reads the store from the environment, opens three servers, each with its own
//! configuration, `StoreOpening`, S3 client and identity, and a fourth store user that adds no
//! delay, and proves each one (STO-4.2, STO-4.5) before any row. Then it runs the authors of
//! STO-12.3 and prints the rows STO-12.3 and STO-12.4 (STO-12.2). Nothing it prints holds a key
//! or a value of a document.

mod authors;
mod delay;
mod delayed_store;
mod documents;
mod measure;
mod report;
mod servers;
mod settings;
mod verdict;

use std::io::Write;
use std::process::ExitCode;
use std::sync::Arc;

use ceyx_clock_and_randomness::SystemClock;
use ceyx_contracts::error::Failure;
use ceyx_crypto::SystemRandomness;

use crate::authors::EDITS;
use crate::measure::measure;
use crate::report::report;
use crate::servers::{OpeningFailed, Ports, Server, open_server, run_prefix};
use crate::settings::{MISSING_EXIT_CODE, settings};
use crate::verdict::{verdict_of_requests, verdict_of_saves};

/// The number of server users (STO-12.1), and the undelayed reader after them.
const SERVERS: usize = 3;

/// The exit code of a proof that failed.
const PROOF_FAILED_EXIT_CODE: u8 = 1;

/// Runs the measurement with the real clock, randomness and environment, and prints its lines.
fn main() -> ExitCode {
    let variable = |name: &str| std::env::var(name).ok();
    let ports = Ports {
        clock: Arc::new(SystemClock),
        randomness: Arc::new(SystemRandomness),
    };
    let (lines, code) = run(&ports, &variable);
    let mut output = std::io::stdout().lock();
    for line in lines {
        // A line that cannot be printed changes nothing of the exit code, which the
        // workflow reads.
        let _ = writeln!(output, "{line}");
    }
    ExitCode::from(code)
}

/// The lines and the exit code of the measurement with `ports`, the environment read through
/// `variable`.
fn run(ports: &Ports, variable: &dyn Fn(&str) -> Option<String>) -> (Vec<String>, u8) {
    let settings = match settings(variable) {
        Ok(settings) => settings,
        Err(missing) => return (vec![missing.line()], MISSING_EXIT_CODE),
    };
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build();
    let Ok(runtime) = runtime else {
        return proof_failed(&OpeningFailed::from(Failure::internal()));
    };
    runtime.block_on(async {
        let prefix = match run_prefix(ports) {
            Ok(prefix) => prefix,
            Err(failure) => return proof_failed(&OpeningFailed::from(failure)),
        };
        let text = settings.configuration_text(&prefix);
        let mut servers = match open_servers(&text, ports, variable).await {
            Ok(servers) => servers,
            Err(failed) => return proof_failed(&failed),
        };
        let Some(reader) = servers.pop() else {
            return proof_failed(&OpeningFailed::from(Failure::internal()));
        };
        let tally = measure(&servers, &reader, ports, EDITS).await;
        report(&[verdict_of_saves(&tally), verdict_of_requests(&tally)])
    })
}

/// Opens and proves the servers of the configuration `text`, one after the other, then the
/// undelayed reader, last.
///
/// # Errors
///
/// The first opening that failed.
async fn open_servers(
    text: &str,
    ports: &Ports,
    variable: &dyn Fn(&str) -> Option<String>,
) -> Result<Vec<Server>, OpeningFailed> {
    let mut servers = Vec::with_capacity(SERVERS + 1);
    for _ in 0..=SERVERS {
        servers.push(open_server(text, ports, variable).await?);
    }
    Ok(servers)
}

/// The line and the exit code of a proof that failed: nothing is measured.
fn proof_failed(failed: &OpeningFailed) -> (Vec<String>, u8) {
    (
        vec![format!("STO-4.2 fail: {}", failed.0)],
        PROOF_FAILED_EXIT_CODE,
    )
}

#[cfg(test)]
mod tests;
