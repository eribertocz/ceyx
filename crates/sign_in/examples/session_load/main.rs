//! The measurement of sessions (STO-12.12, STO-12.14): three servers in one program against a
//! real S3-compatible store (STO-12.1, TST-3.3), with the test identity provider in the program,
//! run by the workflow `storage-load` (CIN-2.1).
//!
//! It reads the store from the environment, opens three servers, each with its own
//! configuration, `StoreOpening`, S3 client and identity, and proves each one (STO-4.2,
//! STO-4.5) before any row. The servers share a key of `keys.sessions` made for the run. Then it
//! runs STO-12.12 on the first two servers and STO-12.14 on the third and the first, and prints
//! the rows in that order (STO-12.2). Nothing it prints holds a key, an identifier or a token.

mod delay;
mod delayed_store;
mod held_row;
mod installation;
mod provider;
mod renewal_cases;
mod renewal_row;
mod report;
mod servers;
mod settings;
mod signed;

use std::io::Write;
use std::process::ExitCode;
use std::sync::Arc;

use ceyx_clock_and_randomness::SystemClock;
use ceyx_contracts::error::Failure;
use ceyx_crypto::SystemRandomness;

use crate::held_row::{FIRST_REQUESTS, HELD_PER_SESSION, measure_held, verdict_of_held};
use crate::installation::Installation;
use crate::renewal_row::{AT_ONCE, STOPPED, measure_renewals, verdict_of_renewals};
use crate::report::report;
use crate::servers::{OpeningFailed, Ports, RunKey, Server, open_server, run_prefix};
use crate::settings::{MISSING_EXIT_CODE, settings};

/// The number of servers (STO-12.1).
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
        let servers = match open_servers(&text, ports, variable).await {
            Ok(servers) => servers,
            Err(failed) => return proof_failed(&failed),
        };
        let installation = match Installation::new() {
            Ok(installation) => Arc::new(installation),
            Err(failure) => return proof_failed(&OpeningFailed::from(failure)),
        };
        measure(&servers, &installation).await
    })
}

/// Runs the rows on `servers` with `installation`, and gives their lines and exit code.
async fn measure(
    servers: &[Arc<Server>; SERVERS],
    installation: &Arc<Installation>,
) -> (Vec<String>, u8) {
    let [first, second, third] = servers;
    let cases = (AT_ONCE, STOPPED);
    let renewals = measure_renewals(first, second, installation, cases).await;
    let counts = (FIRST_REQUESTS, HELD_PER_SESSION);
    let held = measure_held(third, first, counts).await;
    let rows = [
        verdict_of_renewals(&renewals, cases),
        verdict_of_held(&held, (FIRST_REQUESTS, FIRST_REQUESTS * HELD_PER_SESSION)),
    ];
    report(&rows)
}

/// Opens and proves the servers of the configuration `text`, one after the other, with a key
/// of `keys.sessions` made for the run.
///
/// # Errors
///
/// The first opening that failed.
async fn open_servers(
    text: &str,
    ports: &Ports,
    variable: &dyn Fn(&str) -> Option<String>,
) -> Result<[Arc<Server>; SERVERS], OpeningFailed> {
    let key = RunKey::new(ports)?;
    let mut servers = Vec::with_capacity(SERVERS);
    for _ in 0..SERVERS {
        servers.push(Arc::new(open_server(text, ports, &key, variable).await?));
    }
    servers
        .try_into()
        .map_err(|_| OpeningFailed::from(Failure::internal()))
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
