//! `version_published` (CON-14.14): to who may view the dashboard, once in a second, with the last
//! version.

use std::collections::BTreeMap;
use std::time::Duration;

use ceyx_contracts::generated::Identity;
use ceyx_index::follow::FeedSink;
use ceyx_roles::Role;
use tokio::sync::mpsc::UnboundedReceiver;

use super::library::{Acts, Views, done_record, folder, streaming};
use super::{Setup, event_of, settle};
use crate::{LibraryAct, PublishedVersion};

/// The version whose digest is all `digit`.
fn version(digit: char) -> Identity {
    Identity::parse(&format!("sha256:{}", digit.to_string().repeat(64))).unwrap()
}

/// The act that publishes the version of `digit` of the dashboard `dashboard` of `f_a`.
fn publishes(dashboard: &str, digit: char) -> LibraryAct {
    LibraryAct {
        folders: Vec::new(),
        grants_changed: false,
        published: Some(PublishedVersion {
            dashboard: folder(dashboard),
            folder: folder("f_a"),
            version: version(digit),
        }),
    }
}

/// The views of a folder `f_a` that the group `sales` may view.
fn views() -> Views {
    Views {
        viewers: BTreeMap::from([("f_a".to_owned(), vec!["sales"])]),
        changed: Vec::new(),
    }
}

/// The dashboard and the version of each event received, until quiet.
async fn told(received: &mut UnboundedReceiver<Vec<u8>>) -> Vec<(String, String)> {
    settle().await;
    let mut told = Vec::new();
    while let Ok(message) = received.try_recv() {
        let (document, _, name) = event_of(&message);
        assert_eq!(name, "version_published");
        let published = document.published.unwrap();
        let dashboard = published.dashboard.as_str().to_owned();
        told.push((dashboard, published.version.as_str().to_owned()));
    }
    told
}

#[tokio::test]
async fn con_14_14_con_14_3_case_37_two_versions_in_a_second_are_one_event_with_the_last() {
    let setup = Setup::new();
    let streams = setup.streams();
    let (_reader, mut reader) = streaming(&setup, &streams, 71, Role::Reader, &["sales"]).await;
    let (_other, mut other) = streaming(&setup, &streams, 72, Role::Reader, &["other"]).await;
    let views = views();
    streams
        .library_acted(&publishes("d_a", '1'), &views)
        .unwrap();
    settle().await;
    setup.clock.advance(Duration::from_millis(600));
    streams
        .library_acted(&publishes("d_a", '2'), &views)
        .unwrap();
    streams
        .library_acted(&publishes("d_b", '3'), &views)
        .unwrap();
    assert_eq!(told(&mut reader).await, []);
    setup.clock.advance(Duration::from_millis(400));
    let last = |dashboard: &str, digit| (dashboard.to_owned(), version(digit).as_str().to_owned());
    assert_eq!(told(&mut reader).await, [last("d_a", '2')]);
    setup.clock.advance(Duration::from_millis(600));
    assert_eq!(told(&mut reader).await, [last("d_b", '3')]);
    // A later one is told in its own second.
    streams
        .library_acted(&publishes("d_a", '4'), &views)
        .unwrap();
    settle().await;
    setup.clock.advance(Duration::from_secs(1));
    assert_eq!(told(&mut reader).await, [last("d_a", '4')]);
    // CON-14.3: who may not view the dashboard is told nothing.
    assert_eq!(told(&mut other).await, []);
}

#[tokio::test]
async fn con_14_4_case_13_a_version_published_on_server_1_reaches_a_reader_on_server_2() {
    let setup = Setup::new();
    let server_two = setup.streams();
    let (_reader, mut received) =
        streaming(&setup, &server_two, 73, Role::Reader, &["sales"]).await;
    let (feed, place, record) = done_record();
    server_two.record(&feed, &place, &[record]);
    let acts = Acts(publishes("d_a", '1'), views());
    server_two.read_noted_acts(&acts).await.unwrap();
    settle().await;
    setup.clock.advance(Duration::from_secs(1));
    assert_eq!(told(&mut received).await.len(), 1);
}
