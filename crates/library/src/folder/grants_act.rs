//! `set_grants` (CON-17.10, CON-51), and the acts tried in `try` mode: `set_grants` and
//! `move_folder` answer who gains and loses access, and change nothing (CON-17.4, CON-63).

use std::sync::Arc;

use ceyx_activity_log::record::{Act, ActedOn, Actor, Change, RecordedAct};
use ceyx_contracts::document::{Identifier, Node};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{
    AccessPreviewAct, AccessPreviewDocument, ActivityRecordActedOnKind,
    ActivityRecordPersonIdentity, Identity,
};
use ceyx_roles::{Action, DeclaredGroups, Grant, Item};
use ceyx_storage::act::{ActOutcome, ActPlan, ActState, StepContent, run_act};
use ceyx_storage::sequence::StepHolding;
use ceyx_storage::store::{ObjectStore, StoreFuture};
use ceyx_storage::tree::{Folder, FolderKind, HeldTree, read_tree};

use super::document::folder_identity;
use super::grants::{StoredGrants, grants_body, grants_sequence, read_folder_grants};
use super::place::read_place;
use super::preview::{Tried, access_preview, effective_with, read_all_grants, subtree};
use super::read::{FolderReading, read_tree_again};
use super::recover::trashed_may;
use super::request::Requester;
use super::tree_act::FolderActs;
use super::witness::{ActRecords, MadeOn};

/// The times `set_grants` that lost its step is checked again on the new state.
const MOST_TURNS: usize = 3;

/// `set_grants` of the folder `folder`, made on `on`, with the whole list `grants`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GrantsRequest {
    /// The folder.
    pub folder: Identifier,
    /// The state it is made on.
    pub on: Identity,
    /// The whole list of grants, in its order (CON-51.2).
    pub grants: Vec<Grant>,
}

/// `code` as a failure.
const fn refused(code: ErrorCode) -> Failure {
    Failure::new(code)
}

/// The shared folder of `tree` `id` checked for `set_grants` by `requester`: seen, in the
/// state `on`, with `grant` (CON-17.10), out of the trash bin; never by a program (CON-16.20).
async fn checked_folder<'a>(
    acts: &FolderActs<'_>,
    requester: &Requester<'_>,
    tree: &'a HeldTree,
    id: &Identifier,
    on: &Identity,
) -> Result<(&'a Folder, Vec<Grant>), Failure> {
    if requester.viewer.asker.is_program() {
        return Err(refused(ErrorCode::LIB_PROGRAM_NOT_ALLOWED));
    }
    let folder = tree
        .folder(id)
        .ok_or_else(|| refused(ErrorCode::LIB_NOT_FOUND))?;
    if folder.in_trash() {
        let may = trashed_may(acts.reading, &requester.viewer, tree, folder).await?;
        return Err(refused(if may.is_empty() {
            ErrorCode::LIB_NOT_FOUND
        } else {
            ErrorCode::LIB_WRONG_STATE
        }));
    }
    let place = read_place(acts.reading.store, tree, id).await?;
    let may = place.may(&requester.viewer.asker, Item::Folder, acts.reading.roles);
    if may.is_empty() {
        return Err(refused(ErrorCode::LIB_NOT_FOUND));
    }
    if folder_identity(folder, place.own_grants())? != *on {
        return Err(refused(ErrorCode::LIB_STATE_CHANGED));
    }
    if folder.kind != FolderKind::Shared || !may.contains(Action::Grant) {
        return Err(refused(ErrorCode::LIB_NOT_ALLOWED));
    }
    Ok((folder, place.own_grants().to_vec()))
}

/// The grants as a record holds them (CON-15.16).
fn grants_node(grants: &[Grant]) -> Node {
    let items = grants
        .iter()
        .map(|grant| {
            Node::Object(vec![
                ("group".to_owned(), Node::Text(grant.group.clone())),
                (
                    "level".to_owned(),
                    Node::Text(grant.level.name().to_owned()),
                ),
            ])
        })
        .collect();
    Node::Object(vec![("grants".to_owned(), Node::List(items))])
}

