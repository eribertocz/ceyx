//! An item past its time in the trash bin (STO-9.10 item 1, CON-16.8, CON-17.7): the steps of
//! its sequence and the content no kept step names any more are condemned; at the delete turn
//! its sequence first ends with `removed` (STO-9.8) and its name claim is released
//! (CON-16.14), and a folder leaves the tree with every item deleted with it, in the same turn.
//! The `removed` step itself goes at a later turn.

use std::collections::BTreeSet;

use ceyx_clock_and_randomness::WallTime;
use ceyx_contracts::document::{ContractName, Identifier};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{EntryStateContentName, read_entry_state};
use ceyx_library::entry::read_entry;
use ceyx_library::trash::trash_of;
use ceyx_storage::claim::{ClaimKind, ClaimName, release_name};
use ceyx_storage::removal::{SequenceState, read_sequence};
use ceyx_storage::sequence::{ContentName, SequenceName};
use ceyx_storage::store::{ObjectName, ObjectStore};
use ceyx_storage::tree::{HeldTree, NameForm, read_tree};

use super::ending::Ending;
use super::kinds::{objects_of, older_than, sequences_under, steps_of};
use crate::turn::body_of;

/// The prefix of the sequences of the entries (STO-2.3).
const ENTRIES: &str = "entries/";

/// The prefix of the sequences of the grants of a folder (STO-2.3).
const GRANTS: &str = "grants/";

/// The entries the cleaning removes, and the content only they name.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct TrashFound {
    /// The step objects of each entry past its time, or whose sequence ended.
    pub(super) objects: BTreeSet<ObjectName>,
    /// The entries past their time whose sequence goes on: they end at the delete turn.
    pub(super) ending: BTreeSet<SequenceName>,
    /// The folders past their time.
    pub(super) folders: BTreeSet<Identifier>,
}

/// What is past its time in the trash bin at `now`, in `tree`.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when a step is damaged; the failure of the store.
pub(super) async fn trash_found(
    store: &dyn ObjectStore,
    tree: &HeldTree,
    now: WallTime,
) -> Result<TrashFound, Failure> {
    let mut found = TrashFound::default();
    let mut removed_content = BTreeSet::new();
    let mut kept_content = BTreeSet::new();
    for sequence in sequences_under(store, ENTRIES).await? {
        let past = match read_sequence(store, &sequence).await? {
            SequenceState::Gone { .. } => true,
            SequenceState::Open { .. } => is_past(store, tree, &sequence, now).await?,
        };
        let contents = contents_of(store, &sequence).await?;
        if past {
            found.objects.extend(objects_of(store, &sequence).await?);
            removed_content.extend(contents);
            if matches!(
                read_sequence(store, &sequence).await?,
                SequenceState::Open { .. }
            ) {
                found.ending.insert(sequence);
            }
        } else {
            kept_content.extend(contents);
        }
    }
    for name in removed_content.difference(&kept_content) {
        found.objects.insert(name.clone());
    }
    for folder in tree.folders() {
        let Some(trash) = &folder.trash else { continue };
        if older_than(&trash.until, now, std::time::Duration::ZERO) {
            found.folders.insert(folder.id.clone());
            let grants = grants_of(&folder.id)?;
            found.objects.extend(objects_of(store, &grants).await?);
        }
    }
    Ok(found)
}

/// Whether the entry of `sequence` is in the trash bin past its time at `now`: its own time, or
/// that of the folder deleted that holds it in `tree`, whose step alone sent it there (CON-66.1,
/// CON-66.4).
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when its state is damaged; the failure of the store.
async fn is_past(
    store: &dyn ObjectStore,
    tree: &HeldTree,
    sequence: &SequenceName,
    now: WallTime,
) -> Result<bool, Failure> {
    let Some(id) = sequence
        .as_str()
        .strip_prefix(ENTRIES)
        .and_then(Identifier::parse)
    else {
        return Ok(false);
    };
    Ok(read_entry(store, &id).await?.is_some_and(|stored| {
        let state = &stored.state;
        trash_of(state.trash.as_ref(), &state.folder, |id| tree.folder(id))
            .is_some_and(|trash| older_than(&trash.until, now, std::time::Duration::ZERO))
    }))
}

