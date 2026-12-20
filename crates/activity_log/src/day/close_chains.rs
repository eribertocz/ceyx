//! Closing the chains a day left open (STO-8.3, CON-15.11): the day-close work creates the
//! chain's next step with the closing record, and "create" decides against a late write of
//! its server.

use std::collections::VecDeque;

use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{ActivityRecordDocument, Identity, Uuid};
use ceyx_storage::sequence::{NewStep, StepHolding, StepWriter, WriteOutcome};

use super::chains::{DayChainRead, chains_of, read_chain};
use crate::chain::failures::corrupt;
use crate::chain::group::{Waiting, next_group};
use crate::chain::records::{Closer, Day, chain_closed, identity_of};

/// The most times a chain is read again after its server took the step first.
const MOST_TRIES: usize = 10;

/// A closed chain of a day, as `day_closed` lists it (CON-15.12).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClosedChain {
    /// The server whose chain it is.
    pub server: Uuid,
    /// The identity of its `chain_closed`.
    pub head: Identity,
    /// The `count` of its `chain_closed`.
    pub count: i64,
}

/// Closes every chain of `day` left open, as the server of `steps` (STO-8.3), and answers every
/// chain of the day, closed, in byte order of their server. A chain left open gets one step
/// holding `chain_closed`, with `actor` of kind `system` naming the server of `steps` and
/// `object` of kind `log` naming the chain (CON-15.11). When its server writes first, the chain
/// is read again and closed after that step.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when a chain is damaged, or still taken after 10 tries; the failures of
/// the store and of [`StepWriter::write`].
pub async fn close_open_chains(
    steps: &StepWriter<'_>,
    day: &str,
) -> Result<Vec<ClosedChain>, Failure> {
    let day = Day::parse(day).ok_or_else(Failure::internal)?;
    let mut closed = Vec::new();
    for chain in chains_of(steps.store, &day).await? {
        closed.push(close_chain(steps, &day, chain).await?);
    }
    Ok(closed)
}

/// Closes `chain` when it is open, and answers it closed.
async fn close_chain(
    steps: &StepWriter<'_>,
    day: &Day,
    mut chain: DayChainRead,
) -> Result<ClosedChain, Failure> {
    for _ in 0..MOST_TRIES {
        if chain.is_closed() {
            return closed_of(&chain);
        }
        let last = chain.records.last().ok_or_else(corrupt)?;
        let closing = chain_closed(
            steps,
            &chain.sequence,
            identity_of(last)?,
            chain.records.len(),
            Closer::DayClose,
        )?;
        let mut waiting = VecDeque::from([Waiting {
            record: closing,
            given: false,
        }]);
        let previous = Some(identity_of(last)?);
        let group = next_group(&mut waiting, previous)?.ok_or_else(Failure::internal)?;
        let step = NewStep {
            holding: StepHolding::Change(group.body),
            record_id: None,
            claim: None,
        };
        match steps
            .write(&chain.sequence, chain.last.as_ref(), step)
            .await?
        {
            WriteOutcome::Written(_) | WriteOutcome::Taken(_) => {
                chain = read_chain(steps.store, day, &chain.server).await?;
            }
        }
    }
    Err(corrupt())
}

/// The closed chain `chain`, from its `chain_closed`.
fn closed_of(chain: &DayChainRead) -> Result<ClosedChain, Failure> {
    let closing: &ActivityRecordDocument = chain.records.last().ok_or_else(corrupt)?;
    let count = closing.count.ok_or_else(corrupt)?.get();
    Ok(ClosedChain {
        server: chain.server.clone(),
        head: identity_of(closing)?,
        count,
    })
}
