//! The damage the reads of the server find (STO-3.1, CON-67.5): the name and the instant of a
//! step and of a content object that are not whole, and nothing of those that are.

use std::sync::Arc;

use ceyx_clock_and_randomness::{Clock, ManualClock, WallTime};
use ceyx_crypto::SystemRandomness;
use ceyx_storage::sequence::{SequenceName, StepNumber, write_content};
use ceyx_storage::store::{FolderUse, LocalFolder, ObjectName, ObjectStore};

use super::folder;
use super::library::block_on;
use crate::server::watched_store::WatchedStore;

#[test]
fn con_67_5_a_damaged_step_and_a_damaged_content_are_named_and_whole_ones_are_not() {
    let folder = folder("watched");
    let store: &'static LocalFolder = Box::leak(Box::new(
        LocalFolder::open(
            &folder.join("store"),
            Arc::new(SystemRandomness),
            FolderUse::Command,
        )
        .unwrap(),
    ));
    let clock: &'static dyn Clock = Box::leak(Box::new(ManualClock::new(
        WallTime::from_unix_nanoseconds(1_800_000_000_000_000_000),
    )));
    let watched = WatchedStore::new(store, clock);
    let step = SequenceName::new("folders")
        .unwrap()
        .step_object(StepNumber::FIRST)
        .unwrap();
    let content = ObjectName::new(&format!("content/{}/0", "0".repeat(64))).unwrap();
    block_on(async {
        let whole = write_content(&watched, b"whole".to_vec(), 0).await.unwrap();
        let whole = whole.object_name().unwrap();
        for name in [&step, &content] {
            store.create(name, b"not whole".to_vec()).await.unwrap();
        }
        for name in [&whole, &step, &step, &content] {
            watched.read(name, 1_000).await.unwrap();
        }
    });
    let found: Vec<(String, String, String)> = watched
        .damage()
        .into_iter()
        .map(|damage| {
            (
                damage.sequence,
                damage.finding,
                damage.found_at.as_str().to_owned(),
            )
        })
        .collect();
    let at = clock.wall_time().rfc3339().unwrap();
    let corrupt = "CYX_STO_CORRUPT".to_owned();
    assert_eq!(
        found,
        [
            (content.as_str().to_owned(), corrupt.clone(), at.clone()),
            ("folders".to_owned(), corrupt, at),
        ]
    );
}
