//! A value measured, as the program prints it and `scripts/ci/check_records.py` reads it.

use std::time::Duration;

/// The runs whose median is a value (PRF-8.3).
pub(crate) const RUNS: usize = 5;

/// A measurement.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Measured {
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
            name,
            unit,
            runs: vec![value],
        }
    }

    /// The times of the record `name`, one of each run, in milliseconds.
    pub(crate) fn times(name: &'static str, runs: &[Duration]) -> Self {
        Self {
            name,
            unit: "ms",
            runs: runs.iter().map(|run| run.as_secs_f64() * 1_000.0).collect(),
        }
    }

    /// The time of the fixed work before and after what was measured (PRF-8.3), whose value is
    /// the slower of the two: a machine that slowed down in the middle is seen.
    pub(crate) fn fixed_work(before: Duration, after: Duration) -> Self {
        // The value of two runs is the greater, as `value` takes it.
        Self::times("fixed_work", &[before, after])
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
            "{} {:.3} {} runs {}",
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
