//! Content objects (STO-3.1, STO-3.8).

use std::fmt::Write as _;

use ceyx_crypto::sha256;

use super::fake_store::{FakeStore, ScriptedCreate};
use super::{TestFolder, code};
use crate::sequence::{ContentName, read_content, write_content};
use crate::store::{ObjectName, ObjectStore, ReadOutcome};

/// The object name of the content `bytes` in `generation`, written by hand.
fn content_object(bytes: &[u8], generation: u32) -> String {
    let hex = sha256(bytes).iter().fold(String::new(), |mut text, byte| {
        let _ = write!(text, "{byte:02x}");
        text
    });
    format!("content/{hex}/{generation}")
}

#[tokio::test]
async fn sto_3_1_content_written_twice_is_one_object_and_both_writes_succeed() {
    let folder = TestFolder::new(1);
    let store = folder.store();
    let bytes = b"{\"a\":1}".to_vec();
    let first = write_content(&store, bytes.clone(), 0).await.unwrap();
    let second = write_content(&store, bytes.clone(), 0).await.unwrap();
    assert_eq!(first, second);
    let expected = content_object(&bytes, 0);
    assert_eq!(first.object_name().unwrap().as_str(), expected);
    let listed = store.list("content/").await.unwrap();
    let names: Vec<&str> = listed.iter().map(ObjectName::as_str).collect();
    assert_eq!(names, [expected.as_str()]);
}

#[tokio::test]
async fn sto_3_1_a_generation_is_written_and_one_above_999_999_is_internal() {
    let store = FakeStore::default();
    let bytes = b"{\"b\":2}".to_vec();
    let name = write_content(&store, bytes.clone(), 1).await.unwrap();
    assert_eq!(name.generation(), 1);
    assert_eq!(store.names(), [content_object(&bytes, 1)]);
    let failure = write_content(&store, bytes, 1_000_000).await.unwrap_err();
    assert_eq!(code(&failure), "CYX_INTERNAL");
    assert_eq!(store.take_sent().len(), 1);
    let failure = ContentName::new(sha256(b""), 1_000_000).unwrap_err();
    assert_eq!(code(&failure), "CYX_INTERNAL");
}

#[tokio::test]
async fn sto_3_1_a_content_object_altered_in_the_store_is_corrupt() {
    let store = FakeStore::default();
    let bytes = b"{\"c\":3}".to_vec();
    let name = write_content(&store, bytes.clone(), 0).await.unwrap();
    let read = read_content(&store, &name, 64).await.unwrap();
    assert_eq!(read, ReadOutcome::Found(bytes.clone()));
    store.put(&content_object(&bytes, 0), b"{\"c\":4}".to_vec());
    let failure = read_content(&store, &name, 64).await.unwrap_err();
    assert_eq!(code(&failure), "CYX_STO_CORRUPT");
    let missing = ContentName::new(sha256(b"never"), 0).unwrap();
    assert_eq!(
        read_content(&store, &missing, 64).await.unwrap(),
        ReadOutcome::Absent
    );
}

#[tokio::test]
async fn sto_3_1_content_larger_than_the_caller_allows_is_corrupt() {
    let store = FakeStore::default();
    let bytes = vec![b'x'; 65];
    let name = write_content(&store, bytes, 0).await.unwrap();
    let failure = read_content(&store, &name, 64).await.unwrap_err();
    assert_eq!(code(&failure), "CYX_STO_CORRUPT");
}

#[tokio::test]
async fn sto_3_1_sto_3_8_content_after_an_unclear_create_is_read_and_sent_again_at_most_twice() {
    let store = FakeStore::default();
    store.script(&[ScriptedCreate::WriteThenUnclear]);
    write_content(&store, b"one".to_vec(), 0).await.unwrap();
    assert_eq!(store.take_sent().len(), 1);
    store.script(&[
        ScriptedCreate::UnclearWithoutWrite,
        ScriptedCreate::UnclearWithoutWrite,
    ]);
    write_content(&store, b"two".to_vec(), 0).await.unwrap();
    assert_eq!(store.take_sent(), vec![b"two".to_vec(); 3]);
    store.script(&[ScriptedCreate::UnclearWithoutWrite; 3]);
    let failure = write_content(&store, b"three".to_vec(), 0)
        .await
        .unwrap_err();
    assert_eq!(code(&failure), "CYX_STO_UNAVAILABLE");
    assert_eq!(store.take_sent(), vec![b"three".to_vec(); 3]);
    store.put(&content_object(b"four", 0), b"other".to_vec());
    store.script(&[ScriptedCreate::UnclearWithoutWrite]);
    let failure = write_content(&store, b"four".to_vec(), 0)
        .await
        .unwrap_err();
    assert_eq!(code(&failure), "CYX_STO_CORRUPT");
}