/// The plan of one turn of `set_grants`, on the sequence `grants/<id>`.
struct GrantsPlan<'a, 'b> {
    /// What the act needs of the server.
    acts: FolderActs<'a>,
    /// Who asks.
    requester: &'b Requester<'b>,
    /// The tree the act was checked on.
    tree: &'b Arc<HeldTree>,
    /// The act.
    request: &'b GrantsRequest,
    /// The step the act is made on, for its record.
    made_on: &'b MadeOn,
}

impl ActPlan for GrantsPlan<'_, '_> {
    type Checked = ();

    fn read_and_check<'a>(&'a self, store: &'a dyn ObjectStore) -> StoreFuture<'a, ActState<()>> {
        Box::pin(async move {
            let reading = FolderReading {
                store,
                ..self.acts.reading
            };
            let tree = read_tree_again(reading, self.tree).await?;
            let request = self.request;
            checked_folder(
                &self.acts,
                self.requester,
                &tree,
                &request.folder,
                &request.on,
            )
            .await?;
            match read_folder_grants(store, &request.folder).await? {
                StoredGrants::Gone => Ok(ActState::Gone),
                StoredGrants::Open { last, state, .. } => {
                    self.made_on.note(state.as_ref())?;
                    Ok(ActState::On {
                        after: last,
                        checked: (),
                    })
                }
            }
        })
    }

    fn write_content<'a>(
        &'a self,
        _: &'a dyn ObjectStore,
        (): &'a (),
    ) -> StoreFuture<'a, StepContent> {
        Box::pin(async move {
            Ok(StepContent {
                holding: StepHolding::State(grants_body(&self.request.grants)?),
                claim: None,
            })
        })
    }
}

/// Runs `set_grants` for `requester` (CON-17.10): the folder read from storage and checked,
/// every group declared (CON-17.1), recorded `attempted`, then the whole list written as the
/// next step of `grants/<id>`, the commit point (CON-51.1, STO-3.15).
///
/// # Errors
///
/// `CYX_LIB_PROGRAM_NOT_ALLOWED` for a program; `CYX_LIB_NOT_FOUND`, `CYX_LIB_STATE_CHANGED`
/// and `CYX_LIB_NOT_ALLOWED` as [`try_set_grants`]; `CYX_LIB_GROUP_UNKNOWN` when a grant names
/// a group not declared; `CYX_ACT_UNAVAILABLE` when the record cannot be written;
/// `CYX_STO_CONFLICT` when the step is lost three times; the failures of storage.
pub async fn set_grants(
    acts: FolderActs<'_>,
    requester: &Requester<'_>,
    declared: &DeclaredGroups,
    request: &GrantsRequest,
) -> Result<(), Failure> {
    let sequence = grants_sequence(&request.folder)?;
    for _ in 0..MOST_TURNS {
        let tree = Arc::new(read_tree(acts.reading.store, acts.reading.forms).await?);
        let (_, before) =
            checked_folder(&acts, requester, &tree, &request.folder, &request.on).await?;
        declared.check(&request.grants)?;
        let person = requester.viewer.asker.person;
        let made_on = MadeOn::default();
        let records = ActRecords {
            witnesses: acts.witnesses,
            act: Act {
                act: RecordedAct::SetGrants,
                actor: Actor::Person(ActivityRecordPersonIdentity {
                    issuer: person.issuer.clone(),
                    subject: person.subject.clone(),
                }),
                door: requester.door.clone(),
                object: Some(ActedOn::Item {
                    kind: ActivityRecordActedOnKind::Folder,
                    id: request.folder.as_str().to_owned(),
                    version: None,
                }),
                change: Change {
                    before: Some(grants_node(&before)),
                    after: Some(grants_node(&request.grants)),
                },
                request_id: requester.request_id.clone(),
            },
            made_on: Some(&made_on),
        };
        let plan = GrantsPlan {
            acts,
            requester,
            tree: &tree,
            request,
            made_on: &made_on,
        };
        match run_act(acts.writer, &sequence, &plan, &records).await? {
            ActOutcome::Written(_) => return Ok(()),
            ActOutcome::Taken(_) => {}
            ActOutcome::Gone => return Err(refused(ErrorCode::LIB_NOT_FOUND)),
        }
    }
    Err(refused(ErrorCode::STO_CONFLICT))
}

