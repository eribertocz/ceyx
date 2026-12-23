//! The outcome a reader of the activity log receives of the acts on folders (CON-15.4).

use std::sync::atomic::{AtomicBool, Ordering};

use ceyx_contracts::document::Identifier;
use ceyx_contracts::generated::{ActivityRecordAct, ActivityRecordOutcome};
use ceyx_roles::{Level, Role};
use ceyx_storage::sequence::{NewStep, SequenceName, StepHolding, StepPlace, StepWriter, end_of};
use ceyx_storage::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture};

use super::grants::grant;
use super::{Someone, World, kept};
use crate::entry::EntryChange;
use crate::entry::tests as entries;
use crate::folder::{FolderActs, NewOwner, TreeRequest, personal_folder_id, run_tree_act};

/// Fails unless the acts recorded are `acts`, in any order, each delivered as `done`.
async fn assert_done(world: &World, acts: &[ActivityRecordAct]) {
    let mut expected: Vec<_> = acts
        .iter()
        .map(|act| (*act, ActivityRecordOutcome::Done))
        .collect();
    expected.sort_by_key(|(act, _)| act.as_str());
    assert_eq!(world.outcomes().await, expected);
}

/// The rename of `folder` to `name`, on its current state.
async fn rename(world: &World, folder: &Identifier, name: &str) -> TreeRequest {
    TreeRequest::Rename {
        folder: folder.clone(),
        on: world.on(folder).await,
        name: name.to_owned(),
    }
}

#[tokio::test]
async fn con_15_4_every_act_on_the_tree_that_is_done_reads_back_as_done() {
    let world = World::new().await;
    let admin = Someone::administrator();
    let sales = world.create(&admin, None, "Sales").await;
    let company = world.create(&admin, None, "Company").await;
    let request = rename(&world, &sales, "Revenue").await;
    world.act(&admin, request).await.unwrap();
    let request = TreeRequest::Move {
        folder: sales.clone(),
        on: world.on(&sales).await,
        parent: Some(company),
    };
    world.act(&admin, request).await.unwrap();
    let request = TreeRequest::Delete {
        folder: sales.clone(),
        on: world.on(&sales).await,
    };
    world.act(&admin, request).await.unwrap();
    let request = TreeRequest::Recover {
        folder: sales.clone(),
        on: world.on(&sales).await,
    };
    world.act(&admin, request).await.unwrap();
    assert_done(
        &world,
        &[
            ActivityRecordAct::CreateFolder,
            ActivityRecordAct::CreateFolder,
            ActivityRecordAct::RenameFolder,
            ActivityRecordAct::MoveFolder,
            ActivityRecordAct::DeleteFolder,
            ActivityRecordAct::RecoverFolder,
        ],
    )
    .await;
}

#[tokio::test]
async fn con_15_4_a_personal_folder_reassigned_reads_back_as_done() {
    let world = World::new().await;
    let (old, new) = (
        Someone::author("ana", &["bi-authors"]),
        Someone::author("eva", &["bi-authors"]),
    );
    let folder = personal_folder_id(&old.owner()).unwrap();
    world.create(&old, Some(&folder), "Drafts").await;
    let request = TreeRequest::Reassign {
        folder: folder.clone(),
        on: world.on(&folder).await,
        to: NewOwner {
            owner: new.owner(),
            name: Some("Eva".to_owned()),
            role: Role::Author,
        },
    };
    world.act(&Someone::administrator(), request).await.unwrap();
    assert_done(
        &world,
        &[
            ActivityRecordAct::CreateFolder,
            ActivityRecordAct::ReassignPersonalFolder,
        ],
    )
    .await;
}

#[tokio::test]
async fn con_15_4_the_first_grants_and_the_next_ones_read_back_as_done() {
    let world = World::new().await;
    let folder = world
        .create(&Someone::administrator(), None, "Company")
        .await;
    grant(&world, &folder, &[("sales", Level::View)]).await;
    grant(&world, &folder, &[("sales", Level::Edit)]).await;
    assert_done(
        &world,
        &[
            ActivityRecordAct::CreateFolder,
            ActivityRecordAct::SetGrants,
            ActivityRecordAct::SetGrants,
        ],
    )
    .await;
}

/// Writes a void step after the last step of `sequence`, as a server that settles an act it did
/// not see does (STO-5.8).
async fn settle(world: &World, sequence: &str) {
    let sequence = SequenceName::new(sequence).unwrap();
    let last = end_of(world.store, &sequence).await.unwrap().unwrap();
    let step = NewStep {
        holding: StepHolding::Void(StepPlace {
            sequence: sequence.clone(),
            number: last.number().next().unwrap(),
        }),
        record_id: None,
        claim: None,
    };
    world
        .writer
        .write(&sequence, Some(&last), step)
        .await
        .unwrap();
}

