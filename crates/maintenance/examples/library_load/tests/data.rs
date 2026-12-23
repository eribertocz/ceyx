//! The data of STO-12.21 and the items of STO-12.20.

use ceyx_contracts::document::Identifier;
use ceyx_storage::store::ObjectStore;
use ceyx_storage::tree::{FolderKind, read_tree};

use super::run;
use crate::data::{DataSize, write_folders, write_personal_entries, write_shared_entries};
use crate::items::{ItemSize, ItemTexts};
use crate::small::server_in_memory;
use crate::texts::Words;

/// The bytes of the texts of an item of `size`, and how many texts its tabs and panels have.
fn texts_of(size: ItemSize) -> (ItemTexts, usize) {
    let run = run();
    let words = Words::new(run.randomness).unwrap();
    let texts = ItemTexts::new(&words, run.randomness, size).unwrap();
    let bytes = texts.name.len()
        + texts.description.len()
        + texts.tags.iter().map(String::len).sum::<usize>()
        + texts.texts.iter().map(String::len).sum::<usize>();
    (texts, bytes)
}

#[test]
fn sto_12_20_the_reference_item_has_the_texts_of_dashboard_a() {
    let (texts, _) = texts_of(ItemSize::Reference);
    assert_eq!((texts.name.len(), texts.description.len()), (40, 200));
    assert_eq!(texts.tags.len(), 5);
    assert!(texts.tags.iter().all(|tag| tag.len() == 10));
    assert_eq!(texts.texts.len(), 13);
    assert!(texts.texts.iter().all(|text| text.len() == 30));
}

#[test]
fn sto_12_20_the_largest_item_fills_the_4_096_bytes_with_whole_texts() {
    let (texts, bytes) = texts_of(ItemSize::Largest);
    assert_eq!((texts.name.len(), texts.description.len()), (200, 2_000));
    assert_eq!((texts.tags.len(), texts.tags[0].len()), (20, 50));
    assert!(bytes <= 4_096 && bytes + 30 > 4_096, "{bytes}");
}

#[tokio::test]
async fn sto_12_21_the_folders_are_ten_under_each_and_their_grants_on_the_first_two_levels() {
    let run = run();
    let (store, server) = server_in_memory(run.clock, run.randomness).await.unwrap();
    let words = Words::new(run.randomness).unwrap();
    let size = DataSize {
        people: 2,
        shared: 25,
        in_each: 1,
    };
    write_personal_entries(&server, &words, size, ItemSize::Reference)
        .await
        .unwrap();
    let folders = write_folders(&server, &words, size).await.unwrap();
    let entries = write_shared_entries(&server, &words, &folders, size, ItemSize::Reference)
        .await
        .unwrap();

    let tree = read_tree(store, server.forms).await.unwrap();
    let parent = |id: &Identifier| tree.folder(id).unwrap().parent.clone();
    let personal = tree
        .folders()
        .filter(|folder| folder.kind != FolderKind::Shared);
    assert_eq!(personal.count(), 2);
    assert_eq!(folders.shared.len(), 25);
    assert!(folders.shared[..10].iter().all(|id| parent(id).is_none()));
    assert_eq!(parent(&folders.shared[10]), Some(folders.shared[0].clone()));
    assert_eq!(parent(&folders.shared[24]), Some(folders.shared[1].clone()));
    let steps = |prefix: &'static str| async move { store.list(prefix).await.unwrap().len() };
    assert_eq!(steps("grants/").await, 12, "ten at the top and two below");
    // Each personal entry takes three acts, each shared one a step.
    assert_eq!((entries.len(), steps("entries/").await), (25, 25 + 2 * 3));
}
