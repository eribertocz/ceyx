//! The exit status of a command (ADM-7.2).

/// How a command ends: one of the three exit codes of ADM-7.2.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExitStatus {
    /// Every step passed: exit code 0.
    Passed,
    /// A check or a step failed: exit code 1.
    Failed,
    /// The command could not run (its arguments, its configuration, or standard output that
    /// cannot be written): exit code 2.
    CouldNotRun,
}

impl ExitStatus {
    /// The exit code: 0, 1 or 2.
    #[must_use]
    pub const fn code(self) -> u8 {
        match self {
            Self::Passed => 0,
            Self::Failed => 1,
            Self::CouldNotRun => 2,
        }
    }
}
