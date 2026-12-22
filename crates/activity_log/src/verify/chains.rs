//! The chains of each day against its digest (CON-15.3, CON-15.11, CON-15.12): every chain
//! listed is there and closed, its records linked by `previous`, its count and head those the
//! digest lists, and each `chain_opened` names the end of its server's chain before.

use std::collections::BTreeMap;

use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{ActivityRecordAct, ActivityRecordDocument, Identity, Uuid};
use ceyx_storage::store::ObjectStore;

use super::findings::{Finding, FindingKind};
use crate::chain::records::{Day, identity_of};
use crate::day::{DayChainRead, chains_of};

/// The findings of the chains of `days`, each with its digest, in order.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when a step is damaged; the failure of the store.
pub(super) async fn verify_chains(
    store: &dyn ObjectStore,
    days: &[(Day, ActivityRecordDocument)],
) -> Result<Vec<Finding>, Failure> {
    let mut findings = Vec::new();
    let mut ends: BTreeMap<String, Identity> = BTreeMap::new();
    for (day, digest) in days {
        let mut stored: BTreeMap<String, DayChainRead> = chains_of(store, day)
            .await?
            .into_iter()
            .map(|chain| (chain.server.as_str().to_owned(), chain))
            .collect();
        for listed in digest.chains.as_deref().unwrap_or_default() {
            let server = listed.server.as_str();
            let Some(chain) = stored.remove(server) else {
                findings.push(Finding::new(
                    day.as_str(),
                    Some(&listed.server),
                    FindingKind::MissingChain,
                ));
                continue;
            };
            let mut finding = |kind, record: Option<&Uuid>| {
                findings.push(Finding::new(day.as_str(), Some(&chain.server), kind).naming(record));
            };
            for (kind, record) in chain_findings(&chain, ends.get(server))? {
                finding(kind, record.as_ref());
            }
            let closing = chain.records.last().filter(|_| chain.is_closed());
            if let Some(closing) = closing {
                let head = identity_of(closing)?;
                let count = closing
                    .count
                    .map(ceyx_contracts::document::SafeInteger::get);
                if head != listed.head || count != Some(listed.count.get()) {
                    finding(FindingKind::WrongCount, Some(&closing.record_id));
                }
                ends.insert(server.to_owned(), head);
            }
        }
        for chain in stored.values() {
            findings.push(Finding::new(
                day.as_str(),
                Some(&chain.server),
                FindingKind::MissingChain,
            ));
        }
    }
    Ok(findings)
}

/// What is wrong with `chain` alone, `previous_end` the closing record of its server's chain
/// before, when it was verified, each with the record it names: for a broken `previous`, the
/// first record whose identity the next one does not name, or the first record of the chain
/// when it does not open the chain or name that end; for a wrong count, the closing record.
fn chain_findings(
    chain: &DayChainRead,
    previous_end: Option<&Identity>,
) -> Result<Vec<(FindingKind, Option<Uuid>)>, Failure> {
    let mut kinds = Vec::new();
    let records = &chain.records;
    let opened = records.first();
    let opens = opened.is_some_and(|first| first.act == ActivityRecordAct::ChainOpened);
    let names_end = previous_end
        .is_none_or(|end| opened.and_then(|first| first.previous.as_ref()) == Some(end));
    let mut broken = (!(opens && names_end)).then(|| opened.map(|first| first.record_id.clone()));
    for pair in records.windows(2) {
        if broken.is_none() && pair[1].previous.as_ref() != Some(&identity_of(&pair[0])?) {
            broken = Some(Some(pair[0].record_id.clone()));
        }
    }
    if let Some(record) = broken {
        kinds.push((FindingKind::BrokenPrevious, record));
    }
    if !chain.is_closed() {
        kinds.push((FindingKind::ChainNotClosed, None));
        return Ok(kinds);
    }
    let count = records
        .last()
        .and_then(|closing| closing.count)
        .map(ceyx_contracts::document::SafeInteger::get);
    let before = i64::try_from(records.len().saturating_sub(1)).ok();
    if count != before {
        let closing = records.last().map(|closing| closing.record_id.clone());
        kinds.push((FindingKind::WrongCount, closing));
    }
    Ok(kinds)
}
