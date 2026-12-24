//! What a server keeps of the folder tree between its acts (STO-3.13, STO-5.4).

use std::future::Future;

use super::super::kept::{KeptTree, MOST_KEPT_BYTES};
use super::super::{Folder, TreeChange, read_tree};
use super::{Lowercase, change, id, personal, seed, shared};
use crate::sequence::tests::fake_store::FakeStore;
use crate::store::corrupt;
use crate::tree::read::folders_sequence;

/// The names among `names` under `prefix`.
fn under(names: &[String], prefix: &str) -> usize {
    names.iter().filter(|name| name.starts_with(prefix)).count()
}

/// The shared folders `f_0` to the one before `f_<count>`, ten in each.
fn folders(count: usize) -> Vec<Folder> {
    (0..count)
        .map(|index| {
            let parent = (index >= 10).then(|| format!("f_{}", index / 10 - 1));
            let name = format!("Folder {index}");
            shared(&format!("f_{index}"), &name, parent.as_deref())
        })
        .collect()
}

/// The requests of a rename of `f_7` in a tree of `count` folders that `kept` holds: the reads of
/// steps, the reads of parts, the lists and the parts written.
async fn requests_of_a_rename(count: usize) -> [usize; 4] {
    let store = FakeStore::default();
    seed(&store, folders(count)).await;
    let kept = KeptTree::default();
    let tree = kept.read(&store, &Lowercase).await.unwrap();
    assert_eq!(tree.folders().count(), count);
    let contents = under(&store.names(), "content/");
    store.take_reads();
    store.take_lists();

    let on = kept.read(&store, &Lowercase).await.unwrap();
    change(
        &store,
        &on,
        TreeChange::Update(shared("f_7", "Seven", None)),
    )
    .await;

    let written = under(&store.names(), "content/") - contents;
    store.take_reads();
    store.take_lists();
    let renamed = kept.read(&store, &Lowercase).await.unwrap();
    assert_eq!(renamed.folder(&id("f_7")).unwrap().name, "Seven");
    let reads = store.take_reads();
    let steps = under(&reads, "folders/");
    [steps, reads.len() - steps, store.take_lists(), written]
}

#[tokio::test]
async fn sto_3_13_test_case_44_an_act_reads_the_last_step_and_writes_one_part_at_any_size() {
    let small = requests_of_a_rename(1_000).await;
    let large = requests_of_a_rename(10_000).await;
    // The last step known, the one after it and the one past it; the one part that changed.
    assert_eq!(small, [3, 1, 0, 1]);
    assert_eq!(large, small);
}

#[tokio::test]
async fn sto_3_13_sto_5_4_a_tree_that_did_not_change_costs_its_last_step_and_no_part() {
    let store = FakeStore::default();
    seed(&store, folders(1_000)).await;
    let kept = KeptTree::default();
    let first = kept.read(&store, &Lowercase).await.unwrap();
    store.take_reads();
    store.take_lists();
    let again = kept.read(&store, &Lowercase).await.unwrap();
    assert!(std::sync::Arc::ptr_eq(&first, &again));
    let step = |number| folders_sequence().unwrap().step_object(number).unwrap();
    let last = first.last().unwrap().number();
    let expected = [last, last.next().unwrap()].map(|number| step(number).as_str().to_owned());
    assert_eq!(store.take_reads(), expected);
    assert_eq!(store.take_lists(), 0);
}

#[tokio::test]
async fn sto_3_13_no_more_bytes_of_parts_are_kept_than_the_bound() {
    assert_eq!(MOST_KEPT_BYTES, 134_217_728);
    let store = FakeStore::default();
    let folders = (0..500).map(|index| personal(&format!("f_{index}"), "2026-12-18", 2_000));
    let tree = seed(&store, folders.collect()).await;
    let whole: usize = tree.folders().map(Folder::memory_bytes).sum();
    let bound = whole / 2;
    let kept = KeptTree::within(bound);
    let read = kept.read(&store, &Lowercase).await.unwrap();
    assert_eq!(*read, tree);
    assert!(kept.bytes() <= bound, "{} of {bound}", kept.bytes());
    assert!(kept.bytes() > bound - 3 * 11_000, "the room is used");
    store.take_reads();
    let read = kept.read(&store, &Lowercase).await.unwrap();
    assert_eq!(*read, tree, "what does not fit is read again");
    let parts = under(&store.take_reads(), "content/");
    assert!(parts > 0 && parts < 256, "{parts}");
    let nothing = KeptTree::within(0);
    nothing.read(&store, &Lowercase).await.unwrap();
    assert_eq!(nothing.bytes(), 0);
}

