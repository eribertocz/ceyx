//! The measurements of `just speed-absolute` (PRF-7.3), against the test implementation of
//! Accipiter that `CEYX_LABORATORY` names. Each is one line, `<name> <value> <unit> runs
//! <value>...`, the median of its runs, which `scripts/ci/check_speed.py` puts beside its budget.
//!
//! `laboratory.answer` is the time of the laboratory itself: 20 000 queries of Dashboard B in a
//! run, 50 at once, each from the first byte of the question to the last one of its answer, at
//! the 95th percentile. The caller has one thread, so that it takes one processor from the
//! laboratory and no more. A budget of Ceyx measures Ceyx only while this time is under 1 ms.
//!
//! `fingerprint.reference_map` is the time of the check of a result of 1 000 000 rows (PRF-1.6),
//! from its first bytes to the verdict, with the workers a server has. `fingerprint.row_and_core`
//! is what a row takes of a core in each of those runs: the time by the workers, divided by the
//! rows. The second is judged and the first only shown, until Accipiter answers (PRF-1.16).
//!
//! `viewing.query_added` is what the server adds to a query of Dashboard B (PRF-1.5): the time from the
//! whole `ceyx.panel_request` to each of its answers handed to the connection with its verdict, at the
//! 95th percentile of at least 1 000 of them. The connection of the browser is not in it.
//!
//! The issue that builds what a row of PRF-1.2 measures adds its measurement here.
//!
//! It is given no way to try again: a slow run is printed as it was (PRF-7.6).

mod exchange;
mod fingerprint;
mod server;
mod statistics;
mod viewing;

use std::error::Error;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;

use ceyx_perf_fixtures::Fixture;
use tokio::sync::Barrier;
use tokio::task::JoinSet;

use crate::exchange::{Laboratory, Line, question};
use crate::fingerprint::SignedResult;
use crate::statistics::{median, percentile_95};

/// The runs whose median is a value (PRF-1.1).
const RUNS: usize = 5;

/// The queries of a run: enough for its percentile to be the same in every run.
const QUERIES: usize = 20_000;

/// The queries at once: those of Dashboard B.
const AT_ONCE: usize = 50;

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("measure: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Measures everything and prints it.
async fn run() -> Result<(), Box<dyn Error>> {
    let laboratory = Laboratory::start().await?;
    let questions: Vec<String> = Fixture::DashboardB
        .questions()
        .iter()
        .map(|asked| question(&asked.query))
        .collect();
    let mut runs = Vec::new();
    // The first run warms the connections and is not one of them.
    for _ in 0..=RUNS {
        runs.push(percentile_95(answers(laboratory.port, &questions).await?));
    }
    print_line("laboratory.answer", Unit::Milliseconds, &runs[1..]);
    // Ceyx has the threads of a server, and the laboratory its own.
    let port = laboratory.port;
    let measured = tokio::task::spawn_blocking(move || viewing::runs(port, RUNS));
    let runs = measured.await?.map_err(|error| error.to_string())?;
    print_line("viewing.query_added", Unit::Milliseconds, &runs);
    drop(laboratory);
    let map = Fixture::ReferenceMap.questions();
    let result = SignedResult::of(map.first().ok_or("the map has no question")?)?;
    let mut runs = Vec::new();
    for _ in 0..RUNS {
        runs.push(result.checked().await?);
    }
    print_line("fingerprint.reference_map", Unit::Milliseconds, &runs);
    let costs: Vec<Duration> = runs
        .iter()
        .map(|time| result.of_a_row_and_core(*time))
        .collect();
    print_line("fingerprint.row_and_core", Unit::Microseconds, &costs);
    Ok(())
}

/// The time of each of [`QUERIES`] queries, [`AT_ONCE`] of them sent together each time.
async fn answers(port: u16, questions: &[String]) -> Result<Vec<Duration>, Box<dyn Error>> {
    let together = Arc::new(Barrier::new(AT_ONCE));
    let mut asking = JoinSet::new();
    for question in questions.iter().cycle().take(AT_ONCE) {
        let (question, together) = (question.clone(), Arc::clone(&together));
        asking.spawn(async move {
            let mut line = Line::open(port).await?;
            let mut times = Vec::new();
            for _ in 0..QUERIES / AT_ONCE {
                together.wait().await;
                times.push(line.ask(&question).await?);
            }
            Ok::<_, std::io::Error>(times)
        });
    }
    let mut times = Vec::new();
    while let Some(asked) = asking.join_next().await {
        times.extend(asked??);
    }
    Ok(times)
}

/// The unit a measurement is printed in.
#[derive(Clone, Copy)]
enum Unit {
    /// Thousandths of a second.
    Milliseconds,
    /// Millionths of a second.
    Microseconds,
}

/// Prints the measurement `name` in `unit`: the median of `runs`, and each of them.
fn print_line(name: &str, unit: Unit, runs: &[Duration]) {
    let (symbol, in_a_second) = match unit {
        Unit::Milliseconds => ("ms", 1_000.0),
        Unit::Microseconds => ("us", 1_000_000.0),
    };
    let written = |time: &Duration| format!("{:.3}", time.as_secs_f64() * in_a_second);
    let each: Vec<String> = runs.iter().map(written).collect();
    println!(
        "{name} {} {symbol} runs {}",
        written(&median(runs)),
        each.join(" ")
    );
}
