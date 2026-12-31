//! The state an act of CON-16.12 gives an entry, and what it claims, releases and stores
//! (CON-16.8, CON-16.14, CON-15.16, ROL-3.5, ROL-10.1).

use ceyx_contracts::document::{Identifier, Node};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{
    Date, EntryStateDocument, EntryStateEndorsed, EntryStatePerson, EntryStateTrash,
};
use ceyx_roles::{Action, Actions, Item, Place, may};
use ceyx_storage::tree::{HeldTree, TreeChange};

use super::check::{EntryInput, Planned, claim_of, holds, refused};
use super::place::EntryPlace;
use super::request::EntryChange;
use super::state::StoredEntry;
use crate::folder::{
    FolderPlace, FolderReading, Viewer, new_personal_folder, personal_folder_id_in,
    personal_folder_name, read_place,
};

/// An object of members.
pub(crate) fn object(members: Vec<(&str, Node)>) -> Node {
    Node::Object(
        members
            .into_iter()
            .map(|(name, node)| (name.to_owned(), node))
            .collect(),
    )
}

/// `folder` as the member `folder` of a record (CON-15.16).
fn folder_member(folder: &Identifier) -> Node {
    object(vec![("folder", Node::Text(folder.as_str().to_owned()))])
}

/// A folder an act places an entry in: the session's `may` there and whether it is shared,
/// and the change that stores the person's own personal folder when it is not stored yet
/// (ROL-10.1).
pub(crate) struct Destination {
    /// The `may` of the session on the folder.
    pub(crate) may: Actions,
    /// Whether the folder is a shared one (CON-16.20).
    pub(crate) shared: bool,
    /// The change that stores the personal folder.
    pub(crate) stored: Option<TreeChange>,
}

/// The folder `id` of `tree` as a place for the entry, read from storage.
///
/// # Errors
///
/// `CYX_LIB_NOT_FOUND` when it is not a folder out of the trash bin the session sees, nor the
/// person's own personal folder not stored yet; the failures of the store.
pub(crate) async fn destination(
    reading: FolderReading<'_>,
    viewer: &Viewer<'_>,
    day: &Date,
    tree: &HeldTree,
    id: &Identifier,
) -> Result<Destination, Failure> {
    let asker = &viewer.asker;
    if tree.folder(id).is_some_and(|folder| !folder.in_trash()) {
        let place = read_place(reading.store, tree, id).await?;
        let may = place.may(asker, Item::Folder, reading.roles);
        if may.is_empty() {
            return Err(refused(ErrorCode::LIB_NOT_FOUND));
        }
        let shared = matches!(place, FolderPlace::Shared(_));
        return Ok(Destination {
            may,
            shared,
            stored: None,
        });
    }
    let owner = viewer.owner();
    if tree.folder(id).is_some()
        || *id != personal_folder_id_in(tree, &owner)?
        || !asker.may_ever(Action::PersonalFolder)
    {
        return Err(refused(ErrorCode::LIB_NOT_FOUND));
    }
    let name = personal_folder_name(viewer.name, &owner);
    let stored = new_personal_folder(id.clone(), &owner, name, day.clone());
    Ok(Destination {
        may: may(asker, Item::Folder, Place::Personal(asker.person)),
        shared: false,
        stored: Some(TreeChange::Create(stored)),
    })
}

/// The person of the session as the state writes it.
fn person_of(input: &EntryInput<'_>) -> EntryStatePerson {
    person_in(input.viewer)
}

/// The person who asks as the state writes them.
pub(crate) fn person_in(viewer: &Viewer<'_>) -> EntryStatePerson {
    let person = viewer.asker.person;
    EntryStatePerson {
        issuer: person.issuer.clone(),
        subject: person.subject.clone(),
    }
}

/// The plan of an act that changes only fields of the state, without a name or a folder.
pub(crate) fn plain(
    state: EntryStateDocument,
    before: Option<Node>,
    after: Option<Node>,
) -> Planned {
    Planned {
        state,
        version: None,
        claim: None,
        release: None,
        personal: None,
        folders: Vec::new(),
        before,
        after,
    }
}

/// The state `change` gives the stored entry `stored`, at `place`, and what it writes. The
/// caller has checked who may do it and that the state takes it.
///
/// # Errors
///
/// For `move`: `CYX_LIB_NOT_FOUND` when the folder reached is not seen;
/// `CYX_LIB_PROGRAM_NOT_ALLOWED` for a program into a shared folder (CON-16.20);
/// `CYX_LIB_NOT_ALLOWED` without `organize` there (ROL-3.5). For `recover`:
/// `CYX_LIB_NOT_ALLOWED` when the person has no personal folder to recover into. The failures
/// of the store.
pub(super) async fn changed_state(
    input: &EntryInput<'_>,
    tree: &HeldTree,
    stored: &StoredEntry,
    place: &EntryPlace,
    change: &EntryChange,
) -> Result<Planned, Failure> {
    let old = &stored.state;
    let mut state = old.clone();
    state.changed = input.now.clone();
    match change {
        EntryChange::Rename { name, description } => {
            state.name.clone_from(name);
            state.description.clone_from(description);
            renamed(input, old, state)
        }
        EntryChange::SetTags { tags } => {
            state.tags = (!tags.is_empty()).then(|| tags.clone());
            Ok(tagged(old, state))
        }
        EntryChange::Move { folder } => moved(input, tree, old, state, folder).await,
        EntryChange::Delete => {
            state.trash = Some(EntryStateTrash {
                by: person_of(input),
                from: old.folder.clone(),
                since: input.time.since.clone(),
                until: input.time.until.clone(),
                with: None,
            });
            let mut planned = plain(state, Some(folder_member(&old.folder)), None);
            planned.folders = vec![old.folder.clone()];
            Ok(planned)
        }
        EntryChange::Recover => recovered(input, tree, old, state, place).await,
        EntryChange::Endorse => {
            state.endorsed = Some(EntryStateEndorsed {
                at: input.now.clone(),
                by: person_of(input),
            });
            Ok(plain(state, None, None))
        }
        EntryChange::RemoveEndorsement => {
            state.endorsed = None;
            Ok(plain(state, None, None))
        }
    }
}

