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
//! from its first bytes to the verdict, with the workers a server has.
//!
//! The issue that builds what a row of PRF-1.2 measures adds its measurement here.
//!
//! It is given no way to try again: a slow run is printed as it was (PRF-7.6).

mod exchange;
mod fingerprint;
mod statistics;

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
    print_line("laboratory.answer", &runs[1..]);
    drop(laboratory);
    let map = Fixture::ReferenceMap.questions();
    let result = SignedResult::of(map.first().ok_or("the map has no question")?)?;
    let mut runs = Vec::new();
    for _ in 0..RUNS {
        runs.push(result.checked().await?);
    }
    print_line("fingerprint.reference_map", &runs);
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

/// Prints the measurement `name`: the median of `runs`, and each of them.
fn print_line(name: &str, runs: &[Duration]) {
    let milliseconds = |time: &Duration| format!("{:.3}", time.as_secs_f64() * 1_000.0);
    let each: Vec<String> = runs.iter().map(milliseconds).collect();
    println!(
        "{name} {} ms runs {}",
        milliseconds(&median(runs)),
        each.join(" ")
    );
}
