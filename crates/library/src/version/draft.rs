//! The current draft of an entry (STO-6.2, CON-48.3, CON-48.6): its first version, or the version a
//! restore made the draft, followed by the edits saved after it.

use ceyx_contracts::document::DocumentIdentity;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    EntryStateContentName, EntryStateDocument, EntryStateKind, Identity,
};
use ceyx_storage::draft::{ApplyEdit, Draft, read_draft_after};
use ceyx_storage::sequence::{SequenceName, StepNumber, end_of};
use ceyx_storage::store::ObjectStore;

use super::definition::{Definition, content_name, corrupt, read_definition};
use crate::entry::content_identity;

/// The current draft.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CurrentDraft {
    /// Its identity.
    pub(crate) identity: Identity,
    /// The content that holds it, `None` when edits were saved after that content.
    pub(crate) content: Option<EntryStateContentName>,
    /// What it holds.
    pub(crate) definition: Definition,
}

/// The sequence of the draft of `state`, `drafts/<id>` (STO-2.3).
fn sequence_of(state: &EntryStateDocument) -> Result<SequenceName, Failure> {
    SequenceName::new(&format!("drafts/{}", state.id.as_str()))
}

/// The number of the last step of the draft of `state`, 0 when it has none: the `after` of a
/// restore (CON-48.6).
///
/// # Errors
///
/// The failures of the store.
pub(super) async fn last_edit(
    store: &dyn ObjectStore,
    state: &EntryStateDocument,
) -> Result<u64, Failure> {
    let last = end_of(store, &sequence_of(state)?).await?;
    Ok(last.map_or(0, |last| last.number().get()))
}

/// The content the draft of `state` starts from, and the step after which its edits are applied.
fn start_of(
    state: &EntryStateDocument,
) -> Result<(&EntryStateContentName, Option<StepNumber>), Failure> {
    let Some(draft) = &state.draft else {
        return Ok((&state.first_version, None));
    };
    let after = u64::try_from(draft.after.get()).map_err(|_| corrupt())?;
    Ok((&draft.content, StepNumber::new(after)))
}

/// The current draft of the entry of `state`, its edits applied by `edits`.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when a content or a step it needs is missing or damaged; the failure of
/// `edits`; the failures of the store.
pub(crate) async fn current_draft(
    store: &dyn ObjectStore,
    state: &EntryStateDocument,
    edits: &dyn ApplyEdit,
) -> Result<CurrentDraft, Failure> {
    let (content, after) = start_of(state)?;
    let last = last_edit(store, state).await?;
    if last <= after.map_or(0, StepNumber::get) {
        return Ok(CurrentDraft {
            identity: content_identity(content)?,
            content: Some(content.clone()),
            definition: read_definition(store, state.kind, content).await?,
        });
    }
    if state.kind == EntryStateKind::LibraryPanel {
        // An edit is of a dashboard (CON-5.1): a library panel has none.
        return Err(corrupt());
    }
    let draft = Draft {
        sequence: sequence_of(state)?,
        first_version: content_name(content)?,
    };
    let held = read_draft_after(store, &draft, after, edits).await?;
    let definition = Definition::Dashboard(Box::new(held.version().clone()));
    let identity = DocumentIdentity::of(&definition.bytes(), &ceyx_crypto::sha256);
    Ok(CurrentDraft {
        identity: Identity::parse(identity.as_str()).ok_or_else(Failure::internal)?,
        content: None,
        definition,
    })
}
