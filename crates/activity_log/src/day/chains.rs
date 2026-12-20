//! The chains of one day, read whole from storage (STO-2.3, STO-8.6, CON-15.10).

use std::collections::BTreeSet;

use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{ActivityRecordAct, ActivityRecordDocument, Uuid};
use ceyx_storage::sequence::{SequenceName, Step, StepNumber, StepRead, read_step};
use ceyx_storage::store::ObjectStore;

use crate::chain::group::records_of;
use crate::chain::records::Day;

/// The characters of a server identity, hyphenated (STO-2.3).
const SERVER_LENGTH: usize = 36;

/// One chain of a day, as storage holds it.
#[derive(Clone, Debug)]
pub(crate) struct DayChainRead {
    /// The server that writes it.
    pub(crate) server: Uuid,
    /// Its sequence.
    pub(crate) sequence: SequenceName,
    /// Its records, in the order of its steps.
    pub(crate) records: Vec<ActivityRecordDocument>,
    /// Its last step.
    pub(crate) last: Option<Step>,
}

impl DayChainRead {
    /// Whether its last record is `chain_closed` (CON-15.11).
    pub(crate) fn is_closed(&self) -> bool {
        self.records
            .last()
            .is_some_and(|record| record.act == ActivityRecordAct::ChainClosed)
    }
}

/// The servers whose chains of `day` have a step, in byte order of their identity: one list of
/// `activity/<day>/` (STO-3.5).
///
/// # Errors
///
/// The failure of the store.
pub(crate) async fn servers_of(store: &dyn ObjectStore, day: &Day) -> Result<Vec<Uuid>, Failure> {
    let prefix = format!("activity/{}/", day.as_str());
    let names = store.list(&prefix).await?;
    let servers: BTreeSet<String> = names
        .iter()
        .filter_map(|name| {
            let rest = name.as_str().strip_prefix(&prefix)?;
            let (server, _) = rest.split_once('/')?;
            (server.len() == SERVER_LENGTH).then(|| server.to_owned())
        })
        .collect();
    Ok(servers
        .iter()
        .filter_map(|server| Uuid::parse(server))
        .collect())
}

/// The chain of `server` on `day`, every step from 1 to the first absent one, each read
/// strictly (CON-41.1).
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when a step is damaged; the failure of the store.
pub(crate) async fn read_chain(
    store: &dyn ObjectStore,
    day: &Day,
    server: &Uuid,
) -> Result<DayChainRead, Failure> {
    let sequence = day.chain_of(server)?;
    let mut records = Vec::new();
    let mut last = None;
    let mut number = Some(StepNumber::FIRST);
    while let Some(current) = number {
        match read_step(store, &sequence, current).await? {
            StepRead::Found(step) => {
                records.extend(records_of(&step)?);
                last = Some(step);
                number = current.next();
            }
            StepRead::Absent => break,
        }
    }
    Ok(DayChainRead {
        server: server.clone(),
        sequence,
        records,
        last,
    })
}

/// Every chain of `day`, in byte order of their server.
///
/// # Errors
///
/// As [`read_chain`].
pub(crate) async fn chains_of(
    store: &dyn ObjectStore,
    day: &Day,
) -> Result<Vec<DayChainRead>, Failure> {
    let mut chains = Vec::new();
    for server in servers_of(store, day).await? {
        chains.push(read_chain(store, day, &server).await?);
    }
    Ok(chains)
}
