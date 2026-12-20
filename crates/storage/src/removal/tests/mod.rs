//! The tests of removal (STO-9.6, STO-9.8, CON-61), with the fake store of the sequences.

pub(crate) mod ports;

use std::collections::BTreeSet;
use std::sync::Mutex;

use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::EndReason;

use super::{
    CondemnedContent, SequenceState, end_body, end_reason_of, read_sequence, read_sequence_after,
    remove_sequence, save_content,
};
use crate::sequence::tests::fake_store::FakeStore;
use crate::sequence::{ContentName, StepHolding, StepNumber, StepPlace, WriteOutcome};
use crate::store::{corrupt, unavailable};
use ports::{Ports, code, published, put, raw_body, sequence, steps_of, tree_of};

/// The condemned names of a test index.
#[derive(Default)]
pub(crate) struct Condemned(pub(crate) Mutex<BTreeSet<(Vec<u8>, u32)>>);

impl Condemned {
    /// Condemns `name`.
    pub(crate) fn condemn(&self, name: &ContentName) {
        self.0
            .lock()
            .unwrap()
            .insert((name.digest().to_vec(), name.generation()));
    }
}

impl CondemnedContent for Condemned {
    fn is_condemned(&self, name: &ContentName) -> Result<bool, Failure> {
        Ok(self
            .0
            .lock()
            .unwrap()
            .contains(&(name.digest().to_vec(), name.generation())))
    }
}

/// An index that cannot say, as one whose round is late.
struct Behind;

impl CondemnedContent for Behind {
    fn is_condemned(&self, _name: &ContentName) -> Result<bool, Failure> {
        Err(unavailable())
    }
}

/// A void step settling step 1 of `settled`.
pub(crate) fn void_of(settled: &str) -> StepHolding {
    StepHolding::Void(StepPlace {
        sequence: sequence(settled),
        number: StepNumber::FIRST,
    })
}

/// The content name of `bytes` under `generation`.
fn named(bytes: &[u8], generation: u32) -> ContentName {
    ContentName::new(ceyx_crypto::sha256(bytes), generation).unwrap()
}

#[tokio::test]
async fn sto_9_6_content_not_condemned_is_written_under_generation_0() {
    let store = FakeStore::default();
    let name = save_content(&store, b"part".to_vec(), &Condemned::default())
        .await
        .unwrap();
    assert_eq!(name, named(b"part", 0));
    assert_eq!(
        store.names(),
        vec![name.object_name().unwrap().as_str().to_owned()]
    );
}

#[tokio::test]
async fn sto_9_6_content_saved_again_after_it_was_condemned_is_written_under_generation_1() {
    let store = FakeStore::default();
    let condemned = Condemned::default();
    let first = save_content(&store, b"part".to_vec(), &condemned)
        .await
        .unwrap();
    condemned.condemn(&first);
    let again = save_content(&store, b"part".to_vec(), &condemned)
        .await
        .unwrap();
    assert_eq!(again, named(b"part", 1));
    assert!(
        store
            .names()
            .contains(&again.object_name().unwrap().as_str().to_owned())
    );
    condemned.condemn(&again);
    let third = save_content(&store, b"part".to_vec(), &condemned)
        .await
        .unwrap();
    assert_eq!(third.generation(), 2);
}

#[tokio::test]
async fn sto_9_6_an_index_that_cannot_say_writes_nothing() {
    let store = FakeStore::default();
    let failure = save_content(&store, b"part".to_vec(), &Behind)
        .await
        .unwrap_err();
    assert_eq!(code(&failure), code(&unavailable()));
    assert!(store.names().is_empty());
}

#[tokio::test]
async fn sto_9_8_a_sequence_removed_by_its_last_step_reads_as_gone() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    let entries = sequence("entries/d_a");
    let state = put(&store, &entries, None, void_of("names/a")).await;
    let removed = remove_sequence(&ports.writer(&store), &entries, Some(&state))
        .await
        .unwrap();
    let WriteOutcome::Written(last) = removed else {
        panic!("the removal was taken");
    };
    assert_eq!(
        read_sequence(&store, &entries).await.unwrap(),
        SequenceState::Gone {
            last,
            reason: EndReason::Removed
        }
    );
}

#[tokio::test]
async fn sto_9_8_a_removal_and_an_act_on_one_step_one_create_wins() {
    let store = FakeStore::default();
    let entries = sequence("entries/d_a");
    let state = put(&store, &entries, None, void_of("names/a")).await;
    let ports = Ports::new(1);
    let removed = remove_sequence(&ports.writer(&store), &entries, Some(&state))
        .await
        .unwrap();
    let late = remove_sequence(&Ports::new(2).writer(&store), &entries, Some(&state))
        .await
        .unwrap();
    assert!(matches!(removed, WriteOutcome::Written(_)));
    assert!(matches!(late, WriteOutcome::Taken(_)));
    assert_eq!(steps_of(&store, &entries).await.len(), 2);
}

