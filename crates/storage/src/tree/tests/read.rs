//! The tests of reading the folder tree strictly (CON-49.2, CON-50).

use ceyx_contracts::document::canonical_bytes;

use super::super::body::{part_bytes, part_folders, parts_of, tree_body};
use super::super::folder::bucket_of;
use super::super::read::{folders_sequence, read_tree};
use super::{Lowercase, id, raw_tree, seed, shared};
use crate::removal::tests::ports::{published, put, raw_body, tree_of};
use crate::sequence::StepHolding;
use crate::sequence::tests::fake_store::FakeStore;
use crate::store::corrupt;

#[tokio::test]
async fn con_49_2_the_examples_are_read_and_written_again_to_the_same_bytes() {
    let files = published("examples", "ceyx.folder_tree");
    assert_eq!(files.len(), 2);
    for path in &files {
        let store = FakeStore::default();
        let step = put(
            &store,
            &folders_sequence().unwrap(),
            None,
            StepHolding::State(raw_body("ceyx.folder_tree", tree_of(path))),
        )
        .await;
        let parts = parts_of(&step).unwrap();
        assert_eq!(
            tree_body(&parts).unwrap().as_read,
            tree_of(path),
            "{}",
            path.display()
        );
    }
}

#[tokio::test]
async fn con_49_2_each_file_of_the_test_kit_as_the_body_of_a_step_is_corrupt() {
    let files = published("test-kit", "ceyx.folder_tree");
    assert_eq!(files.len(), 3);
    for path in &files {
        let store = FakeStore::default();
        put(
            &store,
            &folders_sequence().unwrap(),
            None,
            StepHolding::State(raw_body("ceyx.folder_tree", tree_of(path))),
        )
        .await;
        assert_eq!(
            read_tree(&store, &Lowercase).await.unwrap_err(),
            corrupt(),
            "{}",
            path.display()
        );
    }
}

#[test]
fn con_50_2_the_example_part_is_read_and_written_again_to_the_same_bytes() {
    for path in published("examples", "ceyx.folder_tree_part") {
        let bytes = canonical_bytes(&tree_of(&path));
        let (bucket, folders) = part_folders(&bytes).unwrap();
        assert_eq!(
            part_bytes(bucket, folders.iter()).unwrap(),
            bytes,
            "{}",
            path.display()
        );
    }
}

#[tokio::test]
async fn con_50_2_con_50_3_each_file_of_the_test_kit_as_a_part_is_corrupt() {
    let files = published("test-kit", "ceyx.folder_tree_part");
    assert_eq!(files.len(), 5);
    for path in &files {
        let store = FakeStore::default();
        raw_tree(&store, vec![(18, canonical_bytes(&tree_of(path)))]).await;
        assert_eq!(
            read_tree(&store, &Lowercase).await.unwrap_err(),
            corrupt(),
            "{}",
            path.display()
        );
    }
}

#[tokio::test]
async fn con_50_4_a_part_of_another_bucket_a_missing_parent_a_cycle_and_two_names_are_corrupt() {
    let sales = shared("f_sales", "Sales", None);
    let bucket = bucket_of(&sales.id);
    let cases = [
        vec![(
            bucket.wrapping_add(1),
            part_bytes(bucket.wrapping_add(1), [&sales].into_iter()).unwrap(),
        )],
        vec![(
            bucket,
            part_bytes(bucket.wrapping_add(1), [&sales].into_iter()).unwrap(),
        )],
        vec![(
            bucket,
            part_bytes(
                bucket,
                [&shared("f_sales", "Sales", Some("f_none"))].into_iter(),
            )
            .unwrap(),
        )],
    ];
    for parts in cases {
        let store = FakeStore::default();
        raw_tree(&store, parts).await;
        assert_eq!(read_tree(&store, &Lowercase).await.unwrap_err(), corrupt());
    }
    let first = shared("f_a", "A", Some("f_b"));
    let second = shared("f_b", "B", Some("f_a"));
    let same = (shared("f_a", "Sales", None), shared("f_b", "sales", None));
    for (one, two) in [(first, second), same] {
        let store = FakeStore::default();
        let (bucket_one, bucket_two) = (bucket_of(&one.id), bucket_of(&two.id));
        assert_ne!(bucket_one, bucket_two);
        raw_tree(
            &store,
            vec![
                (
                    bucket_one,
                    part_bytes(bucket_one, [&one].into_iter()).unwrap(),
                ),
                (
                    bucket_two,
                    part_bytes(bucket_two, [&two].into_iter()).unwrap(),
                ),
            ],
        )
        .await;
        assert_eq!(read_tree(&store, &Lowercase).await.unwrap_err(), corrupt());
    }
}

#[tokio::test]
async fn con_50_1_the_folders_of_a_part_out_of_byte_order_of_id_are_corrupt() {
    let ids: Vec<String> = (0_u32..)
        .map(|index| format!("f_{index}"))
        .filter(|folder| bucket_of(&id(folder)) == bucket_of(&id("f_0")))
        .take(2)
        .collect();
    let (one, two) = (shared(&ids[0], "One", None), shared(&ids[1], "Two", None));
    let bucket = bucket_of(&one.id);
    let store = FakeStore::default();
    raw_tree(
        &store,
        vec![(
            bucket,
            part_bytes(bucket, [&two, &one].into_iter()).unwrap(),
        )],
    )
    .await;
    assert_eq!(read_tree(&store, &Lowercase).await.unwrap_err(), corrupt());
    let store = FakeStore::default();
    let tree = seed(&store, vec![one, two]).await;
    assert_eq!(tree.folders().count(), 2);
}

#[tokio::test]
async fn con_49_1_an_empty_store_has_a_tree_with_no_folder() {
    let store = FakeStore::default();
    let tree = read_tree(&store, &Lowercase).await.unwrap();
    assert!(tree.last().is_none());
    assert_eq!(tree.folders().count(), 0);
    assert!(store.names().is_empty());
}
