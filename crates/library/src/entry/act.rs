//! An act on an existing entry, run in the order of STO-3.12 and STO-3.15: checked on the
//! state read from storage, its new name claimed, recorded first and written as the next step
//! of the entry, the commit point; then the old name released (CON-16.9, CON-16.14, CON-15.4).

use std::sync::Arc;

use ceyx_activity_log::record::{Act, ActedOn, Actor, Change, RecordedAct};
use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{
    ActivityRecordActedOnKind, ActivityRecordPersonIdentity, EntryDocument, EntryStateDocument,
    Identity,
};
use ceyx_storage::act::{ActOutcome, ActPlan, ActState, StepContent, run_act};
use ceyx_storage::claim::{claim_name, release_name};
use ceyx_storage::removal::{CondemnedContent, save_content};
use ceyx_storage::sequence::{StepHolding, StepPlace};
use ceyx_storage::store::{ObjectStore, StoreFuture};
use ceyx_storage::tree::HeldTree;

use super::check::{EntryInput, Planned, check_act, refused};
use super::claim::EntryHolders;
use super::folders::{store_personal_folder, touch_personal_folders};
use super::read::received;
use super::request::{EntryChange, EntryRequest};
use super::state::{content_of, entry_body, entry_sequence, read_entry};
use crate::folder::{ActRecords, FolderActs, Requester, read_tree_again};
use crate::trash::{instant_of, trash_time};

/// The entries the person may view that use a library panel (CON-16.4, CON-16.12): what the
/// caller's index answers.
pub trait PanelUses: Send + Sync {
    /// The `id`s of the entries the person may view that use the library panel `panel`, in
    /// increasing byte order of `id`.
    ///
    /// # Errors
    ///
    /// The failure of the index, `CYX_STO_INDEX_BEHIND` among them (STO-5.10).
    fn used_in(&self, panel: &Identifier) -> Result<Vec<Identifier>, Failure>;
}

/// How an act on an entry ended.
#[derive(Clone, Debug, PartialEq)]
pub enum EntryOutcome {
    /// It was done: the entry after it, as the person receives it (CON-62.4).
    Done(Box<EntryDocument>),
    /// `delete` of a library panel in use: nothing written or recorded, and the entries the
    /// person may view that use it, for `accepted` (CON-16.12).
    PanelInUse(Vec<Identifier>),
}

/// An act as it is made and recorded: which one, on which entry and on which of its states.
#[derive(Clone, Copy)]
pub(crate) struct ActMade<'a> {
    /// The act of the activity log.
    pub(crate) act: RecordedAct,
    /// The entry.
    pub(crate) entry: &'a Identifier,
    /// The state it is made on (CON-16.9).
    pub(crate) on: &'a Identity,
}

/// The plan of an act for [`run_act`] on the entry's sequence: its state read again and found
/// as checked, then its step holding the new state and naming the claim (STO-3.15).
struct EntryPlan<'a> {
    /// The act.
    made: ActMade<'a>,
    /// What it writes.
    planned: &'a Planned,
    /// The claim the step names.
    claim: Option<StepPlace>,
    /// The condemned content of the server (STO-9.6).
    condemned: &'a dyn CondemnedContent,
}

impl ActPlan for EntryPlan<'_> {
    type Checked = ();

    fn read_and_check<'a>(&'a self, store: &'a dyn ObjectStore) -> StoreFuture<'a, ActState<()>> {
        Box::pin(async move {
            match read_entry(store, self.made.entry).await? {
                None => Ok(ActState::Gone),
                Some(stored) if stored.identity == *self.made.on => Ok(ActState::On {
                    after: Some(stored.last),
                    checked: (),
                }),
                Some(_) => Err(refused(ErrorCode::LIB_STATE_CHANGED)),
            }
        })
    }

    fn write_content<'a>(
        &'a self,
        store: &'a dyn ObjectStore,
        (): &'a (),
    ) -> StoreFuture<'a, StepContent> {
        Box::pin(async move {
            let mut state = self.planned.state.clone();
            if let (Some(version), Some(published)) =
                (&self.planned.version, state.published.as_mut())
            {
                let saved = save_content(store, version.clone(), self.condemned).await?;
                published.content = content_of(&saved)?;
            }
            Ok(StepContent {
                holding: StepHolding::State(entry_body(&state)?),
                claim: self.claim.clone(),
            })
        })
    }
}

/// The kind of the record of an entry of `state` (CON-15.7).
pub(crate) fn record_kind(state: &EntryStateDocument) -> ActivityRecordActedOnKind {
    match state.kind.as_str() {
        "pattern" => ActivityRecordActedOnKind::Pattern,
        "library_panel" => ActivityRecordActedOnKind::LibraryPanel,
        _ => ActivityRecordActedOnKind::Dashboard,
    }
}

