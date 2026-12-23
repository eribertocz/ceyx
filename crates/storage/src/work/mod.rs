//! Work that one server does at a time, as storage records it (STO-7.4, CON-53).
//!
//! Each work has its sequence, `work/<work>` ([`Work`], STO-2.3), whose every step is a
//! `ceyx.work_step` ([`WorkStep`], CON-53.1, CON-53.2). A server reads it ([`read_work`]) and
//! takes the turn by creating its next step ([`take_work`]): whoever creates it does the work,
//! or has done it when the step names what the work wrote (CON-53.3). The next step is due by
//! the time since the last step on the taker's clock ([`snapshots_due`], [`day_close_due`],
//! [`cleaning_due`], [`verification_due`], CON-53.4). Never a clock slot, and no lock is held
//! or released. [`wall_time_of`] reads the instant a document writes. The works themselves, and the notice of each step, are the caller's.
//!
//! Nothing here logs a step or a body.

mod body;
mod due;
mod instant;
mod take;

pub use body::{CleaningPhase, VerificationPhase, WorkStep};
pub use due::{CleaningDue, cleaning_due, day_close_due, snapshots_due, verification_due};
pub use instant::wall_time_of;
pub(crate) use instant::{has_passed, step_time};
pub use take::{HeldWork, read_work, take_work};

use ceyx_contracts::error::Failure;

use crate::sequence::SequenceName;

/// A work that one server does at a time (STO-7.4, CON-53.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Work {
    /// `snapshots`: the snapshots of the index (STO-5.5).
    Snapshots,
    /// `day_close`: closing a day of the activity log (STO-8.4).
    DayClose,
    /// `cleaning`: removing (STO-9).
    Cleaning,
    /// `verification`: the monthly verification (STO-11.6).
    Verification,
}

impl Work {
    /// The work as its sequence names it (STO-2.3).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Snapshots => "snapshots",
            Self::DayClose => "day_close",
            Self::Cleaning => "cleaning",
            Self::Verification => "verification",
        }
    }

    /// The sequence of the work, `work/<work>` (STO-2.3).
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the name is not a sequence name, which its form excludes.
    pub fn sequence(self) -> Result<SequenceName, Failure> {
        SequenceName::new(&format!("work/{}", self.as_str()))
    }
}

#[cfg(test)]
mod tests;
