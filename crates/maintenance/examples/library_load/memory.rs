//! The memory of the process, read from the operating system (STO-12.22): it is reported and
//! gates nothing.

/// Where Linux says the memory of the process.
const STATUS: &str = "/proc/self/status";

/// Where a process asks Linux to start its peak again.
const CLEAR: &str = "/proc/self/clear_refs";

/// What starts the peak again.
const START_AGAIN: &str = "5";

/// The peak of the resident memory of the process, started again from what it has now, so that
/// what the program did before does not count; `None` where the operating system does not say it.
pub(crate) fn peak_from_here() -> Option<u64> {
    std::fs::write(CLEAR, START_AGAIN).ok()?;
    peak_resident_mebibytes()
}

/// The most resident memory the process had so far, in MiB, or `None` where the operating system
/// does not say it.
pub(crate) fn peak_resident_mebibytes() -> Option<u64> {
    let status = std::fs::read_to_string(STATUS).ok()?;
    let line = status
        .lines()
        .find_map(|line| line.strip_prefix("VmHWM:"))?;
    let kibibytes: u64 = line.trim().strip_suffix("kB")?.trim().parse().ok()?;
    Some(kibibytes / 1_024)
}

/// `mebibytes` as the report writes it.
pub(crate) fn written(mebibytes: Option<u64>) -> String {
    mebibytes.map_or_else(|| "unknown".to_owned(), |value| format!("{value} MiB"))
}
