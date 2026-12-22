//! The turns of Maintenance of the server (STO-7.4, CON-53.3): once the index is loaded, each
//! work that is due has its step, and nothing is done twice.

use std::time::Duration;

use ceyx_contracts::document::Identifier;
use ceyx_library::entry::read_entry;
use ceyx_storage::store::{ObjectStore, ReadOutcome};
use ceyx_storage::tree::read_tree;
use ceyx_storage::work::{Work, read_work};
use ceyx_web_door::admin::HealthPorts;

use super::folder;
use super::library::{ADMINISTRATORS, block_on, import_request, new_folder, post, server};
use crate::server::Shared;
use crate::server::handlers::ServerPorts;
use crate::server::rounds::follow_feeds;
use crate::server::turns::turns_once;

#[test]
fn con_53_3_the_turns_that_are_due_are_taken_once_each() {
    let (server, _) = server(&folder("maintenance-turns"), "", false);
    let shared = server.shared;
    block_on(async {
        tokio::spawn(follow_feeds(shared, false));
        server.round().await;
        assert_eq!(shared.library.index.states().unwrap().len(), 0);
        let mut last = Vec::new();
        for _ in 0..2 {
            turns_once(shared).await;
            server.round().await;
            let mut steps = Vec::new();
            for work in [
                Work::DayClose,
                Work::Snapshots,
                Work::Cleaning,
                Work::Verification,
            ] {
                let held = read_work(shared.store, work).await.unwrap();
                steps.push(held.last().map(|step| step.number().get()));
            }
            last.push(steps);
        }
        assert_eq!(last[0], last[1], "no turn is due again at once");
        assert!(last[0][0].is_some(), "the day before is closed: {last:?}");
        assert!(last[0][1].is_some(), "a snapshot is written: {last:?}");
        let observed = ServerPorts(shared).observed().await.unwrap();
        assert_eq!(observed.damage, []);
    });
}

#[test]
fn con_15_8_sto_8_5_the_records_a_turn_of_cleaning_removed_are_recorded_once() {
    let (server, _) = server(&folder("maintenance-removed"), "", false);
    let shared = server.shared;
    let recorder = &shared.recorder;
    block_on(async {
        recorder.records_removed(1).await.unwrap();
        recorder.close().await.unwrap();
        // The day of the first record is closed, and then passes its keeping time.
        for days in [1, 401, 2] {
            server.clock.advance(Duration::from_hours(24 * days));
            turns_once(shared).await;
        }
        let mut count = 0;
        for name in shared.store.list("activity/").await.unwrap() {
            if let ReadOutcome::Found(bytes) = shared.store.read(&name, 5_000_000).await.unwrap() {
                let text = String::from_utf8_lossy(&bytes).into_owned();
                count += text.matches("\"act\":\"records_removed\"").count();
            }
        }
        assert_eq!(count, 1, "the first record went with its day");
    });
}

#[test]
fn sto_7_8_no_turn_is_taken_once_the_server_left_its_feed() {
    let (server, _) = server(&folder("maintenance-left"), "", false);
    let shared = server.shared;
    block_on(async {
        *shared.feed.write().await = None;
        turns_once(shared).await;
        let held = read_work(shared.store, Work::Cleaning).await.unwrap();
        assert!(held.last().is_none());
    });
}

/// The text member `name` of the JSON object `body`, at its first place.
fn member(body: &str, name: &str) -> String {
    let key = format!("\"{name}\":\"");
    let start = body.find(&key).unwrap() + key.len();
    body[start..].split('"').next().unwrap().to_owned()
}

/// The request of the person of `cookie` to `target` with the members `more` of `request`.
fn library_request(cookie: &str, target: &str, more: &str) -> ceyx_http_server::InboundRequest {
    let body =
        format!("{{\"contract\":\"ceyx.library_request\",\"contract_version\":\"1.0.0\",{more}}}");
    post(target, cookie, &body)
}

/// How many of `folders` the tree still holds, and one more while the entry `entry` is stored.
async fn held(shared: &Shared, folders: [&str; 2], entry: &str) -> usize {
    let tree = read_tree(shared.store, &shared.library.forms)
        .await
        .unwrap();
    let folders = folders
        .into_iter()
        .filter(|id| tree.folder(&Identifier::parse(id).unwrap()).is_some())
        .count();
    let entry = Identifier::parse(entry).unwrap();
    let entry = read_entry(shared.store, &entry).await.unwrap();
    folders + usize::from(entry.is_some())
}

#[test]
fn con_66_4_a_folder_deleted_is_removed_with_what_it_held_once_its_time_passes() {
    let tables = format!("{ADMINISTRATORS}\n[keep]\ntrash = \"7d\"\n");
    let (server, cookie) = server(&folder("maintenance-trash"), &tables, true);
    let shared = server.shared;
    block_on(async {
        tokio::spawn(follow_feeds(shared, false));
        server.round().await;
        let folder = server.json(new_folder(&cookie, "Sales")).await;
        let (top, on) = (member(&folder, "id"), member(&folder, "identity"));
        let more =
            format!("\"request\":\"create_folder\",\"name\":\"Europe\",\"parent\":\"{top}\"");
        let under = server
            .json(library_request(&cookie, "/api/v1/folders", &more))
            .await;
        let under = member(&under, "id");
        let entry = server
            .json(import_request(&cookie, &format!("&folder={under}")))
            .await;
        let entry = member(&entry, "id");
        let deleted_at = shared.clock.wall_time();
        let more = format!("\"request\":\"delete_folder\",\"on\":\"{on}\"");
        let target = format!("/api/v1/folders/{top}/acts");
        let deleted = server.json(library_request(&cookie, &target, &more)).await;
        assert!(deleted.contains("\"trash\":{"), "{deleted}");
        let held = async || held(shared, [&top, &under], &entry).await;
        let until = deleted_at + Duration::from_hours(7 * 24);
        // A turn of cleaning every day until a moment before the time passes, then after it.
        for _ in 0..7 {
            assert_eq!(held().await, 3, "none before its time");
            server
                .clock
                .advance(Duration::from_hours(24) - Duration::from_secs(10));
            server.round().await;
            turns_once(shared).await;
        }
        assert!(Some(shared.clock.wall_time()) < until);
        assert_eq!(held().await, 3, "none before its time");
        let mut left = 3;
        for _ in 0..3 {
            server.clock.advance(Duration::from_hours(24));
            server.round().await;
            turns_once(shared).await;
            left = held().await;
            assert!(left == 0 || left == 3, "the three together: {left}");
        }
        assert_eq!(left, 0);
    });
}