#[tokio::test]
async fn sto_3_13_one_part_of_each_bucket_is_kept_whatever_changes() {
    let store = FakeStore::default();
    let mut tree = seed(&store, folders(300)).await;
    let kept = KeptTree::default();
    kept.read(&store, &Lowercase).await.unwrap();
    let before = kept.bytes();
    for round in 0..20 {
        let name = format!("Named {round:02}");
        tree = change(
            &store,
            &tree,
            TreeChange::Update(shared("f_7", &name, None)),
        )
        .await;
        assert_eq!(*kept.read(&store, &Lowercase).await.unwrap(), tree);
    }
    assert!(kept.bytes().abs_diff(before) < 64, "{before}");
}

#[tokio::test]
async fn sto_3_13_a_damaged_part_is_never_kept() {
    let store = FakeStore::default();
    let tree = seed(&store, folders(20)).await;
    let changed = change(
        &store,
        &tree,
        TreeChange::Update(shared("f_7", "Seven", None)),
    )
    .await;
    let bucket = super::bucket_of(&id("f_7"));
    let object = changed.part(bucket).unwrap().object_name().unwrap();
    store.put(object.as_str(), b"another part".to_vec());
    let kept = KeptTree::default();
    for _ in 0..2 {
        let failure = kept.read(&store, &Lowercase).await.unwrap_err();
        assert_eq!(failure, corrupt());
        assert_eq!(kept.bytes(), 0);
    }
}

#[tokio::test]
async fn sto_5_4_a_store_restored_under_a_server_is_read_as_it_is_now() {
    let (store, other) = (FakeStore::default(), FakeStore::default());
    let tree = seed(&store, folders(20)).await;
    change(
        &store,
        &tree,
        TreeChange::Update(shared("f_7", "Seven", None)),
    )
    .await;
    let restored = seed(&other, vec![shared("f_new", "New", None)]).await;
    let kept = KeptTree::default();
    kept.read(&store, &Lowercase).await.unwrap();
    let read = kept.read(&other, &Lowercase).await.unwrap();
    assert_eq!(*read, restored);
    assert_eq!(*kept.read(&other, &Lowercase).await.unwrap(), restored);
    assert_eq!(read_tree(&other, &Lowercase).await.unwrap(), restored);
}

#[tokio::test]
async fn sto_3_13_a_void_step_after_the_tree_changes_only_the_end() {
    let store = FakeStore::default();
    let tree = seed(&store, folders(20)).await;
    let kept = KeptTree::default();
    kept.read(&store, &Lowercase).await.unwrap();
    let sequence = folders_sequence().unwrap();
    let last = tree.last().unwrap();
    let settles = crate::sequence::StepPlace {
        sequence: sequence.clone(),
        number: last.number().next().unwrap(),
    };
    let void = crate::sequence::StepHolding::Void(settles);
    crate::removal::tests::ports::put(&store, &sequence, Some(last), void).await;
    store.take_reads();
    let read = kept.read(&store, &Lowercase).await.unwrap();
    assert_eq!(under(&store.take_reads(), "content/"), 0);
    assert_eq!(read.last().unwrap().number().get(), 2);
    assert_eq!(read.state(), tree.state());
    assert_eq!(read.folders().count(), 20);
}

#[tokio::test]
async fn con_17_9_the_turn_of_a_server_is_taken_by_one_act_at_a_time() {
    let kept = KeptTree::default();
    let first = kept.turn().await;
    let mut second = std::pin::pin!(kept.turn());
    std::future::poll_fn(|context| {
        assert!(second.as_mut().poll(context).is_pending());
        std::task::Poll::Ready(())
    })
    .await;
    drop(first);
    drop(second.await);
}