/// The name and description of `entry` as a record holds them (CON-15.16).
fn texts(entry: &EntryStateDocument) -> Node {
    let mut members = vec![("name", Node::Text(entry.name.clone()))];
    if let Some(description) = &entry.description {
        members.push(("description", Node::Text(description.clone())));
    }
    object(members)
}

/// The tags of `entry` as a record holds them (CON-15.16).
fn tags_of(entry: &EntryStateDocument) -> Node {
    let tags = entry.tags.iter().flatten().cloned().map(Node::Text);
    object(vec![("tags", Node::List(tags.collect()))])
}

/// The plan of a `set_tags`.
fn tagged(old: &EntryStateDocument, state: EntryStateDocument) -> Planned {
    let (before, after) = (tags_of(old), tags_of(&state));
    plain(state, Some(before), Some(after))
}

/// The plan of a `rename`: the new name claimed in the folder, the old one released, when
/// their forms differ (CON-16.14).
fn renamed(
    input: &EntryInput<'_>,
    old: &EntryStateDocument,
    state: EntryStateDocument,
) -> Result<Planned, Failure> {
    let (left, taken) = (claim_of(input, old)?, claim_of(input, &state)?);
    let (before, after) = (texts(old), texts(&state));
    let mut planned = plain(state, Some(before), Some(after));
    planned.folders = vec![old.folder.clone()];
    if left != taken {
        planned.claim = Some(taken);
        planned.release = Some(left);
    }
    Ok(planned)
}

/// The plan of a `move` into `folder` (ROL-3.5, CON-16.20).
async fn moved(
    input: &EntryInput<'_>,
    tree: &HeldTree,
    old: &EntryStateDocument,
    mut state: EntryStateDocument,
    folder: &Identifier,
) -> Result<Planned, Failure> {
    let reached = destination(input.reading, input.viewer, input.day, tree, folder).await?;
    if input.viewer.asker.is_program() && reached.shared {
        return Err(refused(ErrorCode::LIB_PROGRAM_NOT_ALLOWED));
    }
    holds(&reached.may, Action::Organize)?;
    state.folder = folder.clone();
    let mut planned = placed(input, old, state, reached.stored)?;
    planned.after = Some(folder_member(folder));
    Ok(planned)
}

/// The plan of a `recover`: into the folder it came from while that folder is out of the trash
/// bin, else into the personal folder of whoever recovers it (CON-16.8, CON-66.2).
async fn recovered(
    input: &EntryInput<'_>,
    tree: &HeldTree,
    old: &EntryStateDocument,
    mut state: EntryStateDocument,
    place: &EntryPlace,
) -> Result<Planned, Failure> {
    let trash = place.trash().ok_or_else(Failure::internal)?;
    let back = trash.with.is_none()
        && tree
            .folder(&trash.from)
            .is_some_and(|folder| !folder.in_trash());
    let (folder, stored) = if back {
        (trash.from.clone(), None)
    } else {
        let own = personal_folder_id_in(tree, &input.viewer.owner())?;
        let reached = destination(input.reading, input.viewer, input.day, tree, &own)
            .await
            .map_err(|_| refused(ErrorCode::LIB_NOT_ALLOWED))?;
        (own, reached.stored)
    };
    state.folder = folder.clone();
    state.trash = None;
    let mut planned = placed(input, old, state, stored)?;
    planned.after = Some(folder_member(&folder));
    Ok(planned)
}

/// The plan of an act that places the entry in the folder of `state`: its name claimed there,
/// the old one released, the personal folder stored first when `stored` says so.
fn placed(
    input: &EntryInput<'_>,
    old: &EntryStateDocument,
    state: EntryStateDocument,
    stored: Option<TreeChange>,
) -> Result<Planned, Failure> {
    let (left, taken) = (claim_of(input, old)?, claim_of(input, &state)?);
    let folders = vec![old.folder.clone(), state.folder.clone()];
    Ok(Planned {
        version: None,
        claim: Some(taken.clone()),
        release: (left != taken).then_some(left),
        personal: stored,
        folders,
        before: Some(folder_member(&old.folder)),
        after: None,
        state,
    })
}
