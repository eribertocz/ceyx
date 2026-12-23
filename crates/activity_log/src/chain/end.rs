//! The state of a chain: what this writer knows of its end, and how it reads the end again
//! after a step it did not see (STO-3.5, STO-8.1, STO-8.3).

use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{ActivityRecordAct, Identity, Uuid};
use ceyx_storage::sequence::{SequenceName, Step, StepNumber, StepRead, end_of, read_step};
use ceyx_storage::store::ObjectStore;

use super::failures::corrupt;
use super::group::read_group;
use super::records::Day;

/// The end of a chain this writer saw.
#[derive(Clone)]
pub(crate) struct ChainEnd {
    /// The last step of the chain.
    pub(crate) step: Step,
    /// The identity of its last record.
    pub(crate) last: Identity,
    /// The number of records of the chain, `chain_opened` included.
    pub(crate) count: usize,
}

/// A chain of one day.
pub(crate) struct DayChain {
    /// The day.
    pub(crate) day: Day,
    /// Its sequence (STO-2.3).
    pub(crate) sequence: SequenceName,
    /// Its end, when this writer saw a step of it.
    pub(crate) end: Option<ChainEnd>,
    /// Whether a step was sent after the end whose answer is not known: it failed, or its write
    /// was dropped (STO-3.17). The end is read again before the next step.
    pub(crate) in_doubt: bool,
}

/// The chain of the writer.
pub(crate) enum Chain {
    /// No chain is open, and the chain of the latest day has no step.
    Absent,
    /// A chain is open.
    Open(DayChain),
    /// The chain of the latest day ends with `chain_closed`: nothing is written to it.
    Closed,
}

/// What reading the end of a chain found.
pub(crate) enum Found {
    /// The chain is open, with this end, or none when it has no step.
    Open(Option<ChainEnd>),
    /// The chain ends with the `chain_closed` of this identity.
    Closed(Identity),
}

/// The end of a chain as it was read.
pub(crate) struct EndRead {
    /// What was found.
    pub(crate) found: Found,
    /// The identifiers of the records after the end the writer knew, in the order of the chain.
    pub(crate) record_ids: Vec<Uuid>,
}

/// The end of `chain` in `store` (STO-3.5): its last step, by [`end_of`], and the records of
/// the steps after the end this writer knew, read strictly (CON-41.1).
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when a step is damaged or the chain is shorter than the end this writer
/// saw; otherwise the failure of the store.
pub(crate) async fn read_end(
    store: &dyn ObjectStore,
    chain: &DayChain,
) -> Result<EndRead, Failure> {
    let Some(last) = end_of(store, &chain.sequence).await? else {
        return match chain.end {
            Some(_) => Err(corrupt()),
            None => Ok(EndRead {
                found: Found::Open(None),
                record_ids: Vec::new(),
            }),
        };
    };
    let (mut count, known) = chain
        .end
        .as_ref()
        .map_or((0, None), |end| (end.count, Some(end.step.number())));
    if known.is_some_and(|number| number > last.number()) {
        return Err(corrupt());
    }
    let mut next = known.map_or(Some(StepNumber::FIRST), StepNumber::next);
    let mut tail = None;
    let mut record_ids = Vec::new();
    while let Some(number) = next.filter(|number| *number <= last.number()) {
        let step = match read_step(store, &chain.sequence, number).await? {
            StepRead::Found(step) => step,
            StepRead::Absent => return Err(corrupt()),
        };
        let mut group = read_group(&step)?;
        count += group.record_ids.len();
        record_ids.append(&mut group.record_ids);
        tail = Some(group);
        next = number.next();
    }
    let found = match tail {
        None => Found::Open(chain.end.clone()),
        Some(group) if group.last_act == ActivityRecordAct::ChainClosed => {
            Found::Closed(group.last)
        }
        Some(group) => Found::Open(Some(ChainEnd {
            step: last,
            last: group.last,
            count,
        })),
    };
    Ok(EndRead { found, record_ids })
}
