//! Writing and reading a snapshot (STO-5.5, CON-54, CON-55, ENG-4.1).

use ceyx_contracts::document::Node;
use ceyx_contracts::generated::Uuid;

use super::super::{
    Bucket, FeedPosition, Positions, SnapshotTaken, read_snapshot_content, take_snapshot,
};
use super::{SESSION, content_of, indexed, names_of, place, positions};
use crate::library::StoredBody;
use crate::library::tests::{NoneCondemned, name};

#[test]
fn con_55_1_the_bucket_of_a_sequence_is_the_first_three_digits_of_its_sha_256() {
    assert_eq!(Bucket::of(&name("entries/d_sales_overview")).get(), 0xfa3);
    assert_eq!(Bucket::of(&name(SESSION)).get(), 0xb2c);
    assert_eq!(Bucket::of(&name("folders")).get(), 0x63b);
    assert!(Bucket::new(4_095).is_some());
    assert!(Bucket::new(4_096).is_none());
}

#[tokio::test]
async fn con_54_2_con_55_2_a_snapshot_reads_back_with_its_lists_in_their_order() {
    let (store, index) = indexed().await;
    let content = content_of(&index, positions());

    let SnapshotTaken::Written(written) = take_snapshot(&store, &NoneCondemned, &content)
        .await
        .unwrap()
    else {
        panic!("the snapshot is taken");
    };
    let read = read_snapshot_content(&store, &written).await.unwrap();

    assert_eq!(read.positions.registry, 4);
    let servers: Vec<&str> = read
        .positions
        .feeds
        .iter()
        .map(|feed| feed.server.as_str())
        .collect();
    assert_eq!(
        servers,
        [
            "01938f2a-0000-7000-8000-000000000001",
            "01938f2a-0000-7000-8000-000000000002"
        ]
    );
    assert_eq!(read.positions.feeds[0].number, 412);
    assert_eq!(
        read.positions.unsettled,
        [
            place("entries/d_a", 4),
            place("entries/d_sales_overview", 3)
        ]
    );
    assert_eq!(names_of(&read), names_of(&content));
    let session = read
        .sequences
        .iter()
        .find(|sequence| sequence.sequence == name(SESSION))
        .unwrap();
    assert_eq!((session.number.get(), session.body.is_none()), (2, true));
    let entry = read
        .sequences
        .iter()
        .find(|sequence| sequence.sequence == name("entries/d_a"))
        .unwrap();
    assert_eq!(entry.number.get(), 2);
    assert_eq!(entry.body.as_ref().unwrap().contract, "ceyx.entry_state");
}

#[tokio::test]
async fn con_54_1_a_snapshot_of_an_index_that_has_not_changed_names_the_same_parts() {
    let (store, index) = indexed().await;
    let mut later = positions();
    later.registry = 5;

    let first = take_snapshot(&store, &NoneCondemned, &content_of(&index, positions()))
        .await
        .unwrap();
    let objects = store.count("content/");
    let second = take_snapshot(&store, &NoneCondemned, &content_of(&index, later))
        .await
        .unwrap();

    assert_ne!(first, second);
    assert_eq!(store.count("content/"), objects + 1);
}

#[tokio::test]
async fn eng_4_1_the_same_index_gives_a_snapshot_of_the_same_bytes() {
    let (store, index) = indexed().await;
    let (other_store, other_index) = indexed().await;

    let taken = take_snapshot(&store, &NoneCondemned, &content_of(&index, positions()))
        .await
        .unwrap();
    let again = take_snapshot(
        &other_store,
        &NoneCondemned,
        &content_of(&other_index, positions()),
    )
    .await
    .unwrap();

    let SnapshotTaken::Written(name) = taken else {
        panic!("the snapshot is taken");
    };
    assert_eq!(taken, again);
    let digest: String = super::digits_of(&name);
    assert_eq!(digest, SNAPSHOT_DIGEST);
}

/// The SHA-256 of the snapshot of the tests, the same on every platform (ENG-4.1).
const SNAPSHOT_DIGEST: &str = "43c14bddcb38d6995c9a6fc507c56b9e43465224943cd57d2fa793aee958bee9";

#[tokio::test]
async fn con_54_4_con_54_5_a_snapshot_that_would_pass_a_limit_is_not_taken() {
    let (store, index) = indexed().await;
    let feeds = (0..1_001_u32)
        .map(|number| FeedPosition {
            server: Uuid::parse(&format!("01938f2a-0000-7000-8000-{number:012}")).unwrap(),
            number: 1,
        })
        .collect();
    let too_many_feeds = Positions {
        feeds,
        ..positions()
    };
    let too_many_unsettled = Positions {
        unsettled: (1..=10_001)
            .map(|number| place("entries/d_a", number))
            .collect(),
        ..positions()
    };

    for positions in [too_many_feeds, too_many_unsettled] {
        let taken = take_snapshot(&store, &NoneCondemned, &content_of(&index, positions))
            .await
            .unwrap();
        assert_eq!(taken, SnapshotTaken::NotTaken);
    }
    assert_eq!(store.count("content/"), 1);
}

#[tokio::test]
async fn con_55_4_a_part_that_would_pass_its_depth_is_not_taken() {
    let (store, index) = indexed().await;
    let mut content = content_of(&index, positions());
    let mut deep = Node::Text("deep".to_owned());
    for _ in 0..14 {
        deep = Node::Object(vec![("inside".to_owned(), deep)]);
    }
    let held = content
        .sequences
        .iter_mut()
        .find_map(|sequence| sequence.body.as_mut())
        .unwrap();
    let mut body = held.step_body().unwrap();
    let Node::Object(fields) = &mut body.as_read else {
        panic!("a body is an object");
    };
    fields.push(("deep".to_owned(), deep));
    *held = StoredBody::other(body);

    let taken = take_snapshot(&store, &NoneCondemned, &content)
        .await
        .unwrap();

    assert_eq!(taken, SnapshotTaken::NotTaken);
}

#[tokio::test]
async fn con_55_3_a_snapshot_never_holds_a_sequence_twice_or_a_body_against_its_sealing() {
    let (store, index) = indexed().await;
    let mut twice = content_of(&index, positions());
    twice.sequences.push(twice.sequences[0].clone());
    let mut sealed = content_of(&index, positions());
    for sequence in &mut sealed.sequences {
        sequence.body = None;
    }
    let mut far = positions();
    far.registry = 1_000_000_000_000;

    for content in [twice, sealed, content_of(&index, far)] {
        let failure = take_snapshot(&store, &NoneCondemned, &content)
            .await
            .unwrap_err();
        assert!(crate::library::tests::has_code(&failure, "CYX_INTERNAL"));
    }
}
