//! What an act of the library changed, for the event streams (CON-14.13): the folders it names
//! and whether it changed who may see or do what, worked out from the state the index holds
//! before the act and the state storage holds after it, which the index then keeps; and the version
//! it published (CON-14.14). So an act is told once: when its "done" comes back by the feed, the
//! index holds it already.

use std::sync::{Mutex, PoisonError};

use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{EntryStateDocument, Identity};
use ceyx_events::{ActFuture, LibraryAct, LibraryActs, LibraryViews, PublishedVersion};
use ceyx_index::library::{Freshness, LibraryIndex};
use ceyx_library::entry::state_of_body;
use ceyx_storage::removal::{SequenceState, read_sequence, read_sequence_after};
use ceyx_storage::sequence::{SequenceName, Step, StepNumber, StepPlace, StepRead, read_step};
use ceyx_storage::store::ObjectStore;
use ceyx_web_door::library::ActedOn;

use super::folder_access::{Change, FoldersSeen, changed_folders};
use super::handlers::ServerPorts;
use super::index_start::is_corrupt;
use super::shared::Shared;

/// The prefix of the sequences of entries (STO-2.3).
const ENTRIES: &str = "entries/";

/// The prefix of the sequences of grants (STO-2.3).
const GRANTS: &str = "grants/";

/// The kind of an entry that is a dashboard.
const DASHBOARD: &str = "dashboard";

/// The sequence of the folder tree (STO-2.3).
const FOLDERS: &str = "folders";

/// The index asked by the rounds that feed it, which do not wait for themselves.
struct OwnRounds;

impl Freshness for OwnRounds {
    fn behind(&self) -> Result<(), Failure> {
        Ok(())
    }

    fn is_unsettled(&self, _: &SequenceName) -> bool {
        false
    }
}

/// What an act changed, and who may view what before and after it.
type Told = (LibraryAct, Box<dyn LibraryViews>);

impl LibraryActs for ServerPorts {
    fn act_of<'a>(&'a self, place: &'a StepPlace) -> ActFuture<'a> {
        Box::pin(async move { change_of(self.0, &place.sequence).await })
    }
}

/// Tells the event streams of this server what each act it made since the last call changed,
/// and keeps it in the index, before the act is answered: the server that made a change sees
/// it at once (STO-5.3, CON-14.13). What fails here is read again, and told, when its "done"
/// comes back by the feed.
pub(super) async fn tell_own_acts(shared: &Shared) {
    let _applying = shared.library.applying.lock().await;
    for on in shared.library.own_acts.take() {
        tell_own_act(shared, on).await;
    }
}

/// The acts this server made and has not told yet.
#[derive(Default)]
pub(crate) struct OwnActs(Mutex<Vec<ActedOn>>);

impl OwnActs {
    /// Notes an act made on `on`.
    pub(super) fn note(&self, on: ActedOn) {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(on);
    }

    /// The acts noted since the last call.
    fn take(&self) -> Vec<ActedOn> {
        std::mem::take(&mut self.0.lock().unwrap_or_else(PoisonError::into_inner))
    }
}

/// As [`tell_own_acts`], for the act on `on`.
async fn tell_own_act(shared: &Shared, on: ActedOn) {
    let name = match on {
        ActedOn::Entry(id) => format!("{ENTRIES}{}", id.as_str()),
        ActedOn::Folders => FOLDERS.to_owned(),
        ActedOn::Grants(id) => format!("{GRANTS}{}", id.as_str()),
    };
    let Ok(sequence) = SequenceName::new(&name) else {
        return;
    };
    if let Ok(Some((act, views))) = change_of(shared, &sequence).await {
        let _ = shared.streams.library_acted(&act, views.as_ref());
    }
}

/// What changed in the sequence `sequence` of the library since the state the index holds,
/// which then holds the state storage gives; `None` when nothing did, or when the sequence is
/// damaged: its state stays the one held (STO-3.7).
///
/// # Errors
///
/// The failure of storage: the index is left as it was.
async fn change_of(shared: &Shared, sequence: &SequenceName) -> Result<Option<Told>, Failure> {
    match read_change(shared, sequence).await {
        Err(failure) if is_corrupt(&failure) => Ok(None),
        read => read,
    }
}

