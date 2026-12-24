//! The starts on an empty folder (PRF-8.4), whose time is short and feels the disk of the machine:
//! a start of one program, then one of the other, so that a slow moment falls on both.

use std::time::Duration;

use crate::measured::{RUNS, median, percentile_95};
use crate::programs::{Program, Turn, in_turns};

/// The starts of a run, whose time is their 95th percentile, as its bound is: they fall in two
/// groups, and the median of a few falls in one or the other by chance.
pub(crate) const STARTS: usize = 20;

/// How many of the first and of the last starts are told apart: a program that was not in memory
/// yet is slow in the first ones alone.
const ENDS: usize = 5;

/// The starts of one program, in the order they were made.
pub(crate) struct Starts(Vec<Duration>);

impl From<Vec<Duration>> for Starts {
    fn from(starts: Vec<Duration>) -> Self {
        Self(starts)
    }
}

impl Starts {
    /// The 95th percentile of each run.
    pub(crate) fn runs(&self) -> Vec<Duration> {
        let runs = self.0.chunks(STARTS);
        runs.map(|run| percentile_95(run.to_vec())).collect()
    }

    /// What is told of the starts of `program` and compared with nothing: its folder, the median
    /// of each run, which shows how many starts are slow, and the 95th percentile of the first
    /// starts and of the last ones.
    pub(crate) fn told(&self, program: &Program) -> String {
        let medians = self.0.chunks(STARTS).map(|run| median(run).as_millis());
        let medians: Vec<String> = medians.map(|median| median.to_string()).collect();
        let first = self.0.iter().take(ENDS).copied().collect();
        let last = self.0.iter().rev().take(ENDS).copied().collect();
        let folder = program
            .executable()
            .parent()
            .unwrap_or(program.executable());
        format!(
            "{}start.empty in {}: the medians of its runs {} ms; its first {ENDS} starts {} ms, its \
             last {ENDS} {} ms",
            program.prefix(),
            folder.display(),
            medians.join(" "),
            percentile_95(first).as_millis(),
            percentile_95(last).as_millis()
        )
    }
}

/// The starts of `RUNS` runs of each of `programs`, start by start in turns, in their order;
/// `start` makes one.
///
/// # Errors
///
/// The first error of `start`.
pub(crate) async fn starts_of(
    programs: &[Program],
    start: impl AsyncFnMut(Turn<'_>) -> Result<Duration, String>,
) -> Result<Vec<Starts>, String> {
    let starts = in_turns(programs, RUNS * STARTS, start).await?;
    Ok(starts.into_iter().map(Starts::from).collect())
}
