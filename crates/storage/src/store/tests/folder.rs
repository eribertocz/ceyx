//! The operations of the local folder (STO-1.1, STO-1.6, STO-4.1, STO-4.9, STO-4.12).

use super::{TestFolder, code_and_wait, name, open};
use crate::store::{CreateOutcome, FolderUse, ObjectName, ObjectStore, ReadOutcome};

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
    for text in ["never", "a", "a/b/c", "z/y"] {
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
