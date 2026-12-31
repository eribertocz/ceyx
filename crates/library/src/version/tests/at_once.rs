//! Two servers at once, a server that stops, and an activity log that does not answer (CON-15.4,
//! PRF-4.12, STO-3.15; cases 29 and 30 of activity).

use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{ActivityRecordAct, ActivityRecordOutcome};
use ceyx_storage::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture};

use super::super::VersionAct;
use super::{
    Around, act, act_with, author, imported, publish, published_of, publishing, records, redraft,
    stored,
};
use crate::folder::tests::at_once::through;
use crate::folder::tests::{MemoryStore, Someone, World, code, kept};

/// A store where the step of an entry waits for the step of another act: each act is recorded
/// `attempted` before either commits.
struct Together(&'static MemoryStore, tokio::sync::Barrier);

impl ObjectStore for Together {
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        Box::pin(async move {
            if name.as_str().starts_with("entries/") {
                self.1.wait().await;
            }
            self.0.create(name, body).await
        })
    }

    fn read<'a>(&'a self, name: &'a ObjectName, maximum: u64) -> StoreFuture<'a, ReadOutcome> {
        self.0.read(name, maximum)
    }

    fn list<'a>(&'a self, prefix: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
        self.0.list(prefix)
    }

    fn delete<'a>(&'a self, name: &'a ObjectName) -> StoreFuture<'a, ()> {
        self.0.delete(name)
    }
}

#[tokio::test]
async fn con_15_4_case_30_con_16_7_two_people_publish_one_draft_at_once_on_two_servers() {
    let world = World::new().await;
    let (_, entry) = imported(&world).await;
    let around = Around::default();
    let (ana, eva) = (author(), Someone::author("eva", &["sales"]));
    let request = super::super::VersionRequest {
        entry: entry.clone(),
        on: stored(&world, &entry).await.1,
        act: publishing(&world, &entry, "").await,
    };
    let store = kept(Together(world.store, tokio::sync::Barrier::new(2)));
    let ask = |who: &'static Someone, acts| {
        let (acts, around, request) = (through(&world, acts, store), &around, &request);
        async move {
            let ports = (around.ports(), around as &dyn super::super::PublishCheck);
            let uses = crate::entry::tests::NoUses;
            super::super::run_version_act(acts, &who.requester(), request, &uses, ports).await
        }
    };
    let one = ask(kept(ana), world.acts());
    let (one, other) = tokio::join!(one, ask(kept(eva), world.acts_of_another()));
    assert_eq!(
        around.checked.lock().unwrap().len(),
        2,
        "both had passed the check"
    );
    let refused = match (one, other) {
        (Ok(_), Err(refused)) | (Err(refused), Ok(_)) => refused,
        both => panic!("one is done: {both:?}"),
    };
    assert_eq!(refused.code_text(), "CYX_LIB_STATE_CHANGED");
    let mut outcomes: Vec<_> = records(&world, ActivityRecordAct::Publish)
        .await
        .iter()
        .map(|record| record.outcome.as_str())
        .collect();
    outcomes.sort_unstable();
    assert_eq!(outcomes, ["done", "not_done"]);
    let who = author();
    let versions = super::super::read_history(world.reading(), &who.viewer(), &entry).await;
    assert_eq!(versions.unwrap().len(), 1);
}

/// A new draft published by a server that stops after `operations` requests to its store: whether
/// the act was done, and whether the new version stands. What stands is whole.
async fn stopped_after(operations: usize) -> (bool, bool) {
    let world = World::new().await;
    let (_, entry) = imported(&world).await;
    let first = publish(&world, &entry, "")
        .await
        .published
        .unwrap()
        .identity;
    let second = redraft(&world, &entry, "Sales 2027").await;
    let request = super::super::VersionRequest {
        entry: entry.clone(),
        on: stored(&world, &entry).await.1,
        act: publishing(&world, &entry, "New").await,
    };
    let (around, who) = (Around::default(), author());
    let ports = (around.ports(), &around as &dyn super::super::PublishCheck);
    let (acts, requester) = (world.acts(), who.requester());
    world.store.fail_after(Some(operations));
    let uses = crate::entry::tests::NoUses;
    let done = super::super::run_version_act(acts, &requester, &request, &uses, ports).await;
    world.store.fail_after(None);
    let (state, _) = stored(&world, &entry).await;
    let version = published_of(&state).unwrap();
    let is_new = version == second.as_str();
    assert!(
        is_new || version == first.as_str(),
        "{operations}: {version}"
    );
    let note = state.published.as_ref().unwrap().note.as_deref();
    assert_eq!(
        note,
        is_new.then_some("New"),
        "{operations}: never a mixture"
    );
    // The next act needs no hand.
    let next = if is_new {
        VersionAct::Restore { version: first }
    } else {
        publishing(&world, &entry, "").await
    };
    let next = act(&world, &who, &entry, next).await;
    assert!(next.is_ok(), "{operations}: {next:?}");
    (done.is_ok(), is_new)
}

