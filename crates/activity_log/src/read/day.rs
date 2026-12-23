//! The records of a day of the log as a reader receives them (STO-8.2): of its joined day when it
//! has one, of its chains otherwise. What was read is kept from one page to the next.

use std::collections::BTreeMap;
use std::sync::Arc;

use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentLimits, MaxDepth, MaxDocumentBytes, canonical_bytes,
    read_document,
};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    ActivityDayRecordsItemDelivered, ActivityJoinedContentName, ActivityJoinedDocument, Uuid,
    read_activity_day, read_activity_joined,
};
use ceyx_storage::sequence::{
    ContentName, SequenceName, StepNumber, StepRead, read_content, read_step,
};
use ceyx_storage::store::{ObjectStore, ReadOutcome};
use ceyx_storage::tree::{ReadFuture, Several};
use ceyx_text::normalization::is_nfc;

use super::kept::{KeptSteps, Records};
use super::outcome::Delivered;
use crate::chain::failures::corrupt;
use crate::chain::group::records_of;
use crate::chain::records::Day;
use crate::day::{is_whole_joined, joined_sequence};

/// The most bytes of a part of a joined day: 20 MB (CON-58.4).
const MOST_PART_BYTES: u64 = 20_000_000;

/// The greatest depth of a part (CON-58.4).
const DEEPEST_PART: u32 = 32;

/// The most bytes of a joined day: 1 MB (CON-57.3).
const MOST_JOINED_BYTES: u64 = 1_000_000;

/// The greatest depth of a joined day (CON-57.3).
const DEEPEST_JOINED: u32 = 3;

/// The chains of a day as the list of the log names them: the highest step listed of each, by
/// its server.
pub(super) type ListedChains = BTreeMap<String, u64>;

/// Every day the log holds a chain or a joined day of, in order, with its chains: one list of
/// `activity/`.
///
/// # Errors
///
/// The failure of the store.
pub(super) async fn days_of(
    store: &dyn ObjectStore,
) -> Result<BTreeMap<Day, ListedChains>, Failure> {
    let mut days: BTreeMap<Day, ListedChains> = BTreeMap::new();
    for name in store.list("activity/").await? {
        let mut segments = name.as_str().split('/').skip(1);
        let (Some(day), Some(server)) = (segments.next().and_then(Day::parse), segments.next())
        else {
            continue;
        };
        let chains = days.entry(day).or_default();
        if Uuid::parse(server).is_none() {
            continue;
        }
        let number = segments.nth(1).and_then(|number| number.parse().ok());
        let highest = chains.entry(server.to_owned()).or_default();
        *highest = number.unwrap_or(0).max(*highest);
    }
    Ok(days)
}

/// Every record of the chains `listed` of `day`, one group for each step: the steps not kept are
/// read several at once up to the last one listed, then forward until one is absent (STO-3.5).
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when a step is damaged; the failure of the store.
pub(super) async fn records_of_chains(
    store: &dyn ObjectStore,
    kept: &KeptSteps,
    day: &Day,
    listed: &ListedChains,
) -> Result<Vec<Records>, Failure> {
    let mut groups = Vec::new();
    for (server, highest) in listed {
        let server = Uuid::parse(server).ok_or_else(Failure::internal)?;
        let chain = day.chain_of(&server)?;
        let numbers = (1..=*highest).map_while(StepNumber::new);
        let reads = numbers.map(|number| -> ReadFuture<'_, _> {
            Box::pin(records_of_step(store, kept, day, (&chain, &server), number))
        });
        let mut reads = Several::new(reads);
        let mut next = Some(StepNumber::FIRST);
        while let Some(records) = reads.next().await {
            let Some(records) = records? else {
                break;
            };
            groups.push(records);
            next = next.and_then(StepNumber::next);
        }
        while let Some(number) = next
            && let Some(records) =
                records_of_step(store, kept, day, (&chain, &server), number).await?
        {
            groups.push(records);
            next = number.next();
        }
    }
    Ok(groups)
}

/// The records of the step `number` of `chain`, the chain of `server` on `day`, or `None` when
/// it is absent.
async fn records_of_step(
    store: &dyn ObjectStore,
    kept: &KeptSteps,
    day: &Day,
    (chain, server): (&SequenceName, &Uuid),
    number: StepNumber,
) -> Result<Option<Records>, Failure> {
    let place = (day.clone(), server.as_str().to_owned(), number.get());
    if let Some(records) = kept.records(&place)? {
        return Ok(Some(records));
    }
    let StepRead::Found(step) = read_step(store, chain, number).await? else {
        return Ok(None);
    };
    let records = Arc::new(records_of(&step)?);
    kept.keep_records(place, &records)?;
    Ok(Some(records))
}

