//! The operations of the local folder (STO-1.1, STO-1.6, STO-4.1, STO-4.9, STO-4.11, STO-4.12).

use super::{TestFolder, code_and_wait, name, open};
use crate::store::{CreateOutcome, FolderUse, ObjectName, ObjectStore, ReadOutcome};
use crate::tree::{ReadFuture, Several};

/// The texts of `names`.
fn texts(names: &[ObjectName]) -> Vec<&str> {
    names.iter().map(ObjectName::as_str).collect()
}

#[tokio::test]
async fn sto_4_9_sto_1_6_a_create_is_read_and_is_a_file_of_the_same_path() {
    let folder = TestFolder::new(3);
    let store = open(folder.path(), FolderUse::Command);
    let object = name("a/b/c");
    let created = store.create(&object, vec![1, 2, 3]).await.unwrap();
    assert_eq!(created, CreateOutcome::Created);
    let read = store.read(&object, 3).await.unwrap();
    assert_eq!(read, ReadOutcome::Found(vec![1, 2, 3]));
    let file = folder.path().join("a").join("b").join("c");
    assert_eq!(std::fs::read(file).unwrap(), [1, 2, 3]);
}

#[tokio::test]
async fn sto_4_1_sto_4_9_a_second_create_answers_exists_and_keeps_the_first_bytes() {
    let folder = TestFolder::new(4);
    let store = open(folder.path(), FolderUse::Command);
    let object = name("a/b");
    assert_eq!(
        store.create(&object, vec![1]).await.unwrap(),
        CreateOutcome::Created
    );
    assert_eq!(
        store.create(&object, vec![2, 2]).await.unwrap(),
        CreateOutcome::Exists
    );
    assert_eq!(
        store.read(&object, 16).await.unwrap(),
        ReadOutcome::Found(vec![1])
    );
    assert_eq!(folder.files(), ["a/b"]);
}

#[tokio::test]
async fn sto_4_1_a_name_never_written_is_absent() {
    let folder = TestFolder::new(5);
    let store = open(folder.path(), FolderUse::Command);
    store.create(&name("a/b"), vec![1]).await.unwrap();
    for text in ["never", "z/y", "a/c"] {
        let read = store.read(&name(text), 16).await.unwrap();
        assert_eq!(read, ReadOutcome::Absent, "{text}");
    }
}

#[tokio::test]
async fn sto_4_12_a_read_above_its_maximum_is_corrupt() {
    let folder = TestFolder::new(6);
    let store = open(folder.path(), FolderUse::Command);
    let object = name("three");
    store.create(&object, vec![1, 2, 3]).await.unwrap();
    let failure = store.read(&object, 2).await.unwrap_err();
    assert_eq!(code_and_wait(&failure), ("CYX_STO_CORRUPT", None));
}

#[tokio::test]
async fn sto_1_1_a_list_gives_the_names_of_a_prefix_sorted_without_temporary_names() {
    let folder = TestFolder::new(7);
    let store = open(folder.path(), FolderUse::Command);
    for text in ["y/1", "x/2", "x/1"] {
        store.create(&name(text), vec![0]).await.unwrap();
    }
    let temporary = folder
        .path()
        .join("x")
        .join(".x.0123456789abcdef0123456789abcdef.tmp");
    std::fs::write(temporary, [0]).unwrap();
    assert_eq!(texts(&store.list("x/").await.unwrap()), ["x/1", "x/2"]);
    assert_eq!(texts(&store.list("").await.unwrap()), ["x/1", "x/2", "y/1"]);
    assert_eq!(texts(&store.list("x").await.unwrap()), ["x/1", "x/2"]);
    assert!(store.list("z/").await.unwrap().is_empty());
}

#[tokio::test]
async fn sto_1_1_sto_3_6_a_list_gives_every_name_its_prefix_begins_wherever_the_prefix_ends() {
    let folder = TestFolder::new(70);
    let store = open(folder.path(), FolderUse::Command);
    let mut every = ["a/b/1", "a/b/2", "a/b-c/1", "a/bc/d/1", "a/c", "ab/1", "b"];
    for text in every {
        store.create(&name(text), vec![0]).await.unwrap();
    }
    every.sort_unstable();
    for prefix in [
        "", "a", "a/", "a/b", "a/b/", "a/b/1", "a/b/1/", "a/b-", "a/bc/d/", "a/c/", "ab", "b/",
        "a//", "/", "../", "./a/", "A/",
    ] {
        let expected = every.iter().filter(|name| name.starts_with(prefix));
        let expected: Vec<&str> = expected.copied().collect();
        assert_eq!(
            texts(&store.list(prefix).await.unwrap()),
            expected,
            "{prefix}"
        );
    }
}