/// The record of `made` by `requester`, changing what `planned` says (CON-15.7, CON-15.16).
fn act_of(requester: &Requester<'_>, made: ActMade<'_>, planned: &Planned) -> Act {
    let person = requester.viewer.asker.person;
    Act {
        act: made.act,
        actor: Actor::Person(ActivityRecordPersonIdentity {
            issuer: person.issuer.clone(),
            subject: person.subject.clone(),
        }),
        door: requester.door.clone(),
        object: Some(ActedOn::Item {
            kind: record_kind(&planned.state),
            id: made.entry.as_str().to_owned(),
            version: Some(made.on.clone()),
        }),
        change: Change {
            before: planned.before.clone(),
            after: planned.after.clone(),
        },
        request_id: requester.request_id.clone(),
    }
}

/// The entries that use the library panel of `planned`, for `delete` (CON-16.12); none for
/// another act or kind.
fn in_use(
    uses: &dyn PanelUses,
    request: &EntryRequest,
    planned: &Planned,
) -> Result<Vec<Identifier>, Failure> {
    if request.change == EntryChange::Delete && planned.state.kind.as_str() == "library_panel" {
        uses.used_in(&request.entry)
    } else {
        Ok(Vec::new())
    }
}

/// Runs `request` for `requester` (CON-16.12): checked on the entry, the folder tree and the
/// grants read from storage (CON-16.21); the person's own personal folder stored when the act
/// places the entry in it (ROL-10.1); the new name claimed (CON-16.14); recorded `attempted`
/// and announced; written as the next step of the entry, the commit point (STO-3.15); the old
/// name released; the day of last use of the personal folders it touched recorded (CON-49.4).
///
/// # Errors
///
/// The refusals of the check; `CYX_LIB_NAME_TAKEN` when the name is held (CON-16.3);
/// `CYX_LIB_STATE_CHANGED` when another act wrote the entry first (CON-16.9);
/// `CYX_ACT_UNAVAILABLE` when the record cannot be written (CON-15.4); the failures of storage.
pub async fn run_entry_act(
    acts: FolderActs<'_>,
    requester: &Requester<'_>,
    request: &EntryRequest,
    uses: &dyn PanelUses,
) -> Result<EntryOutcome, Failure> {
    let writer = acts.writer;
    let wall = writer.clock.wall_time();
    let (now, time, day) = (
        instant_of(wall)?,
        trash_time(wall, acts.keep_trash, requester.viewer.owner())?,
        crate::folder::day_of(wall)?,
    );
    let input = EntryInput {
        reading: acts.reading,
        viewer: &requester.viewer,
        now: &now,
        time: &time,
        day: &day,
    };
    let store = acts.reading.store;
    let tree = acts.reading.tree().await?;
    let stored = read_entry(store, &request.entry).await?;
    let planned = check_act(&input, &tree, stored.as_ref(), request).await?;
    let accepted = in_use(uses, request, &planned)?;
    if !accepted.is_empty() {
        return Ok(EntryOutcome::PanelInUse(accepted));
    }
    let made = ActMade {
        act: request.change.recorded(),
        entry: &request.entry,
        on: &request.on,
    };
    write_act(acts, requester, made, &tree, &planned).await?;
    touch_personal_folders(&acts, &tree, &planned.folders, &day).await;
    let after = read_entry(store, &request.entry)
        .await?
        .ok_or_else(|| refused(ErrorCode::LIB_NOT_FOUND))?;
    let tree = read_tree_again(acts.reading, &tree).await?;
    let document = received(acts.reading, &requester.viewer, &tree, &after, uses).await?;
    Ok(EntryOutcome::Done(Box::new(document)))
}

/// Writes the act `made`, as `planned`: the personal folder stored, the name claimed, the
/// record and the step, then the old name released.
///
/// # Errors
///
/// `CYX_LIB_NAME_TAKEN`, `CYX_LIB_STATE_CHANGED`, `CYX_ACT_UNAVAILABLE` and the failures of storage,
/// as [`run_entry_act`].
pub(crate) async fn write_act(
    acts: FolderActs<'_>,
    requester: &Requester<'_>,
    made: ActMade<'_>,
    tree: &Arc<HeldTree>,
    planned: &Planned,
) -> Result<(), Failure> {
    let writer = acts.writer;
    if let Some(stored) = &planned.personal {
        store_personal_folder(&acts, tree, stored).await?;
    }
    let holders = EntryHolders {
        store: acts.reading.store,
        forms: acts.reading.forms,
    };
    let claim = match &planned.claim {
        Some(claim) => Some(claim_name(writer, &holders, claim, made.entry).await?),
        None => None,
    };
    let records = ActRecords {
        witnesses: acts.witnesses,
        act: act_of(requester, made, planned),
        made_on: None,
    };
    let plan = EntryPlan {
        made,
        planned,
        claim,
        condemned: acts.condemned,
    };
    match run_act(writer, &entry_sequence(made.entry)?, &plan, &records).await? {
        ActOutcome::Written(_) => {}
        ActOutcome::Taken(_) => return Err(refused(ErrorCode::LIB_STATE_CHANGED)),
        ActOutcome::Gone => return Err(refused(ErrorCode::LIB_NOT_FOUND)),
    }
    if let Some(left) = &planned.release {
        // A claim left by a release that failed is released by the next act that meets it
        // (CON-16.14): the act is done either way.
        release_name(writer, left, made.entry).await.ok();
    }
    Ok(())
}