/// The content every step of the entry of `sequence` names: its first version, its published
/// versions and its restored drafts (CON-48.2).
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when a step is damaged; the failure of the store.
async fn contents_of(
    store: &dyn ObjectStore,
    sequence: &SequenceName,
) -> Result<BTreeSet<ObjectName>, Failure> {
    let mut named = BTreeSet::new();
    for step in steps_of(store, sequence).await? {
        let Some(state) =
            body_of(&step, ContractName::EntryState).and_then(|read| read_entry_state(&read).ok())
        else {
            continue;
        };
        let published = state.published.as_ref().map(|published| &published.content);
        let draft = state.draft.as_ref().map(|draft| &draft.content);
        let first = std::iter::once(&state.first_version);
        for written in first.chain(published).chain(draft) {
            if let Some(name) = content_object(written) {
                named.insert(name);
            }
        }
    }
    Ok(named)
}

/// The object of the content `written` names.
fn content_object(written: &EntryStateContentName) -> Option<ObjectName> {
    let digits = written.sha256.as_bytes();
    let mut digest = [0_u8; 32];
    for (index, byte) in digest.iter_mut().enumerate() {
        let pair = std::str::from_utf8(digits.get(index * 2..index * 2 + 2)?).ok()?;
        *byte = u8::from_str_radix(pair, 16).ok()?;
    }
    let generation = u32::try_from(written.generation.get()).ok()?;
    ContentName::new(digest, generation)
        .ok()?
        .object_name()
        .ok()
}

/// Ends the sequence of each entry of `past` still past its time with `removed`, and
/// releases its name claim (STO-9.8, CON-16.14). The tree is read again for each one, so that an
/// entry recovered meanwhile, alone or with its folder, stays.
///
/// # Errors
///
/// The failures of the store, of the feed and of the writer of steps.
pub(super) async fn end_entries(
    ending: Ending<'_, '_>,
    forms: &dyn NameForm,
    past: &BTreeSet<SequenceName>,
    now: WallTime,
) -> Result<usize, Failure> {
    let writer = ending.writer;
    let mut ended = 0;
    for sequence in past {
        let Some(id) = sequence
            .as_str()
            .strip_prefix(ENTRIES)
            .and_then(Identifier::parse)
        else {
            continue;
        };
        let Some(stored) = read_entry(writer.store, &id).await? else {
            continue;
        };
        let tree = read_tree(writer.store, forms).await?;
        if !is_past(writer.store, &tree, sequence, now).await? {
            continue;
        }
        if !ending.end(&stored.last).await? {
            continue;
        }
        if let Some(kind) = claim_kind(stored.state.kind.as_str()) {
            let claim =
                ClaimName::new(&stored.state.folder, kind, &forms.form(&stored.state.name))?;
            release_name(writer, &claim, &id).await?;
        }
        ended += 1;
    }
    Ok(ended)
}

/// The objects of what of `found` stayed once the entries and the folders past their time ended:
/// the steps and the content of an entry whose sequence goes on, and the grants of a folder the
/// tree still holds. None of them may be deleted, or what was recovered would lose its past.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when a step is damaged; the failure of the store.
pub(super) async fn stayed(
    store: &dyn ObjectStore,
    forms: &dyn NameForm,
    found: &TrashFound,
) -> Result<BTreeSet<ObjectName>, Failure> {
    let mut objects = BTreeSet::new();
    for sequence in &found.ending {
        if matches!(
            read_sequence(store, sequence).await?,
            SequenceState::Open { .. }
        ) {
            objects.extend(objects_of(store, sequence).await?);
            objects.extend(contents_of(store, sequence).await?);
        }
    }
    let tree = read_tree(store, forms).await?;
    for folder in &found.folders {
        if tree.folder(folder).is_some() {
            objects.extend(objects_of(store, &grants_of(folder)?).await?);
        }
    }
    Ok(objects)
}

/// The sequence of the grants of `folder` (STO-2.3).
///
/// # Errors
///
/// [`Failure::internal`] when its name is not one of a sequence.
fn grants_of(folder: &Identifier) -> Result<SequenceName, Failure> {
    SequenceName::new(&format!("{GRANTS}{}", folder.as_str()))
}

/// The kind of claim of the kind `kind` of `ceyx.entry_state`.
fn claim_kind(kind: &str) -> Option<ClaimKind> {
    match kind {
        "dashboard" => Some(ClaimKind::Dashboard),
        "pattern" => Some(ClaimKind::Pattern),
        "library_panel" => Some(ClaimKind::LibraryPanel),
        _ => None,
    }
}