#[tokio::test]
async fn con_61_1_forgotten_outside_the_sequence_of_a_person_is_corrupt() {
    let store = FakeStore::default();
    let entries = sequence("entries/d_a");
    let step = put(
        &store,
        &entries,
        None,
        StepHolding::State(end_body(EndReason::Forgotten).unwrap()),
    )
    .await;
    assert_eq!(end_reason_of(&step).unwrap_err(), corrupt());
    assert_eq!(
        read_sequence(&store, &entries).await.unwrap_err(),
        corrupt()
    );
    let people = sequence("people/0a");
    let step = put(
        &store,
        &people,
        None,
        StepHolding::State(end_body(EndReason::Forgotten).unwrap()),
    )
    .await;
    assert_eq!(end_reason_of(&step).unwrap(), Some(EndReason::Forgotten));
}

#[tokio::test]
async fn con_61_1_a_step_after_removed_is_corrupt() {
    let store = FakeStore::default();
    let entries = sequence("entries/d_a");
    let removed = put(
        &store,
        &entries,
        None,
        StepHolding::State(end_body(EndReason::Removed).unwrap()),
    )
    .await;
    put(&store, &entries, Some(&removed), void_of("names/a")).await;
    assert_eq!(
        read_sequence(&store, &entries).await.unwrap_err(),
        corrupt()
    );
    assert_eq!(
        read_sequence_after(&store, removed).await.unwrap_err(),
        corrupt()
    );
}

#[tokio::test]
async fn con_61_2_the_examples_are_read_and_written_again_to_the_same_bytes() {
    let files = published("examples", "ceyx.end");
    assert_eq!(files.len(), 2);
    for path in &files {
        let store = FakeStore::default();
        let people = sequence("people/0a");
        let step = put(
            &store,
            &people,
            None,
            StepHolding::State(raw_body("ceyx.end", tree_of(path))),
        )
        .await;
        let reason = end_reason_of(&step).unwrap().unwrap();
        assert_eq!(
            end_body(reason).unwrap().as_read,
            tree_of(path),
            "{}",
            path.display()
        );
    }
}

#[tokio::test]
async fn con_61_2_each_file_of_the_test_kit_as_a_last_step_is_corrupt() {
    let files = published("test-kit", "ceyx.end");
    assert_eq!(files.len(), 3);
    for path in &files {
        let store = FakeStore::default();
        let people = sequence("people/0a");
        put(
            &store,
            &people,
            None,
            StepHolding::State(raw_body("ceyx.end", tree_of(path))),
        )
        .await;
        assert_eq!(
            read_sequence(&store, &people).await.unwrap_err(),
            corrupt(),
            "{}",
            path.display()
        );
    }
}

#[tokio::test]
async fn con_61_3_a_known_removed_step_with_nothing_after_it_is_gone_in_one_read() {
    let store = FakeStore::default();
    let grants = sequence("grants/f_sales");
    let removed = put(
        &store,
        &grants,
        None,
        StepHolding::State(end_body(EndReason::Removed).unwrap()),
    )
    .await;
    store.take_reads();
    let read = read_sequence_after(&store, removed.clone()).await.unwrap();
    assert_eq!(
        read,
        SequenceState::Gone {
            last: removed,
            reason: EndReason::Removed
        }
    );
    assert_eq!(store.take_reads().len(), 1);
}

#[tokio::test]
async fn sto_9_8_every_failure_of_the_store_while_a_sequence_is_read_or_removed_is_answered() {
    let store = FakeStore::default();
    let entries = sequence("entries/d_a");
    let first = put(&store, &entries, None, void_of("names/a")).await;
    let state = put(
        &store,
        &entries,
        Some(&first),
        StepHolding::State(end_body(EndReason::Removed).unwrap()),
    )
    .await;
    let reads = ports::every_cut(&store, async |cut| read_sequence(cut, &entries).await).await;
    assert!(reads > 1);
    let after =
        async |cut: &dyn crate::store::ObjectStore| read_sequence_after(cut, first.clone()).await;
    assert!(ports::every_cut(&store, after).await > 1);
    let known =
        async |cut: &dyn crate::store::ObjectStore| read_sequence_after(cut, state.clone()).await;
    assert_eq!(ports::every_cut(&store, known).await, 1);
    let ports = Ports::new(1);
    let removal = async |cut: &dyn crate::store::ObjectStore| {
        remove_sequence(&ports.writer(cut), &sequence("grants/f_a"), None).await
    };
    assert!(ports::every_cut(&store, removal).await > 0);
    let saved = async |cut: &dyn crate::store::ObjectStore| {
        save_content(cut, b"part".to_vec(), &Condemned::default()).await
    };
    assert_eq!(ports::every_cut(&store, saved).await, 1);
}