/// The joined day of `day`, when its step exists.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when it is damaged (CON-57.3); the failure of the store.
pub(super) async fn joined_of(
    store: &dyn ObjectStore,
    kept: &KeptSteps,
    day: &Day,
) -> Result<Option<Arc<ActivityJoinedDocument>>, Failure> {
    if let Some(joined) = kept.joined(day)? {
        return Ok(Some(joined));
    }
    let StepRead::Found(step) = read_step(store, &joined_sequence(day)?, StepNumber::FIRST).await?
    else {
        return Ok(None);
    };
    let body = step.document().body.as_ref().ok_or_else(corrupt)?;
    let read = strict(
        &canonical_bytes(&body.as_read),
        ContractName::ActivityJoined,
        MOST_JOINED_BYTES,
        DEEPEST_JOINED,
    )?;
    let joined = read_activity_joined(&read).map_err(|_| corrupt())?;
    if !is_whole_joined(&joined, day) {
        return Err(corrupt());
    }
    let joined = Arc::new(joined);
    kept.keep_joined(day, &joined)?;
    Ok(Some(joined))
}

/// The records of the part `number` of the joined day `day`, named `part`, each with the outcome
/// it delivers (CON-58.3).
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when it is absent or damaged; the failure of the store.
pub(super) async fn records_of_part(
    store: &dyn ObjectStore,
    kept: &KeptSteps,
    day: &Day,
    (number, part): (usize, &ActivityJoinedContentName),
) -> Result<Records, Failure> {
    let number = u64::try_from(number).map_err(|_| Failure::internal())?;
    let place = (day.clone(), String::new(), number);
    if let Some(records) = kept.records(&place)? {
        return Ok(records);
    }
    let digest = digest_of(&part.sha256).ok_or_else(corrupt)?;
    let generation = u32::try_from(part.generation.get()).map_err(|_| corrupt())?;
    let name = ContentName::new(digest, generation)?;
    let ReadOutcome::Found(bytes) = read_content(store, &name, MOST_PART_BYTES).await? else {
        return Err(corrupt());
    };
    let read = strict(
        &bytes,
        ContractName::ActivityDay,
        MOST_PART_BYTES,
        DEEPEST_PART,
    )?;
    let part = read_activity_day(&read).map_err(|_| corrupt())?;
    let mut records = Vec::with_capacity(part.records.len());
    for item in part.records {
        let mut record = *item.record;
        if let Some(outcome) = item.delivered {
            record.outcome = match outcome {
                ActivityDayRecordsItemDelivered::Done => Delivered::Done.outcome(),
                ActivityDayRecordsItemDelivered::NotDone => Delivered::NotDone.outcome(),
            };
        }
        records.push(record);
    }
    let records = Arc::new(records);
    kept.keep_records(place, &records)?;
    Ok(records)
}

/// `bytes` read strictly as `contract` of version `1.0.0` within `bytes_at_most` and `depth`.
fn strict(
    bytes: &[u8],
    contract: ContractName,
    bytes_at_most: u64,
    depth: u32,
) -> Result<ceyx_contracts::document::ReadDocument, Failure> {
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(bytes_at_most).ok_or_else(Failure::internal)?,
        depth: MaxDepth::new(depth).ok_or_else(Failure::internal)?,
    };
    let versions = [ContractVersion::parse("1.0.0").ok_or_else(Failure::internal)?];
    read_document(bytes, contract, &versions, limits, &is_nfc).map_err(|_| corrupt())
}

/// The 32 bytes of 64 lowercase hexadecimal digits, or `None`.
fn digest_of(text: &str) -> Option<[u8; 32]> {
    let digits = text.as_bytes();
    if digits.len() != 64 {
        return None;
    }
    let mut digest = [0_u8; 32];
    for (place, pair) in digits.chunks(2).enumerate() {
        let high = char::from(*pair.first()?).to_digit(16)?;
        let low = char::from(*pair.get(1)?).to_digit(16)?;
        if pair.iter().any(u8::is_ascii_uppercase) {
            return None;
        }
        *digest.get_mut(place)? = u8::try_from(high * 16 + low).ok()?;
    }
    Some(digest)
}