#[tokio::test]
async fn sto_3_15_con_16_7_a_server_stopped_anywhere_leaves_the_old_version_or_the_new_one() {
    let (mut stopped, mut news) = (0, 0);
    loop {
        let (done, is_new) = stopped_after(stopped).await;
        if done {
            assert!(is_new);
            break;
        }
        stopped += 1;
        news += usize::from(is_new);
    }
    assert!(
        stopped > 10 && news > 0,
        "{stopped} stops, {news} after the step"
    );
}

/// A store that refuses every create of the activity log.
struct NoRecords(&'static MemoryStore);

impl ObjectStore for NoRecords {
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        if name.as_str().starts_with("activity/") {
            return Box::pin(std::future::ready(Err(Failure::internal())));
        }
        self.0.create(name, body)
    }

    fn read<'a>(&'a self, name: &'a ObjectName, maximum: u64) -> StoreFuture<'a, ReadOutcome> {
        self.0.read(name, maximum)
    }

    fn list<'a>(&'a self, prefix: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
        self.0.list(prefix)
    }

    fn delete<'a>(&'a self, name: &'a ObjectName) -> StoreFuture<'a, ()> {
        self.0.delete(name)
    }
}

#[tokio::test]
async fn con_15_4_case_29_without_its_record_nothing_is_published_nor_downloaded() {
    let world = World::new().await;
    let (_, entry) = imported(&world).await;
    let store = kept(NoRecords(world.store));
    let steps = ceyx_storage::sequence::StepWriter {
        store,
        clock: world.clock,
        randomness: world.writer.randomness,
        server: ceyx_contracts::generated::Uuid::parse("01938f2a-0000-7000-8000-000000000009")
            .unwrap(),
    };
    let metrics = ceyx_telemetry::Metrics::disabled();
    let mut acts = world.acts();
    acts.witnesses.recorder = kept(ceyx_activity_log::record::Recorder::new(steps, metrics));
    let around = Around::default();
    let asked = publishing(&world, &entry, "").await;
    let refused = act_with((&world, acts, &around), &author(), &entry, asked).await;
    assert_eq!(code(refused), "CYX_ACT_UNAVAILABLE");
    let (state, on) = stored(&world, &entry).await;
    assert_eq!(published_of(&state), None);
    let request = super::super::DownloadRequest {
        entry: entry.clone(),
        on,
        version: None,
    };
    let who = author();
    let requester = who.requester();
    let file = super::super::download_definition(acts, &requester, &request, around.ports());
    let refused = file.await.map(|file| file.name);
    assert_eq!(code(refused), "CYX_ACT_UNAVAILABLE");
}

/// A store whose first create of a step of an entry is written but not answered in time.
struct Unanswered(&'static MemoryStore, std::sync::atomic::AtomicBool);

impl ObjectStore for Unanswered {
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        use std::sync::atomic::Ordering;

        Box::pin(async move {
            let created = self.0.create(name, body).await;
            let is_step = name.as_str().starts_with("entries/");
            if is_step && !self.1.swap(true, Ordering::SeqCst) {
                return Ok(CreateOutcome::Unclear);
            }
            created
        })
    }

    fn read<'a>(&'a self, name: &'a ObjectName, maximum: u64) -> StoreFuture<'a, ReadOutcome> {
        self.0.read(name, maximum)
    }

    fn list<'a>(&'a self, prefix: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
        self.0.list(prefix)
    }

    fn delete<'a>(&'a self, name: &'a ObjectName) -> StoreFuture<'a, ()> {
        self.0.delete(name)
    }
}

#[tokio::test]
async fn prf_4_12_a_publish_whose_step_was_written_without_an_answer_is_done_and_no_conflict() {
    let world = World::new().await;
    let (_, entry) = imported(&world).await;
    let store = kept(Unanswered(
        world.store,
        std::sync::atomic::AtomicBool::new(false),
    ));
    let acts = through(&world, world.acts(), store);
    let around = Around::default();
    let asked = publishing(&world, &entry, "").await;
    let done = act_with((&world, acts, &around), &author(), &entry, asked).await;
    assert!(done.unwrap().published.is_some());
    let records = records(&world, ActivityRecordAct::Publish).await;
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].outcome, ActivityRecordOutcome::Done);
}
