//! What cleaning leaves, as the check, the backup and the next server read it (STO-11.13,
//! STO-9.10, STO-5.9): the first steps of some sequences gone, the last ones kept, no gap and no
//! step without its content, also when a turn stops halfway.

use std::fmt::Write as _;
use std::time::Duration;

use ceyx_contracts::document::Identifier;
use ceyx_index::follow::{FeedSink, Follower};
use ceyx_index::library::{LibraryIndex, TextNameForm};
use ceyx_index::snapshot::{FeedPosition, Positions};
use ceyx_library::entry::{entry_body, entry_sequence};
use ceyx_storage::backup::{backup_store, restore_archive, verify_archive};
use ceyx_storage::check::check_store;
use ceyx_storage::feed::{FeedRecord, FeedWriter, Version};
use ceyx_storage::sequence::{NewStep, StepHolding, StepNumber, StepPlace, write_content};
use ceyx_storage::session::AttemptState;
use ceyx_storage::store::{ObjectName, ObjectStore};

use super::cleaning::{inputs, turn};
use super::days::empty_index;
use super::store::MemoryStore;
use super::trash::trashed_dashboard;
use super::{Server, settings};
use crate::cleaning::Cleaned;

/// A sink that keeps nothing.
struct Nothing;

impl FeedSink for Nothing {
    fn record(&self, _: &ceyx_contracts::generated::Uuid, _: &StepPlace, _: &[FeedRecord]) {}

    fn settled(&self, _: &StepPlace) {}
}

/// Registers another server of 0.3.0 in the store of `server`.
async fn register(server: &Server) -> FeedWriter<'static> {
    let version = Version::parse("0.3.0").unwrap();
    FeedWriter::start(
        server.store,
        server.clock,
        server.writer.randomness,
        version,
    )
    .await
    .unwrap()
}

/// Writes a dashboard in the trash bin until 10:00 of the first day of the tests, with its
/// first version.
async fn trash_a_dashboard(server: &Server) {
    let id = Identifier::parse("d_old").unwrap();
    let written = write_content(server.store, b"version".to_vec(), 0)
        .await
        .unwrap();
    let mut digits = String::new();
    for byte in written.digest() {
        write!(digits, "{byte:02x}").unwrap();
    }
    let state = trashed_dashboard(&id, &digits, "2026-12-18T10:00:00.000Z");
    let step = NewStep {
        holding: StepHolding::State(entry_body(&state).unwrap()),
        record_id: None,
        claim: None,
    };
    let sequence = entry_sequence(&id).unwrap();
    server.writer.write(&sequence, None, step).await.unwrap();
}

/// The positions of the registry and of every feed of the store of `server`, at their ends.
fn ends(server: &Server) -> Positions {
    let mut feeds: Vec<FeedPosition> = Vec::new();
    for name in server.store.names("feeds/") {
        let mut parts = name.split('/').skip(1);
        let identity = ceyx_contracts::generated::Uuid::parse(parts.next().unwrap()).unwrap();
        let number = parts.last().unwrap().parse().unwrap();
        match feeds.last_mut() {
            Some(feed) if feed.server == identity => feed.number = number,
            _ => feeds.push(FeedPosition {
                server: identity,
                number,
            }),
        }
    }
    Positions {
        registry: server.store.names("registry/").len().try_into().unwrap(),
        feeds,
        unsettled: Vec::new(),
    }
}

/// A store whose registry, feed, snapshots and one entry were cleaned, and the positions of
/// its last snapshots.
async fn cleaned(server: &Server) -> Positions {
    trash_a_dashboard(server).await;
    let _second = register(server).await;
    let turns = server.turns(settings());
    let mut positions = ends(server);
    for _ in 0..5 {
        let mut content = empty_index(server);
        positions = ends(server);
        content.positions = positions.clone();
        turns.snapshots_turn(&content, 0).await.unwrap();
        server.clock.advance(Duration::from_mins(11));
    }
    server.advance_hours(25);
    assert!(matches!(turn(server, &[]).await, Cleaned::Condemned(_)));
    server.advance_hours(25);
    assert!(matches!(turn(server, &[]).await, Cleaned::Deleted(_)));
    positions
}

