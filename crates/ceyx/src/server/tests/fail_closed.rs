//! A feed that cannot be followed (STO-5.17, storage test case 41): what must fail closed is read
//! from storage, Health names the feed and the step, and the server stays ready.

use std::path::{Path, PathBuf};
use std::time::Duration;

use ceyx_http_server::{Handler, RequestHead};
use ceyx_web_door::admin::HealthPorts;
use ceyx_web_door::sign_out::SignOutPorts;

use super::door::get;
use super::folder;
use super::library::{ADMINISTRATORS, Running, asking, block_on, new_folder, server};
use crate::server::handlers::ServerPorts;
use crate::server::rounds::follow_feeds;

/// The files of the feed of `server` in the store of `folder`, in the order of their numbers.
fn feed_files(folder: &Path, server: &Running) -> Vec<PathBuf> {
    let feed = folder
        .join("store/feeds")
        .join(server.shared.server.as_str());
    let mut files: Vec<PathBuf> = std::fs::read_dir(feed)
        .unwrap()
        .flat_map(|block| std::fs::read_dir(block.unwrap().path()).unwrap())
        .map(|file| file.unwrap().path())
        .collect();
    files.sort();
    files
}

/// Damages every step of the feed of `server` after the first `kept`, and gives the name of the
/// object of the first one.
fn damage_after(folder: &Path, server: &Running, kept: usize) -> String {
    let files = feed_files(folder, server);
    assert!(files.len() > kept, "a step after {kept}");
    for file in &files[kept..] {
        std::fs::write(file, b"{\"damaged\":true}").unwrap();
    }
    files[kept]
        .strip_prefix(folder.join("store"))
        .unwrap()
        .to_str()
        .unwrap()
        .replace('\\', "/")
}

/// Lets `rounds` rounds of `server` pass, 2 seconds each.
async fn rounds(server: &Running, rounds: usize) {
    for _ in 0..rounds {
        server.round().await;
    }
}

/// Two servers of the store in `folder`, both following the feeds, and the session cookie of an
/// administrator who signed in on the first.
async fn two_servers(folder: &Path) -> (Running, Running, String) {
    let (first, cookie) = {
        let folder = folder.to_owned();
        std::thread::spawn(move || server(&folder, ADMINISTRATORS, true))
            .join()
            .unwrap()
    };
    let (second, _) = {
        let folder = folder.to_owned();
        std::thread::spawn(move || server(&folder, ADMINISTRATORS, false))
            .join()
            .unwrap()
    };
    // The second server draws other identifiers than the first.
    second.clock.advance(Duration::from_mins(5));
    first.clock.advance(Duration::from_mins(5));
    tokio::spawn(follow_feeds(first.shared, false));
    first.round().await;
    tokio::spawn(follow_feeds(second.shared, false));
    second.round().await;
    (first, second, cookie)
}

/// The answer of `server` to `GET target` of the person of `cookie`.
async fn answer(server: &Running, target: &str, cookie: &str) -> String {
    format!(
        "{:?}",
        server.door.handle(get(target, &asking(cookie))).await
    )
}

#[test]
fn sto_5_17_test_case_41_a_session_ended_in_a_damaged_step_is_refused_after_11_seconds() {
    let folder = folder("fail-closed-session");
    block_on(async {
        let (first, second, cookie) = two_servers(&folder).await;
        let opened = answer(&second, "/api/v1/folders", &cookie).await;
        assert!(opened.contains("outcome: Ok(Ok)"), "{opened}");

        let kept = feed_files(&folder, &first).len();
        let head = RequestHead {
            method: "POST".to_owned(),
            target: "/signout".to_owned(),
            headers: vec![("Cookie".to_owned(), cookie.clone().into_bytes())],
        };
        let ports = ServerPorts(first.shared);
        assert!(ports.end_session(&head).await.is_ok());
        let step = damage_after(&folder, &first, kept);

        rounds(&second, 5).await;
        second.clock.advance(Duration::from_secs(1));
        let refused = answer(&second, "/api/v1/folders", &cookie).await;
        assert!(refused.contains("CYX_SIGN_SESSION_ENDED"), "{refused}");
        let refused = answer(&second, "/api/v1/me", &cookie).await;
        assert!(refused.contains("CYX_SIGN_SESSION_ENDED"), "{refused}");
        let ports = ServerPorts(second.shared);
        let observed = ports.observed().await.unwrap();
        let named: Vec<_> = observed
            .damage
            .iter()
            .map(|found| (found.sequence.as_str(), found.finding.as_str()))
            .collect();
        assert_eq!(named, [(step.as_str(), "CYX_STO_CORRUPT")]);
        let behind = second
            .shared
            .library
            .following
            .behind(ceyx_clock_and_randomness::Clock::monotonic(&*second.clock));
        assert!(behind.is_ok(), "the server stays ready");
    });
}

