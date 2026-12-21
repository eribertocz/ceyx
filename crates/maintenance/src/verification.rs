//! The monthly verification (STO-11.6, CON-53.3): a turn takes `start`, verifies every content
//! object against its name, and creates `done` with the number of damaged objects found. Health
//! on every server shows the `damaged` of the last `done` step ([`last_damaged`]); the names of
//! the damaged objects, which hold only hashes and numbers (STO-10.3), go only to the log of the
//! server that ran the turn. A damaged object is never served and never deleted by Ceyx.

use ceyx_contracts::document::ContractName;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{WorkStepPhase, read_work_step};
use ceyx_storage::check::check_store;
use ceyx_storage::sequence::{StepRead, read_step, state_of};
use ceyx_storage::store::ObjectStore;
use ceyx_storage::work::{
    VerificationPhase, Work, WorkStep, read_work, take_work, verification_due,
};

use crate::turn::{Turns, body_of};

/// How a turn of verification ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verified {
    /// No `start` was due.
    NotDue,
    /// Another server took the turn.
    Taken,
    /// This server verified the store, and found this many damaged content objects.
    Done(u64),
}

impl Turns<'_, '_> {
    /// The turn of verification, when it is due (CON-53.4).
    ///
    /// # Errors
    ///
    /// The failures of storage and of the feed.
    pub async fn verification_turn(&self) -> Result<Verified, Failure> {
        let store = self.writer.store;
        let clock = self.writer.clock;
        let held = read_work(store, Work::Verification).await?;
        if !verification_due(store, clock, &held, self.settings.verify_every).await? {
            return Ok(Verified::NotDue);
        }
        let start = WorkStep::Verification(VerificationPhase::Start);
        let Some(started) = take_work(self.writer, &held, &start).await? else {
            return Ok(Verified::Taken);
        };
        self.notice(&started).await?;
        let report = check_store(store).await?;
        let damaged =
            u64::try_from(report.damaged_contents().len()).map_err(|_| Failure::internal())?;
        for name in report.damaged_contents() {
            tracing::warn!(event = "content_damaged", object = name.as_str());
        }
        let held = read_work(store, Work::Verification).await?;
        let done = WorkStep::Verification(VerificationPhase::Done { damaged });
        if let Some(step) = take_work(self.writer, &held, &done).await? {
            self.notice(&step).await?;
        }
        Ok(Verified::Done(damaged))
    }
}

/// The `damaged` of the last `done` step of `work/verification`, `None` before the first
/// (STO-11.6, CON-67.5): a `start` of a turn under way is passed over.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when a step is damaged; the failure of the store.
pub async fn last_damaged(store: &dyn ObjectStore) -> Result<Option<u64>, Failure> {
    let held = read_work(store, Work::Verification).await?;
    let Some((step, said)) = held.state() else {
        return Ok(None);
    };
    if let WorkStep::Verification(VerificationPhase::Done { damaged }) = said {
        return Ok(Some(*damaged));
    }
    let mut current = step.clone();
    while let Some(previous) = current.number().previous() {
        let StepRead::Found(found) = read_step(store, current.sequence(), previous).await? else {
            return Err(Failure::new(ceyx_contracts::error::ErrorCode::STO_CORRUPT));
        };
        let Some(state) = state_of(store, Some(found)).await? else {
            return Ok(None);
        };
        let document =
            body_of(&state, ContractName::WorkStep).and_then(|read| read_work_step(&read).ok());
        if let Some(document) = document
            && document.phase == Some(WorkStepPhase::Done)
        {
            return Ok(document
                .damaged
                .and_then(|damaged| u64::try_from(damaged.get()).ok()));
        }
        current = state;
    }
    Ok(None)
}
