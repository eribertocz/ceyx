//! The processor of the machine and the time it gave the process, read from the operating system: a
//! start is limited by it (STO-12.7), so that a time says little without it. They are reported and
//! gate nothing.

use std::time::Duration;

/// Where Linux names the processors of the machine.
const PROCESSORS: &str = "/proc/cpuinfo";

/// Where Linux says what the process used.
const STATISTICS: &str = "/proc/self/stat";

/// The place of the time in the program itself among the statistics after the name of the process,
/// which ends in the last `)`; that in the system follows it.
const TIME_IN_PROGRAM: usize = 11;

/// How long a tick of those times is: Linux tells a program 100 of them in a second.
const TICK: Duration = Duration::from_millis(10);

/// The line that names the processor of this machine and its cores.
pub(crate) fn processor_line() -> String {
    let processors = std::fs::read_to_string(PROCESSORS).unwrap_or_default();
    let cores = std::thread::available_parallelism().map_or(1, std::num::NonZero::get);
    line_of(&processors, cores)
}

/// The line of the machine that `processors` describes, with `cores` cores.
pub(crate) fn line_of(processors: &str, cores: usize) -> String {
    let model = processors
        .lines()
        .find_map(|line| line.strip_prefix("model name"))
        .and_then(|rest| rest.split_once(':'))
        .map_or(std::env::consts::ARCH, |(_, model)| model.trim());
    format!("processor: {model}, {cores} cores")
}

/// The time the processor gave the process so far, on every core together; `None` where the
/// operating system does not say it.
pub(crate) fn processor_time() -> Option<Duration> {
    time_of(&std::fs::read_to_string(STATISTICS).ok()?)
}

/// The time the processor gave the process of `statistics`.
pub(crate) fn time_of(statistics: &str) -> Option<Duration> {
    let (_, after_name) = statistics.rsplit_once(')')?;
    let mut fields = after_name.split_whitespace().skip(TIME_IN_PROGRAM);
    let program: u32 = fields.next()?.parse().ok()?;
    let system: u32 = fields.next()?.parse().ok()?;
    Some(TICK * program.checked_add(system)?)
}
