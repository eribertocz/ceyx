//! The tests of the work of one server (STO-7.4, CON-53), with the fake store of the sequences.

mod due;

use ceyx_clock_and_randomness::WallTime;
use ceyx_contracts::generated::Date;

use super::instant::wall_time_of;
use super::{CleaningPhase, HeldWork, VerificationPhase, Work, WorkStep, read_work, take_work};
use crate::removal::tests::ports::{
    Ports, YieldingStore, published, put, raw_body, steps_of, tree_of,
};
use crate::sequence::tests::fake_store::FakeStore;
use crate::sequence::{ContentName, StepHolding, write_content};
use crate::store::{ObjectStore, corrupt};

/// The work a published file of `ceyx.work_step` is of, by its name.
fn work_of_file(name: &str) -> Work {
    [
        Work::Snapshots,
        Work::DayClose,
        Work::Cleaning,
        Work::Verification,
    ]
    .into_iter()
    .find(|work| name.starts_with(work.as_str()))
    .unwrap()
}

/// The instant `text` of the form of CON-1.12.
fn at(text: &str) -> WallTime {
    wall_time_of(&ceyx_contracts::generated::Instant::parse(text).unwrap()).unwrap()
}

/// The content name of digest `byte` repeated, generation 0.
fn name(byte: u8) -> ContentName {
    ContentName::new([byte; 32], 0).unwrap()
}

/// Takes `step` on `store` as server `ports`, after reading the work, and answers the work read
/// again.
async fn take(store: &dyn ObjectStore, ports: &Ports, step: &WorkStep) -> HeldWork {
    let held = read_work(store, step.work()).await.unwrap();
    assert!(
        take_work(&ports.writer(store), &held, step)
            .await
            .unwrap()
            .is_some()
    );
    read_work(store, step.work()).await.unwrap()
}

#[tokio::test]
async fn con_53_1_a_step_of_work_cleaning_whose_work_is_snapshots_is_corrupt() {
    let store = FakeStore::default();
    let snapshots = published("examples", "ceyx.work_step")
        .into_iter()
        .find(|path| path.ends_with("snapshots.json"))
        .unwrap();
    let cleaning = Work::Cleaning.sequence().unwrap();
    put(
        &store,
        &cleaning,
        None,
        StepHolding::State(raw_body("ceyx.work_step", tree_of(&snapshots))),
    )
    .await;
    assert_eq!(
        read_work(&store, Work::Cleaning).await.unwrap_err(),
        corrupt()
    );
    assert_eq!(cleaning.as_str(), "work/cleaning");
    let held = read_work(&store, Work::Snapshots).await.unwrap();
    let step = WorkStep::DayClose {
        day: Date::parse("2026-06-30").unwrap(),
    };
    assert!(
        take_work(&Ports::new(1).writer(&store), &held, &step)
            .await
            .is_err()
    );
}

#[tokio::test]
async fn con_53_2_the_examples_are_read_and_written_again_to_the_same_bytes() {
    let files = published("examples", "ceyx.work_step");
    assert_eq!(files.len(), 6);
    for path in &files {
        let work = work_of_file(&path.file_name().unwrap().to_string_lossy());
        let store = FakeStore::default();
        put(
            &store,
            &work.sequence().unwrap(),
            None,
            StepHolding::State(raw_body("ceyx.work_step", tree_of(path))),
        )
        .await;
        let held = read_work(&store, work).await.unwrap();
        let (_, said) = held.state().unwrap();
        let again = FakeStore::default();
        let empty = read_work(&again, work).await.unwrap();
        let written = take_work(&Ports::new(1).writer(&again), &empty, said)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(
            written.document().body.as_ref().unwrap().as_read,
            tree_of(path),
            "{}",
            path.display()
        );
    }
}

#[tokio::test]
async fn con_53_2_each_file_of_the_test_kit_as_the_body_of_a_step_is_corrupt() {
    let files = published("test-kit", "ceyx.work_step");
    assert_eq!(files.len(), 8);
    for path in &files {
        for work in [
            Work::Snapshots,
            Work::DayClose,
            Work::Cleaning,
            Work::Verification,
        ] {
            let store = FakeStore::default();
            put(
                &store,
                &work.sequence().unwrap(),
                None,
                StepHolding::State(raw_body("ceyx.work_step", tree_of(path))),
            )
            .await;
            assert_eq!(
                read_work(&store, work).await.unwrap_err(),
                corrupt(),
                "{}",
                path.display()
            );
        }
    }
}

#[tokio::test]
async fn con_53_3_a_snapshot_step_names_the_content_written_before_it_and_a_verification_turn_ends_done()
 {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    let snapshot = write_content(&store, b"snapshot".to_vec(), 0)
        .await
        .unwrap();
    let held = take(&store, &ports, &WorkStep::Snapshots { snapshot }).await;
    assert_eq!(held.state().unwrap().1, &WorkStep::Snapshots { snapshot });
    take(
        &store,
        &ports,
        &WorkStep::Verification(VerificationPhase::Start),
    )
    .await;
    let done = WorkStep::Verification(VerificationPhase::Done { damaged: 2 });
    let held = take(&store, &ports, &done).await;
    assert_eq!(held.state().unwrap().1, &done);
    let too_many = WorkStep::Verification(VerificationPhase::Done { damaged: u64::MAX });
    assert!(
        take_work(&ports.writer(&store), &held, &too_many)
            .await
            .is_err()
    );
}

#[tokio::test]
async fn con_53_5_a_body_over_1_kb_is_corrupt() {
    let store = FakeStore::default();
    let mut tree = tree_of(&published("examples", "ceyx.work_step")[0]);
    if let ceyx_contracts::document::Node::Object(fields) = &mut tree {
        fields.push((
            "padding".to_owned(),
            ceyx_contracts::document::Node::Text("x".repeat(1_000)),
        ));
    }
    put(
        &store,
        &Work::Cleaning.sequence().unwrap(),
        None,
        StepHolding::State(raw_body("ceyx.work_step", tree)),
    )
    .await;
    assert_eq!(
        read_work(&store, Work::Cleaning).await.unwrap_err(),
        corrupt()
    );
}

#[tokio::test]
async fn sto_7_4_two_servers_take_the_same_work_step_and_one_does_the_work() {
    let store = FakeStore::default();
    let shared = YieldingStore(&store);
    let (first, second) = (Ports::new(1), Ports::new(2));
    let condemned = name(3);
    let step = WorkStep::Cleaning {
        phase: CleaningPhase::Condemn,
        condemned,
    };
    let (held_one, held_two) = tokio::join!(
        read_work(&shared, Work::Cleaning),
        read_work(&shared, Work::Cleaning)
    );
    let (held_one, held_two) = (held_one.unwrap(), held_two.unwrap());
    let (writer_one, writer_two) = (first.writer(&shared), second.writer(&shared));
    let (one, two) = tokio::join!(
        take_work(&writer_one, &held_one, &step),
        take_work(&writer_two, &held_two, &step),
    );
    let taken = [one.unwrap(), two.unwrap()];
    assert_eq!(taken.iter().filter(|step| step.is_some()).count(), 1);
    assert_eq!(
        steps_of(&store, &Work::Cleaning.sequence().unwrap())
            .await
            .len(),
        1
    );
    assert_eq!(
        at("2026-12-10T09:00:12.5Z"),
        at("2026-12-10T09:00:12.500000000Z")
    );
}
