//! An act on an entry checked on the state read from storage: who may do it, the state it
//! names, the state of the entry it takes, and what it writes (CON-16.9, CON-16.12, CON-16.20,
//! CON-16.21, CON-16.24).

use ceyx_contracts::document::{Identifier, Node};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{Date, EntryStateDocument, Instant};
use ceyx_roles::{Action, Actions};
use ceyx_storage::claim::{ClaimKind, ClaimName};
use ceyx_storage::tree::{HeldTree, TrashTime, TreeChange};

use super::change::changed_state;
use super::claim::kind_of;
use super::place::{EntryPlace, read_entry_place};
use super::request::{EntryChange, EntryRequest};
use super::state::StoredEntry;
use crate::folder::{FolderReading, Viewer};
use crate::trash::trash_of;

/// What an act needs besides the state: how folders are read, who asks, and its instants.
#[derive(Clone, Copy)]
pub(super) struct EntryInput<'a> {
    /// How folders are read.
    pub(super) reading: FolderReading<'a>,
    /// Who asks.
    pub(super) viewer: &'a Viewer<'a>,
    /// The instant of the act, its `changed` (CON-48.2).
    pub(super) now: &'a Instant,
    /// When an entry the act deletes goes to the trash bin and is removed (CON-16.8).
    pub(super) time: &'a TrashTime,
    /// The UTC day of the act (CON-49.4).
    pub(super) day: &'a Date,
}

/// What a checked act writes and records.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Planned {
    /// The state of the entry after the act.
    pub(crate) state: EntryStateDocument,
    /// The bytes of the version it publishes, when no content holds them yet: they are written as
    /// content before its step, and the published version then names them (STO-3.4).
    pub(crate) version: Option<Vec<u8>>,
    /// The name the act claims before its step (CON-16.14).
    pub(crate) claim: Option<ClaimName>,
    /// The name the entry leaves, released after its step (CON-16.14).
    pub(crate) release: Option<ClaimName>,
    /// The person's own personal folder, stored by the act before its step (ROL-10.1).
    pub(crate) personal: Option<TreeChange>,
    /// The folders the act takes the entry out of or into, for the day of last use (CON-49.4).
    pub(crate) folders: Vec<Identifier>,
    /// What it changed, as CON-15.16 gives it.
    pub(crate) before: Option<Node>,
    /// The same, after.
    pub(crate) after: Option<Node>,
}

/// `code` as a failure.
pub(super) const fn refused(code: ErrorCode) -> Failure {
    Failure::new(code)
}

/// The kind of claim of an entry of `state` (CON-52.1).
pub(super) fn claim_kind(state: &EntryStateDocument) -> Result<ClaimKind, Failure> {
    kind_of(state.kind.as_str()).ok_or_else(Failure::internal)
}

/// The claim of the name and folder of `state` (CON-52.1).
///
/// # Errors
///
/// [`Failure::internal`] when the claim has no name, which a name of 1 or more code points
/// excludes.
pub(super) fn claim_of(
    input: &EntryInput<'_>,
    state: &EntryStateDocument,
) -> Result<ClaimName, Failure> {
    ClaimName::new(
        &state.folder,
        claim_kind(state)?,
        &input.reading.forms.form(&state.name),
    )
}

/// The place and `may` of the stored entry `stored` for the session of `input`, read from
/// storage (CON-16.21).
pub(super) async fn place_and_may(
    input: &EntryInput<'_>,
    tree: &HeldTree,
    stored: &StoredEntry,
) -> Result<(EntryPlace, Actions), Failure> {
    let state = &stored.state;
    let trash = trash_of(state.trash.as_ref(), &state.folder, |id| tree.folder(id));
    let place = read_entry_place(
        input.reading.store,
        tree,
        &state.folder,
        trash,
        input.reading.roles,
    )
    .await?;
    let may = place.may(&input.viewer.asker, input.reading.roles);
    Ok((place, may))
}

/// Refuses an act whose entry's state does not take it (CON-16.24).
fn check_state(
    place: &EntryPlace,
    state: &EntryStateDocument,
    change: &EntryChange,
) -> Result<(), Failure> {
    let in_trash = place.trash().is_some();
    let takes = match change {
        EntryChange::Recover => in_trash,
        _ if in_trash => false,
        EntryChange::Endorse => state.endorsed.is_none(),
        EntryChange::RemoveEndorsement => state.endorsed.is_some(),
        _ => true,
    };
    if takes {
        Ok(())
    } else {
        Err(refused(ErrorCode::LIB_WRONG_STATE))
    }
}

/// Checks `request` on the entry `stored` and the tree `tree`, both read from storage, for the
/// session of `input`, and answers what it writes. The order of the refusals: not seen; a
/// program asking an act only a person may do (CON-16.20); a state that changed (CON-16.9); a
/// state that does not take the act (CON-16.24); an action the session lacks (CON-16.12).
///
/// # Errors
///
/// `CYX_LIB_NOT_FOUND`, `CYX_LIB_PROGRAM_NOT_ALLOWED`, `CYX_LIB_STATE_CHANGED`,
/// `CYX_LIB_WRONG_STATE` and `CYX_LIB_NOT_ALLOWED` as above; the failures of the store.
pub(super) async fn check_act(
    input: &EntryInput<'_>,
    tree: &HeldTree,
    stored: Option<&StoredEntry>,
    request: &EntryRequest,
) -> Result<Planned, Failure> {
    let stored = stored.ok_or_else(|| refused(ErrorCode::LIB_NOT_FOUND))?;
    let (place, may) = place_and_may(input, tree, stored).await?;
    if may.is_empty() {
        return Err(refused(ErrorCode::LIB_NOT_FOUND));
    }
    if input.viewer.asker.is_program() && request.change.person_only() {
        return Err(refused(ErrorCode::LIB_PROGRAM_NOT_ALLOWED));
    }
    if stored.identity != request.on {
        return Err(refused(ErrorCode::LIB_STATE_CHANGED));
    }
    check_state(&place, &stored.state, &request.change)?;
    if !may.contains(request.change.action()) {
        return Err(refused(ErrorCode::LIB_NOT_ALLOWED));
    }
    changed_state(input, tree, stored, &place, &request.change).await
}

/// Whether the session holds `action` in `may`, or `CYX_LIB_NOT_ALLOWED`.
pub(super) fn holds(may: &Actions, action: Action) -> Result<(), Failure> {
    if may.contains(action) {
        Ok(())
    } else {
        Err(refused(ErrorCode::LIB_NOT_ALLOWED))
    }
}