#[tokio::test]
async fn sto_11_13_sto_9_10_case_47_what_cleaning_leaves_passes_the_check_and_a_backup() {
    let server = Server::new().await;
    cleaned(&server).await;
    for first in [
        "registry/000000000/000000000001",
        "work/snapshots/000000000/000000000001",
        "entries/d_old/000000000/000000000001",
    ] {
        assert!(server.store.names(first).is_empty(), "{first} is removed");
    }
    assert_eq!(server.store.names("entries/d_old/").len(), 1);
    let report = check_store(server.store).await.unwrap();
    assert_eq!(report.dropped_steps(), []);
    assert_eq!(report.damaged_contents(), []);
    let folder = std::env::temp_dir().join(format!("ceyx-upkeep-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let path = folder.join("case-47.zip");
    let _ = std::fs::remove_file(&path);
    backup_store(server.store, &path).await.unwrap();
    let restored = MemoryStore::default();
    restore_archive(&verify_archive(&path).await.unwrap(), &restored)
        .await
        .unwrap();
    assert_eq!(restored.names("entries/d_old/").len(), 1);
    assert!(restored.names("work/").is_empty(), "work is left out");
    let report = check_store(&restored).await.unwrap();
    assert_eq!(report.dropped_steps(), []);
}

#[tokio::test]
async fn sto_9_10_sto_5_9_case_49_the_last_registration_stays_and_the_next_server_is_followed() {
    let server = Server::new().await;
    let positions = cleaned(&server).await;
    let kept = server.store.names("registry/");
    assert_eq!(kept, ["registry/000000000/000000000002"]);
    let own = server.writer.server.clone();
    let (store, clock) = (server.store, server.clock);
    let mut follower =
        Follower::after(store, clock, server.writer.randomness, own, &positions).unwrap();
    follower.round(&Nothing).await.unwrap();
    let mut new = register(&server).await;
    assert_eq!(server.store.names("registry/").len(), 2);
    let sign = FeedRecord::Alive {
        version: Version::parse("0.3.0").unwrap(),
        layouts: vec![ceyx_storage::feed::Layout::new(1).unwrap()],
        contracts: vec![ceyx_storage::feed::ContractRead {
            contract: ceyx_contracts::document::ContractName::Step,
            version: Version::parse("1.0.0").unwrap(),
        }],
        configuration: ceyx_contracts::generated::Identity::parse(&format!(
            "sha256:{}",
            "7".repeat(64)
        ))
        .unwrap(),
    };
    assert_eq!(new.write(vec![sign]).await.failure, None);
    follower.round(&Nothing).await.unwrap();
    let alive: Vec<_> = follower
        .alive()
        .into_iter()
        .map(|alive| alive.identity)
        .collect();
    assert_eq!(alive, [new.identity().clone()]);
}

#[tokio::test]
async fn sto_9_10_an_attempt_older_than_its_time_goes_and_a_newer_one_stays() {
    let server = Server::new().await;
    let sealed = inputs(&server, &[]).sealed;
    let step = || NewStep {
        holding: StepHolding::State(ceyx_index::session::session_end_body()),
        record_id: None,
        claim: None,
    };
    let old = AttemptState::from_bytes(vec![1; 32]).sequence().unwrap();
    let _ = sealed.write(&old, None, step()).await.unwrap().unwrap();
    server.advance_hours(24);
    let new = AttemptState::from_bytes(vec![2; 32]).sequence().unwrap();
    let _ = sealed.write(&new, None, step()).await.unwrap().unwrap();
    server.clock.advance(Duration::from_mins(11));
    assert_eq!(turn(&server, &[]).await, Cleaned::Condemned(1));
    server.clock.advance(Duration::from_hours(24));
    assert_eq!(turn(&server, &[]).await, Cleaned::Deleted(1));
    let left = server.store.names("sign_in_attempts/");
    let kept = new.step_object(StepNumber::FIRST).unwrap();
    assert_eq!(left, [kept.as_str()]);
}

#[tokio::test]
async fn sto_11_13_sto_11_16_case_48_the_check_lists_the_step_of_an_entry_whose_content_is_gone() {
    let server = Server::new().await;
    trash_a_dashboard(&server).await;
    let content = server.store.list("content/").await.unwrap();
    let folder = std::env::temp_dir().join(format!("ceyx-upkeep-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let path = folder.join("case-48.zip");
    let _ = std::fs::remove_file(&path);
    backup_store(server.store, &path).await.unwrap();
    let restored = MemoryStore::default();
    restore_archive(&verify_archive(&path).await.unwrap(), &restored)
        .await
        .unwrap();
    assert_eq!(restored.list("content/").await.unwrap(), content);
    server.store.delete(&content[0]).await.unwrap();
    let report = check_store(server.store).await.unwrap();
    let steps: Vec<_> = report
        .dropped_steps()
        .iter()
        .map(ObjectName::as_str)
        .collect();
    assert_eq!(steps, ["entries/d_old/000000000/000000000001"]);
}

#[tokio::test]
async fn sto_5_1_sto_9_8_an_entry_removed_leaves_the_index_of_every_server() {
    let server = Server::new().await;
    trash_a_dashboard(&server).await;
    let forms = TextNameForm::new().unwrap();
    let (store, clock) = (server.store, server.clock);
    let index = LibraryIndex::new();
    index.rebuild(store, &forms).await.unwrap();
    assert_eq!(index.states().unwrap().len(), 1);
    let own = server.writer.server.clone();
    let mut follower = Follower::from_ends(store, clock, server.writer.randomness, own)
        .await
        .unwrap();
    server.advance_hours(2);
    assert!(matches!(turn(&server, &[]).await, Cleaned::Condemned(_)));
    server.advance_hours(25);
    assert!(matches!(turn(&server, &[]).await, Cleaned::Deleted(_)));
    follower.round(&index).await.unwrap();
    index.read_named(store, &forms).await.unwrap();
    assert_eq!(index.states().unwrap(), []);
    assert!(follower.positions().unsettled.is_empty());
}
