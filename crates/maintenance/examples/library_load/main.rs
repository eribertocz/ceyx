//! The measurement of the library and of the index (STO-12.19): the rows STO-12.5, STO-12.6,
//! STO-12.7, STO-12.9, STO-12.10, STO-12.15 and STO-12.16, against a real S3-compatible store
//! (STO-12.1, TST-3.3), run by the job `library-load` of the workflow `storage-load` (CIN-2.1)
//! through `just library-load`.
//!
//! It reads the store from the environment and proves it (STO-4.2, STO-4.5). It writes the data of
//! STO-12.21 through the acts of the library in memory, without a delay, and copies it to the
//! store as an archive is restored (STO-11.16); then it times a server that starts on it, with and without a
//! snapshot, and the lists and searches of its index. The rows about writes run on small
//! installations of their own. It prints the processor of the machine, then a line per row (ADM-7.6) with what was measured, and
//! nothing it prints holds a key or a value of a document.

mod behind_row;
mod cleaning;
mod content_row;
mod data;
#[path = "../../../activity_log/examples/storage_load/delay.rs"]
mod delay;
mod follower;
mod index_rows;
mod items;
mod library;
mod library_rows;
mod memory;
mod memory_store;
mod people;
mod processor;
mod races_row;
mod reference;
mod report;
mod run;
mod seeded;
#[path = "../../../activity_log/examples/storage_load/servers.rs"]
#[expect(
    dead_code,
    reason = "a server of this program has the identity of its feed (STO-5.1)"
)]
mod servers;
#[path = "../../../activity_log/examples/storage_load/settings.rs"]
mod settings;
mod small;
mod start_row;
mod stop_kinds;
mod stop_row;
mod stopping;
mod stores;
mod texts;

use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;

use ceyx_clock_and_randomness::SystemClock;
use ceyx_contracts::error::Failure;
use ceyx_crypto::SystemRandomness;

use crate::behind_row::measure_behind;
use crate::content_row::{Contents, measure_contents};
use crate::data::DataSize;
use crate::items::ItemSize;
use crate::library::kept;
use crate::library_rows::{measure_largest, measure_reference, write_data};
use crate::processor::processor_line;
use crate::races_row::{Races, measure_races};
use crate::reference::{AskedStart, REFERENCE, Reference};
use crate::report::{Row, exit_code};
use crate::run::Run;
use crate::servers::{OpeningFailed, Ports, open_server, run_prefix};
use crate::settings::{MISSING_EXIT_CODE, settings};
use crate::stop_row::measure_stops;

/// The exit code of a proof that failed.
const PROOF_FAILED_EXIT_CODE: u8 = 1;

/// Runs the measurement with the real clock, randomness and environment, printing each row as it
/// ends; or, with the arguments of a start, makes that one and prints how long it took.
fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let asked = match AskedStart::of(&arguments) {
        Ok(asked) => asked,
        Err(failure) => return proof_failed(&OpeningFailed::from(failure)),
    };
    let variable = |name: &str| std::env::var(name).ok();
    let settings = match settings(&variable) {
        Ok(settings) => settings,
        Err(missing) => {
            print_line(&missing.line());
            return ExitCode::from(MISSING_EXIT_CODE);
        }
    };
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build();
    let Ok(runtime) = runtime else {
        return proof_failed(&OpeningFailed::from(Failure::internal()));
    };
    let ports = Ports {
        clock: Arc::new(SystemClock),
        randomness: Arc::new(SystemRandomness),
    };
    runtime.block_on(async {
        let prefix = match &asked {
            Some(asked) => Ok(asked.prefix.clone()),
            None => run_prefix(&ports),
        };
        let prefix = match prefix {
            Ok(prefix) => prefix,
            Err(failure) => return proof_failed(&OpeningFailed::from(failure)),
        };
        let text = settings.configuration_text(&prefix);
        let server = match open_server(&text, &ports, &variable).await {
            Ok(server) => server,
            Err(failed) => return proof_failed(&failed),
        };
        let run = Run::new(kept(SystemClock), kept(SystemRandomness), server.store);
        match asked {
            Some(asked) => start_once(&run, &asked).await,
            None => {
                let program = std::env::var_os(REFERENCE).map(PathBuf::from);
                let run = run.beside(program.map(|program| Reference { program, prefix }));
                print_line(&processor_line());
                ExitCode::from(measure(&run, Sizes::MEASURED, &print_line).await)
            }
        }
    })
}

/// Makes the start `asked` on `run` and prints how long it took.
async fn start_once(run: &Run, asked: &AskedStart) -> ExitCode {
    match asked.make(run).await {
        Ok(time) => {
            print_line(&time.line());
            ExitCode::SUCCESS
        }
        Err(failure) => proof_failed(&OpeningFailed::from(failure)),
    }
}

/// How much a run measures.
#[derive(Clone, Copy, Debug)]
struct Sizes {
    /// The data of STO-12.21.
    data: DataSize,
    /// The lists and the searches a row times.
    times: usize,
    /// How long the server of STO-12.9 is cut from its store.
    cut_for: Duration,
    /// One point of this many of every kind of write of STO-12.10 is run.
    one_point_of: usize,
    /// The contents of STO-12.15.
    contents: Contents,
    /// The races of STO-12.16.
    races: Races,
}

impl Sizes {
    /// What STO-12 says.
    const MEASURED: Self = Self {
        data: DataSize::MEASURED,
        times: 1_000,
        cut_for: Duration::from_mins(1),
        one_point_of: 1,
        contents: Contents::MEASURED,
        races: Races::MEASURED,
    };
}

/// Runs every row on `run`, hands each to `print` as it ends and answers the exit code. The rows
/// about writes, which have no bound of time that the processor decides, run while the data is
/// written; the others after them, alone.
async fn measure(run: &Run, sizes: Sizes, print: &dyn Fn(&str)) -> u8 {
    let data = |item| tokio::spawn(write_data(sizes.data, item));
    let (reference, largest) = (data(ItemSize::Reference), data(ItemSize::Largest));
    let mut rows = Vec::new();
    let mut ended = |measured: Vec<Row>| {
        for row in measured {
            print(&row.line());
            rows.push(row);
        }
    };
    ended(vec![measure_behind(run, sizes.cut_for).await]);
    ended(vec![measure_stops(run, sizes.one_point_of).await]);
    ended(vec![measure_contents(run, sizes.contents).await]);
    ended(vec![measure_races(run, sizes.races).await]);
    let (reference, largest) = (reference.await, largest.await);
    let reference = reference.unwrap_or_else(|_| Err(Failure::internal()));
    ended(measure_reference(run, reference, sizes.times).await);
    let largest = largest.unwrap_or_else(|_| Err(Failure::internal()));
    ended(measure_largest(run, largest, sizes.times).await);
    exit_code(&rows)
}

/// Prints `line`.
fn print_line(line: &str) {
    // A line that cannot be printed changes nothing of the exit code, which the workflow reads.
    let _ = writeln!(std::io::stdout().lock(), "{line}");
}

/// Prints that the proof of the store failed, and answers its exit code: nothing is measured.
fn proof_failed(failed: &OpeningFailed) -> ExitCode {
    print_line(&format!("FAIL STO-4.2: {}", failed.0));
    ExitCode::from(PROOF_FAILED_EXIT_CODE)
}

#[cfg(test)]
mod tests;