#[tokio::test]
async fn con_15_4_grants_given_taken_away_and_given_again_read_back_as_done() {
    let world = World::new().await;
    let folder = world
        .create(&Someone::administrator(), None, "Company")
        .await;
    let mut acts = vec![ActivityRecordAct::CreateFolder];
    for level in [Level::View, Level::Edit, Level::View, Level::Edit] {
        grant(&world, &folder, &[("sales", level)]).await;
        acts.push(ActivityRecordAct::SetGrants);
    }
    assert_done(&world, &acts).await;
}

#[tokio::test]
async fn con_15_4_acts_on_a_folder_after_a_void_step_read_back_as_done() {
    let world = World::new().await;
    let admin = Someone::administrator();
    let sales = world.create(&admin, None, "Sales").await;
    grant(&world, &sales, &[("sales", Level::View)]).await;
    settle(&world, "folders").await;
    settle(&world, &format!("grants/{}", sales.as_str())).await;
    let request = rename(&world, &sales, "Revenue").await;
    world.act(&admin, request).await.unwrap();
    grant(&world, &sales, &[]).await;
    assert_done(
        &world,
        &[
            ActivityRecordAct::CreateFolder,
            ActivityRecordAct::SetGrants,
            ActivityRecordAct::RenameFolder,
            ActivityRecordAct::SetGrants,
        ],
    )
    .await;
}

#[tokio::test]
async fn con_15_4_acts_on_an_entry_after_a_void_step_and_back_to_a_name_read_back_as_done() {
    let world = World::new().await;
    let admin = Someone::administrator();
    let folder = world.create(&admin, None, "Sales").await;
    let entry = entries::id("d_sales");
    let state = entries::dashboard("d_sales", "Sales", &folder, &admin);
    entries::seed(&world, &state).await;
    let mut acts = vec![ActivityRecordAct::CreateFolder];
    for name in ["A", "B", "A", "B"] {
        settle(&world, "entries/d_sales").await;
        let change = EntryChange::Rename {
            name: name.to_owned(),
            description: None,
        };
        entries::act(&world, &admin, &entry, change).await.unwrap();
        acts.push(ActivityRecordAct::Rename);
    }
    assert_done(&world, &acts).await;
}

/// The store of `world` where another act is done just before the first read.
struct Interleaved {
    /// The server.
    world: &'static World,
    /// Whether the other act was done.
    is_done: AtomicBool,
}

impl ObjectStore for Interleaved {
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        self.world.store.create(name, body)
    }

    fn read<'a>(&'a self, name: &'a ObjectName, maximum: u64) -> StoreFuture<'a, ReadOutcome> {
        Box::pin(async move {
            if !self.is_done.swap(true, Ordering::SeqCst) {
                // The act of another server, which keeps its own tree.
                let admin = Someone::administrator();
                let request = TreeRequest::Create {
                    parent: None,
                    name: "Between".to_owned(),
                };
                let acts = self.world.acts_of_another();
                run_tree_act(acts, &admin.requester(), &request).await?;
            }
            self.world.store.read(name, maximum).await
        })
    }

    fn list<'a>(&'a self, prefix: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
        self.world.store.list(prefix)
    }

    fn delete<'a>(&'a self, name: &'a ObjectName) -> StoreFuture<'a, ()> {
        self.world.store.delete(name)
    }
}

#[tokio::test]
async fn con_15_4_an_act_made_on_the_step_another_act_left_meanwhile_reads_back_as_done() {
    let world = kept(World::new().await);
    let admin = Someone::administrator();
    let sales = world.create(&admin, None, "Sales").await;
    let store = kept(Interleaved {
        world,
        is_done: AtomicBool::new(false),
    });
    let writer = kept(StepWriter {
        store,
        clock: world.clock,
        randomness: world.writer.randomness,
        server: world.writer.server.clone(),
    });
    let request = rename(world, &sales, "Revenue").await;
    let acts = FolderActs {
        writer,
        ..world.acts()
    };
    run_tree_act(acts, &admin.requester(), &request)
        .await
        .unwrap();
    assert_eq!(world.steps("folders"), 3);
    assert_done(
        world,
        &[
            ActivityRecordAct::CreateFolder,
            ActivityRecordAct::CreateFolder,
            ActivityRecordAct::RenameFolder,
        ],
    )
    .await;
}