#[test]
fn sto_5_17_the_folders_and_the_grants_come_from_storage_while_the_index_is_not_trusted() {
    let folder = folder("fail-closed-folders");
    block_on(async {
        let (first, second, cookie) = two_servers(&folder).await;
        let kept = feed_files(&folder, &first).len();
        let created = first.json(new_folder(&cookie, "Sales")).await;
        assert!(created.contains("\"name\":\"Sales\""), "{created}");
        damage_after(&folder, &first, kept);

        rounds(&second, 5).await;
        let listed = second.json(get("/api/v1/folders", &asking(&cookie))).await;
        assert!(!listed.contains("Sales"), "10 seconds: {listed}");
        second.clock.advance(Duration::from_secs(1));
        for target in ["/api/v1/folders", "/api/v1/admin/personal_folders"] {
            let listed = answer(&second, target, &cookie).await;
            assert!(listed.contains("outcome: Ok(Ok)"), "{target}: {listed}");
        }
        let listed = second.json(get("/api/v1/folders", &asking(&cookie))).await;
        assert!(listed.contains("\"name\":\"Sales\""), "{listed}");

        // Once the step reads again, the index is trusted again and holds what it missed.
        let steps = feed_files(&folder, &first);
        for file in &steps[kept..] {
            std::fs::remove_file(file).unwrap();
        }
        rounds(&second, 1).await;
        assert!(second.shared.not_followed().is_empty());
    });
}

#[test]
fn sto_5_17_a_health_check_waits_for_no_session() {
    let (server, _) = server(&folder("fail-closed-health"), ADMINISTRATORS, false);
    block_on(async {
        let _held = server.shared.memory.lock().await;
        let alive = answer(&server, "/healthz", "").await;
        assert!(alive.contains("outcome: Ok(Ok)"), "{alive}");
    });
}

#[test]
fn sto_5_17_what_was_read_for_an_earlier_feed_never_decides_for_a_later_one() {
    let folder = folder("fail-closed-earlier");
    block_on(async {
        let (first, second, cookie) = two_servers(&folder).await;
        let shared = second.shared;
        let held = feed_files(&folder, &first).len();
        first.json(new_folder(&cookie, "Sales")).await;
        damage_after(&folder, &first, held);
        rounds(&second, 5).await;
        second.clock.advance(Duration::from_secs(1));
        shared.read_access().await.unwrap();
        assert!(shared.stored_access().unwrap().is_some());

        for file in &feed_files(&folder, &first)[held..] {
            std::fs::remove_file(file).unwrap();
        }
        rounds(&second, 1).await;
        assert!(shared.stored_access().unwrap().is_none());

        // The request passes its reading while every feed is followed, and a feed passes its limit
        // before the request is decided.
        let next = folder
            .join("store/feeds")
            .join(first.shared.server.as_str());
        let next = next.join(format!("000000000/{:012}", held + 1));
        std::fs::write(next, b"{\"damaged\":true}").unwrap();
        rounds(&second, 5).await;
        shared.read_access().await.unwrap();
        second.clock.advance(Duration::from_secs(1));
        let refused = shared.stored_access().unwrap_err();
        assert_eq!(refused.code_text(), "CYX_STO_INDEX_BEHIND");
        shared.read_access().await.unwrap();
        assert!(shared.stored_access().unwrap().is_some());
    });
}
