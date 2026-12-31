//! The history of an entry (CON-16.6, CON-68, ROL-5.2): its published versions, read from the steps
//! of its sequence. Nothing more is stored for it, and no step of an entry goes while it lives.

use ceyx_contracts::document::{Identifier, SafeInteger};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    EntryStateContentName, EntryStatePublished, EntryVersionContract, EntryVersionDocument,
    EntryVersionPersonIdentity, Identity,
};
use ceyx_storage::sequence::{SequenceName, StepNumber, StepRead, read_step};
use ceyx_storage::store::ObjectStore;
use ceyx_storage::tree::{ReadFuture, Several};

use super::definition::corrupt;
use crate::entry::{StoredEntry, content_identity, entry_sequence, state_of_body};

/// The one version of `ceyx.entry_version` this server writes.
const ENTRY_VERSION: &str = "1.0.0";

/// What the step `number` of the entry `id` holds as its published version: `None` for a void
/// step, which changes nothing (STO-3.11).
async fn published_at(
    store: &dyn ObjectStore,
    sequence: &SequenceName,
    id: &Identifier,
    number: StepNumber,
) -> Result<Option<Option<EntryStatePublished>>, Failure> {
    let StepRead::Found(step) = read_step(store, sequence, number).await? else {
        return Err(corrupt());
    };
    if step.is_void() {
        return Ok(None);
    }
    let body = step.document().body.as_ref().ok_or_else(corrupt)?;
    Ok(Some(state_of_body(body, id)?.published))
}

/// The published versions of the entry `stored`, the oldest first: one for each step whose
/// `published` is not the one of the step before it (CON-68.1). Its steps are read several at
/// once.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when a step is missing or damaged; the failures of the store.
pub(super) async fn history(
    store: &dyn ObjectStore,
    stored: &StoredEntry,
) -> Result<Vec<EntryStatePublished>, Failure> {
    let id = &stored.state.id;
    let sequence = entry_sequence(id)?;
    let numbers = (1..=stored.last.number().get()).filter_map(StepNumber::new);
    let reads = numbers.map(|number| -> ReadFuture<'_, _> {
        Box::pin(published_at(store, &sequence, id, number))
    });
    let mut reads = Several::new(reads);
    let mut versions: Vec<EntryStatePublished> = Vec::new();
    while let Some(read) = reads.next().await {
        if let Some(Some(published)) = read?
            && versions.last() != Some(&published)
        {
            versions.push(published);
        }
    }
    Ok(versions)
}

/// The content of the version `identity` of the history of `stored`, `None` when the history has
/// no such version, whatever else holds it (CON-62.7).
///
/// # Errors
///
/// As [`history`].
pub(super) async fn version_named(
    store: &dyn ObjectStore,
    stored: &StoredEntry,
    identity: &Identity,
) -> Result<Option<EntryStateContentName>, Failure> {
    let named = |published: &EntryStatePublished| -> Result<bool, Failure> {
        Ok(content_identity(&published.content)? == *identity)
    };
    // The version readers see is the one asked for most: the state read holds it.
    if let Some(published) = &stored.state.published
        && named(published)?
    {
        return Ok(Some(published.content.clone()));
    }
    for published in history(store, stored).await?.into_iter().rev() {
        if named(&published)? {
            return Ok(Some(published.content));
        }
    }
    Ok(None)
}

/// The version `published`, the `number`th of its history, as a person receives it (CON-68.2). Its
/// `summary` enters with 0.10.0.
///
/// # Errors
///
/// [`Failure::internal`] when a value has no form in the contract, which they all have.
pub(super) fn version_document(
    number: usize,
    published: EntryStatePublished,
) -> Result<EntryVersionDocument, Failure> {
    Ok(EntryVersionDocument {
        at: published.at,
        by: EntryVersionPersonIdentity {
            issuer: published.by.issuer,
            subject: published.by.subject,
        },
        contract: EntryVersionContract::CeyxEntryVersion,
        contract_version: ENTRY_VERSION.to_owned(),
        identity: content_identity(&published.content)?,
        note: published.note.filter(|note| !note.is_empty()),
        number: i64::try_from(number)
            .ok()
            .and_then(SafeInteger::new)
            .ok_or_else(Failure::internal)?,
        summary: None,
    })
}