/// As [`change_of`], with the failure of a damaged sequence.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when a step read is damaged; the failure of storage.
async fn read_change(shared: &Shared, sequence: &SequenceName) -> Result<Option<Told>, Failure> {
    let library = &shared.library;
    let before = library.index.folder_view(&OwnRounds)?;
    let entry = entry_of(sequence);
    let entry_before = held_entry(&library.index, entry.as_ref())?;
    let known = match &entry_before {
        Some((number, _)) => Some(*number),
        None if sequence.as_str() == FOLDERS => {
            before.tree().and_then(|tree| tree.last()).map(Step::number)
        }
        None => None,
    };
    let read = read_after(shared.store, sequence, known).await?;
    if last_of(&read).is_none_or(|last| known.is_some_and(|known| last <= known)) {
        return Ok(None);
    }
    library
        .index
        .take(shared.store, &library.forms, read)
        .await?;
    let after = library.index.folder_view(&OwnRounds)?;
    let grants = grants_of(sequence);
    let mut published = None;
    let (folders, change) = if entry.is_some() {
        let entry_after = held_entry(&library.index, entry.as_ref())?;
        let states = [entry_before, entry_after].map(|held| held.map(|(_, state)| state));
        published = published_by(&states)?;
        let mut folders: Vec<Identifier> = states.into_iter().flatten().map(folder_of).collect();
        folders.dedup();
        (folders, Change::Entry)
    } else if let Some(folder) = &grants {
        if before.grants(folder) == after.grants(folder) {
            return Ok(None);
        }
        (vec![folder.clone()], Change::Grants(folder))
    } else {
        (changed_folders(&before, &after), Change::Tree)
    };
    let views = FoldersSeen::new(before, after, shared.grants.clone(), change);
    let act = LibraryAct {
        folders,
        grants_changed: match change {
            Change::Entry => false,
            Change::Grants(_) => true,
            Change::Tree => views.access_changed(),
        },
        published,
    };
    Ok(Some((act, Box::new(views))))
}

/// The entry of `sequence`, when it is one of an entry.
fn entry_of(sequence: &SequenceName) -> Option<Identifier> {
    sequence
        .as_str()
        .strip_prefix(ENTRIES)
        .and_then(Identifier::parse)
}

/// The folder whose grants `sequence` holds, when it is one of grants.
fn grants_of(sequence: &SequenceName) -> Option<Identifier> {
    sequence
        .as_str()
        .strip_prefix(GRANTS)
        .and_then(Identifier::parse)
}

/// The version of a dashboard that the act between the states `before` and `after` published; `None`
/// when it published none.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when the content published has no identity.
fn published_by(
    [before, after]: &[Option<EntryStateDocument>; 2],
) -> Result<Option<PublishedVersion>, Failure> {
    let Some(after) = after else {
        return Ok(None);
    };
    let was = before.as_ref().and_then(|before| before.published.as_ref());
    let Some(published) = after.published.as_ref().filter(|now| was != Some(*now)) else {
        return Ok(None);
    };
    if after.kind.as_str() != DASHBOARD {
        return Ok(None);
    }
    let version = Identity::parse(&format!("sha256:{}", published.content.sha256));
    Ok(Some(PublishedVersion {
        dashboard: after.id.clone(),
        folder: folder_of(after.clone()),
        version: version.ok_or(Failure::new(ErrorCode::STO_CORRUPT))?,
    }))
}

/// The last step the index knows of the entry `id` and its state; `None` when the index holds no such
/// entry.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when its state is damaged; [`Failure::internal`] when the lock of the
/// index is broken.
fn held_entry(
    index: &LibraryIndex,
    id: Option<&Identifier>,
) -> Result<Option<(StepNumber, EntryStateDocument)>, Failure> {
    let Some(id) = id else {
        return Ok(None);
    };
    index
        .entry_state(id)?
        .map(|state| Ok((state.number, state_of_body(&state.body, id)?)))
        .transpose()
}

/// The folder of the entry whose state is `state`, or the one it left.
fn folder_of(state: EntryStateDocument) -> Identifier {
    state.trash.map_or(state.folder, |trash| trash.from)
}

/// The number of the last step of `read`.
fn last_of(read: &SequenceState) -> Option<StepNumber> {
    match read {
        SequenceState::Open { last, .. } => last.as_ref().map(Step::number),
        SequenceState::Gone { last, .. } => Some(last.number()),
    }
}

/// The sequence `sequence` read from its step `known` on, or whole when no step is known or it
/// was removed since (STO-9.8).
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when a step read is damaged; the failure of storage.
async fn read_after(
    store: &dyn ObjectStore,
    sequence: &SequenceName,
    known: Option<StepNumber>,
) -> Result<SequenceState, Failure> {
    if let Some(number) = known
        && let StepRead::Found(step) = read_step(store, sequence, number).await?
    {
        return read_sequence_after(store, step).await;
    }
    read_sequence(store, sequence).await
}
