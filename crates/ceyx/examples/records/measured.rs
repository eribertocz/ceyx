//! A value measured, as the program prints it and `scripts/ci/check_records.py` reads it.

use std::time::Duration;

use crate::programs::Program;

/// The runs whose median is a value (PRF-8.3).
pub(crate) const RUNS: usize = 5;

/// The requests of a run.
pub(crate) const REQUESTS: usize = 100;

/// The person who makes the requests of the record `name`. Each record has one of its own: a
/// server gives a person a part of the requests of a minute, the smaller the more servers it knows
/// (ADM-5.3), and it takes those that were stopped a moment before for running ones. One person
/// who asks everything passes it on a fast machine.
pub(crate) fn measurer(name: &str) -> String {
    format!("measurer-{}", name.replace('.', "-"))
}

/// A measurement.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Measured {
    /// What its name starts with: nothing, or the mark of the reference (PRF-8.3).
    prefix: &'static str,
    /// The name of its record.
    name: &'static str,
    /// The unit.
    unit: &'static str,
    /// The value of each run, in their order.
    runs: Vec<f64>,
}

impl Measured {
    /// The count `value` of the record `name`, the same in every run.
    pub(crate) fn count(name: &'static str, unit: &'static str, value: f64) -> Self {
        Self {
            prefix: "",
            name,
            unit,
            runs: vec![value],
        }
    }

    /// The times of `program` for the record `name`, one of each run, in milliseconds.
    pub(crate) fn times(program: &Program, name: &'static str, runs: &[Duration]) -> Self {
        Self {
            prefix: program.prefix(),
            name,
            unit: "ms",
            runs: runs.iter().map(|run| run.as_secs_f64() * 1_000.0).collect(),
        }
    }

    /// The median of the runs.
    pub(crate) fn value(&self) -> f64 {
        let mut sorted = self.runs.clone();
        sorted.sort_by(f64::total_cmp);
        sorted.get(sorted.len() / 2).copied().unwrap_or(f64::NAN)
    }

    /// The line of the measurement: its name, its value, its unit, and the value of every run,
    /// the slow ones too.
    pub(crate) fn line(&self) -> String {
        let runs: Vec<String> = self.runs.iter().map(|run| format!("{run:.3}")).collect();
        format!(
            "{}{} {:.3} {} runs {}",
            self.prefix,
            self.name,
            self.value(),
            self.unit,
            runs.join(" ")
        )
    }
}

/// The time that 95 in a hundred of `times` do not pass; zero for none.
pub(crate) fn percentile_95(mut times: Vec<Duration>) -> Duration {
    times.sort_unstable();
    let place = (times.len() * 95).div_ceil(100).saturating_sub(1);
    times.get(place).copied().unwrap_or_default()
}

/// The time that half of `times` do not pass; zero for none.
pub(crate) fn median(times: &[Duration]) -> Duration {
    let mut sorted = times.to_vec();
    sorted.sort_unstable();
    sorted.get(sorted.len() / 2).copied().unwrap_or_default()
}
