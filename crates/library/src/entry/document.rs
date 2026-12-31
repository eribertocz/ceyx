//! The `ceyx.entry` a person receives, built from the state stored (CON-16.10, CON-48.3).

use ceyx_contracts::document::SafeInteger;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    EntryAction, EntryContract, EntryCreated, EntryCurrentDraft, EntryDocument, EntryEndorsed,
    EntryKind, EntryPersonIdentity, EntryPublishedVersion, EntryStateContentName,
    EntryStateDocument, EntryStatePerson, EntryTrashState, EntryUsedPanel, Identity,
};
use ceyx_roles::{Action, Actions};

use crate::trash::EntryTrash;

/// The one version of `ceyx.entry` this server writes.
const ENTRY_VERSION: &str = "1.0.0";

/// What a person receives of an entry besides its stored state: their `may`, where it is in the
/// trash bin, and how many dashboards they may view use it (CON-48.3).
#[derive(Clone, Debug)]
pub struct Received<'a> {
    /// The identity of the stored state (CON-48.3).
    pub identity: &'a Identity,
    /// The `may` of the person (ROL-9).
    pub may: &'a Actions,
    /// Where it is in the trash bin.
    pub trash: Option<&'a EntryTrash>,
    /// For a library panel, how many dashboards the person may view use it.
    pub used_in: Option<usize>,
}

/// `person` as `ceyx.entry` writes it.
fn person(person: &EntryStatePerson) -> EntryPersonIdentity {
    EntryPersonIdentity {
        issuer: person.issuer.clone(),
        subject: person.subject.clone(),
    }
}

/// The identity of the content `name`: `sha256:` and its digest (CON-48.3).
///
/// # Errors
///
/// [`Failure::internal`] when the digest is not one, which its contract excludes.
pub(crate) fn content_identity(name: &EntryStateContentName) -> Result<Identity, Failure> {
    Identity::parse(&format!("sha256:{}", name.sha256)).ok_or_else(Failure::internal)
}

/// The draft of `state` with no edit saved: the version a restore made it, changed when it was
/// restored, or its first version, changed when it was created (CON-48.3, CON-48.6, STO-6.2);
/// absent when it is the published version.
fn draft_of(state: &EntryStateDocument) -> Result<Option<EntryCurrentDraft>, Failure> {
    let (content, at, by) = match &state.draft {
        Some(draft) => (&draft.content, &draft.at, &draft.by),
        None => (&state.first_version, &state.created.at, &state.created.by),
    };
    let published = state.published.as_ref();
    if published.is_some_and(|published| published.content.sha256 == content.sha256) {
        return Ok(None);
    }
    Ok(Some(EntryCurrentDraft {
        by: person(by),
        changed_at: at.clone(),
        identity: content_identity(content)?,
    }))
}

/// The published version of `state` (CON-48.3).
fn published_of(state: &EntryStateDocument) -> Result<Option<EntryPublishedVersion>, Failure> {
    state
        .published
        .as_ref()
        .map(|published| {
            Ok(EntryPublishedVersion {
                at: published.at.clone(),
                by: person(&published.by),
                identity: content_identity(&published.content)?,
                note: published.note.clone(),
            })
        })
        .transpose()
}

/// `count` as a safe integer.
fn count_of(count: usize) -> Result<SafeInteger, Failure> {
    i64::try_from(count)
        .ok()
        .and_then(SafeInteger::new)
        .ok_or_else(Failure::internal)
}

/// The `may` of a person as `ceyx.entry` writes it, in the order of ROL-2.5.
fn actions(may: &Actions) -> Result<Vec<EntryAction>, Failure> {
    may.names()
        .map(EntryAction::from_text)
        .collect::<Option<Vec<_>>>()
        .ok_or_else(Failure::internal)
}

/// The entry of `state` as the person `received` describes receives it (CON-16.10, CON-48.3):
/// `draft` only with `edit`; `trash` where the entry is in the trash bin. The texts are the
/// author's, written as text (CON-1.7).
///
/// # Errors
///
/// [`Failure::internal`] when a value has no form in the contract, which they all have.
pub fn deliver(
    state: &EntryStateDocument,
    received: &Received<'_>,
) -> Result<EntryDocument, Failure> {
    let published = published_of(state)?;
    let draft = if received.may.contains(Action::Edit) {
        draft_of(state)?
    } else {
        None
    };
    let used_in = received.used_in.map(count_of).transpose()?;
    Ok(EntryDocument {
        contract: EntryContract::CeyxEntry,
        contract_version: ENTRY_VERSION.to_owned(),
        created: EntryCreated {
            at: state.created.at.clone(),
            by: person(&state.created.by),
        },
        dashboard: None,
        description: state.description.clone(),
        draft,
        endorsed: state.endorsed.as_ref().map(|endorsed| EntryEndorsed {
            at: endorsed.at.clone(),
            by: person(&endorsed.by),
        }),
        folder: Some(state.folder.clone()),
        id: state.id.clone(),
        identity: received.identity.clone(),
        kind: EntryKind::from_text(state.kind.as_str()).ok_or_else(Failure::internal)?,
        may: actions(received.may)?,
        model_state: None,
        name: state.name.clone(),
        owner: None,
        public: None,
        published,
        start: None,
        tags: state.tags.clone(),
        trash: received.trash.map(|trash| EntryTrashState {
            from: trash.from.clone(),
            since: trash.since.clone(),
            until: trash.until.clone(),
            with: trash.with.clone(),
        }),
        used_in,
        uses: state.uses.as_ref().map(|uses| {
            uses.iter()
                .map(|panel| EntryUsedPanel {
                    id: panel.id.clone(),
                    version: panel.version.clone(),
                })
                .collect()
        }),
    })
}