/// `set_grants` tried (CON-17.4): which groups would gain and lose access on the folder and on
/// each folder under it where the person has `grant` (CON-63.1). Nothing is written or
/// recorded.
///
/// # Errors
///
/// `CYX_LIB_PROGRAM_NOT_ALLOWED` for a program; `CYX_LIB_NOT_FOUND` when the folder does not
/// exist or may not be seen; `CYX_LIB_STATE_CHANGED` when it is not in the state `on`;
/// `CYX_LIB_NOT_ALLOWED` without `grant` or on a personal folder; `CYX_LIB_GROUP_UNKNOWN`; the
/// failures of storage.
pub async fn try_set_grants(
    acts: FolderActs<'_>,
    requester: &Requester<'_>,
    declared: &DeclaredGroups,
    request: &GrantsRequest,
) -> Result<AccessPreviewDocument, Failure> {
    let store = acts.reading.store;
    let tree = read_tree(store, acts.reading.forms).await?;
    checked_folder(&acts, requester, &tree, &request.folder, &request.on).await?;
    declared.check(&request.grants)?;
    let before = read_all_grants(store, tree.folders()).await?;
    let mut after = before.clone();
    after.insert(request.folder.as_str().to_owned(), request.grants.clone());
    let parent = |folder: &Folder| folder.parent.clone();
    tried_over(
        acts,
        requester,
        &tree,
        &request.folder,
        (&before, &parent),
        (&after, &parent),
    )
    .await
    .and_then(|tried| access_preview(AccessPreviewAct::SetGrants, tried))
}

/// `move_folder` of `folder`, made on `on`, into `parent` (the top when `None`), tried
/// (CON-17.4): which groups would gain and lose access on the folder and on each folder under
/// it where the person has `grant` (CON-63.1). Nothing is written or recorded.
///
/// # Errors
///
/// As the check of `move_folder` ([`super::run_tree_act`]); the failures of storage.
pub async fn try_move_folder(
    acts: FolderActs<'_>,
    requester: &Requester<'_>,
    folder: &Identifier,
    on: &Identity,
    parent: Option<&Identifier>,
) -> Result<AccessPreviewDocument, Failure> {
    let store = acts.reading.store;
    let tree = read_tree(store, acts.reading.forms).await?;
    super::tree_act::check_move(acts, requester, &tree, folder, on, parent).await?;
    let grants = read_all_grants(store, tree.folders()).await?;
    let before = |at: &Folder| at.parent.clone();
    let moved = |at: &Folder| {
        if at.id == *folder {
            parent.cloned()
        } else {
            at.parent.clone()
        }
    };
    tried_over(
        acts,
        requester,
        &tree,
        folder,
        (&grants, &before),
        (&grants, &moved),
    )
    .await
    .and_then(|tried| access_preview(AccessPreviewAct::MoveFolder, tried))
}

/// The grants and the parents of the tree before or after an act tried.
type Shape<'a> = (
    &'a super::preview::GrantsById,
    &'a (dyn Fn(&Folder) -> Option<Identifier> + Sync),
);

/// The folder `id` and every folder under it, with their access before and after, listed
/// where `requester` has `grant` now (CON-63.1).
async fn tried_over(
    acts: FolderActs<'_>,
    requester: &Requester<'_>,
    tree: &HeldTree,
    id: &Identifier,
    before: Shape<'_>,
    after: Shape<'_>,
) -> Result<Vec<Tried>, Failure> {
    let roles = acts.reading.roles;
    let mut tried = Vec::new();
    for folder in subtree(tree, id) {
        let place = read_place(acts.reading.store, tree, &folder.id).await?;
        let may = place.may(&requester.viewer.asker, Item::Folder, roles);
        tried.push(Tried {
            id: folder.id.clone(),
            before: effective_with(tree, &folder.id, before.1, before.0, roles),
            after: effective_with(tree, &folder.id, after.1, after.0, roles),
            listed: may.contains(Action::Grant),
        });
    }
    Ok(tried)
}