#[tokio::test]
async fn sto_1_1_a_delete_of_an_absent_name_succeeds() {
    let folder = TestFolder::new(8);
    let store = open(folder.path(), FolderUse::Command);
    let object = name("x/1");
    store.create(&object, vec![0]).await.unwrap();
    store.delete(&object).await.unwrap();
    store.delete(&object).await.unwrap();
    assert_eq!(store.read(&object, 16).await.unwrap(), ReadOutcome::Absent);
    store.delete(&name("never/written")).await.unwrap();
}

#[tokio::test]
async fn sto_4_9_a_create_makes_each_missing_directory_of_its_name() {
    let folder = TestFolder::new(30);
    let store = open(folder.path(), FolderUse::Command);
    let object = name("a/b/c");
    let created = store.create(&object, vec![4, 5]).await.unwrap();
    assert_eq!(created, CreateOutcome::Created);
    assert!(folder.path().join("a").is_dir());
    assert!(folder.path().join("a").join("b").is_dir());
    let read = store.read(&object, 16).await.unwrap();
    assert_eq!(read, ReadOutcome::Found(vec![4, 5]));
}

#[tokio::test]
async fn sto_4_9_creates_at_once_in_one_new_directory_all_succeed() {
    let folder = TestFolder::new(900);
    let store = open(folder.path(), FolderUse::Command);
    for round in 0..10 {
        let names: Vec<ObjectName> = (0..64)
            .map(|number| name(&format!("new{round}/a/b/{number}")))
            .collect();
        let creates = names
            .iter()
            .map(|name| -> ReadFuture<'_, _> { store.create(name, vec![1]) });
        let mut creates = Several::new(creates);
        while let Some(created) = creates.next().await {
            assert_eq!(created.unwrap(), CreateOutcome::Created);
        }
    }
}

#[tokio::test]
async fn sto_4_9_a_create_beside_an_object_keeps_its_directories_and_the_object() {
    let folder = TestFolder::new(31);
    let store = open(folder.path(), FolderUse::Command);
    store.create(&name("a/b/c"), vec![1]).await.unwrap();
    let created = store.create(&name("a/b/d"), vec![2]).await.unwrap();
    assert_eq!(created, CreateOutcome::Created);
    assert_eq!(folder.files(), ["a/b/c", "a/b/d"]);
    let first = store.read(&name("a/b/c"), 16).await.unwrap();
    assert_eq!(first, ReadOutcome::Found(vec![1]));
}

#[tokio::test]
async fn sto_4_11_a_create_under_an_object_is_internal_and_keeps_the_object() {
    let folder = TestFolder::new(32);
    let store = open(folder.path(), FolderUse::Command);
    store.create(&name("a"), vec![1, 2]).await.unwrap();
    let failure = store.create(&name("a/b"), vec![3]).await.unwrap_err();
    assert_eq!(code_and_wait(&failure), ("CYX_INTERNAL", None));
    assert_eq!(std::fs::read(folder.path().join("a")).unwrap(), [1, 2]);
    assert_eq!(folder.files(), ["a"]);
}

#[tokio::test]
async fn sto_4_11_a_create_of_a_directory_is_internal_and_keeps_the_object_inside() {
    let folder = TestFolder::new(33);
    let store = open(folder.path(), FolderUse::Command);
    store.create(&name("a/b"), vec![1, 2]).await.unwrap();
    let failure = store.create(&name("a"), vec![3]).await.unwrap_err();
    assert_eq!(code_and_wait(&failure), ("CYX_INTERNAL", None));
    let file = folder.path().join("a").join("b");
    assert_eq!(std::fs::read(file).unwrap(), [1, 2]);
    assert_eq!(folder.files(), ["a/b"]);
}

#[tokio::test]
async fn sto_4_11_a_read_of_a_directory_is_internal() {
    let folder = TestFolder::new(34);
    let store = open(folder.path(), FolderUse::Command);
    store.create(&name("a/b"), vec![1]).await.unwrap();
    let failure = store.read(&name("a"), 16).await.unwrap_err();
    assert_eq!(code_and_wait(&failure), ("CYX_INTERNAL", None));
}

#[tokio::test]
async fn sto_4_11_a_read_under_an_object_is_internal() {
    let folder = TestFolder::new(35);
    let store = open(folder.path(), FolderUse::Command);
    store.create(&name("a"), vec![1]).await.unwrap();
    let failure = store.read(&name("a/b"), 16).await.unwrap_err();
    assert_eq!(code_and_wait(&failure), ("CYX_INTERNAL", None));
}

#[tokio::test]
async fn sto_4_1_a_read_whose_directories_are_missing_is_absent() {
    let folder = TestFolder::new(36);
    let store = open(folder.path(), FolderUse::Command);
    let read = store.read(&name("x/y"), 16).await.unwrap();
    assert_eq!(read, ReadOutcome::Absent);
}
