//! Writing records in groups (STO-5.14, STO-3.9).

use ceyx_contracts::document::canonical_bytes;
use ceyx_contracts::error::Failure;

use super::{
    Ports, TestStore, announcement, announcements, assert_identifiers_only, body_bytes, code,
    feed_of, large_alive, records_of, start, steps_of,
};
use ceyx_contracts::generated::StepKind;

use crate::feed::record::record_entry;
use crate::feed::{FeedRecord, read_feed_step};
use crate::store::unavailable;

/// The most canonical bytes of the body of one feed object (STO-5.14).
const MOST_BODY_BYTES: usize = 1_048_576;

#[tokio::test]
async fn sto_5_14_100_announcements_in_one_write_are_one_step() {
    let store = TestStore::default();
    let ports = Ports::new(1);
    let mut writer = start(&store, &ports).await;
    let report = writer.write(announcements(100)).await;
    assert_eq!(
        (report.written, report.identity_changed, report.failure),
        (100, false, None)
    );
    let feed = records_of(&store.inner, &feed_of(writer.identity())).await;
    assert_eq!(feed, [announcements(100)]);
    assert_identifiers_only(&store.inner).await;
}

#[tokio::test]
async fn sto_5_14_2_500_records_are_steps_of_1_000_1_000_and_500() {
    let store = TestStore::default();
    let ports = Ports::new(2);
    let mut writer = start(&store, &ports).await;
    let report = writer.write(announcements(2_500)).await;
    assert_eq!((report.written, report.failure), (2_500, None));
    let feed = records_of(&store.inner, &feed_of(writer.identity())).await;
    let sizes: Vec<usize> = feed.iter().map(Vec::len).collect();
    assert_eq!(sizes, [1_000, 1_000, 500]);
    assert_eq!(feed.concat(), announcements(2_500));
    assert_identifiers_only(&store.inner).await;
}

#[tokio::test]
async fn sto_5_14_a_new_step_begins_at_the_record_that_would_pass_1_mib() {
    let store = TestStore::default();
    let ports = Ports::new(3);
    let mut writer = start(&store, &ports).await;
    let records = vec![large_alive(); 1_000];
    let report = writer.write(records.clone()).await;
    assert_eq!((report.written, report.failure), (1_000, None));
    let steps = steps_of(&store.inner, &feed_of(writer.identity())).await;
    assert!(steps.len() > 1);
    let record_bytes = canonical_bytes(&record_entry(&large_alive()).unwrap().as_read).len();
    for (index, step) in steps.iter().enumerate() {
        let size = body_bytes(step).len();
        assert!(size <= MOST_BODY_BYTES, "step {index} is {size} bytes");
        if index + 1 < steps.len() {
            assert!(
                size + 1 + record_bytes > MOST_BODY_BYTES,
                "step {index} could take more"
            );
        }
    }
    let feed = records_of(&store.inner, &feed_of(writer.identity())).await;
    assert_eq!(feed.concat(), records);
    assert_identifiers_only(&store.inner).await;
}

#[tokio::test]
async fn sto_5_14_a_failing_step_ends_the_write_and_the_next_writes_its_records_first() {
    let store = TestStore::failing_feed_create(2, false);
    let ports = Ports::new(4);
    let mut writer = start(&store, &ports).await;
    let report = writer.write(announcements(1_500)).await;
    assert_eq!(report.written, 1_000);
    assert_eq!(code(&report.failure.unwrap()), code(&unavailable()));
    let next = writer.write(vec![announcement(7)]).await;
    assert_eq!((next.written, next.failure), (1, None));
    let feed = records_of(&store.inner, &feed_of(writer.identity())).await;
    let sizes: Vec<usize> = feed.iter().map(Vec::len).collect();
    assert_eq!(sizes, [1_000, 500, 1]);
    assert_eq!(feed.concat()[..1_500], announcements(1_500));
    assert_identifiers_only(&store.inner).await;
}

#[tokio::test]
async fn sto_3_9_after_a_failing_step_that_was_stored_the_next_write_follows_it() {
    let store = TestStore::failing_feed_create(2, true);
    let ports = Ports::new(5);
    let mut writer = start(&store, &ports).await;
    let report = writer.write(announcements(1_500)).await;
    assert_eq!(report.written, 1_000);
    assert_eq!(code(&report.failure.unwrap()), code(&unavailable()));
    let next = writer.write(vec![announcement(7)]).await;
    assert_eq!((next.written, next.failure), (1, None));
    let feed = records_of(&store.inner, &feed_of(writer.identity())).await;
    let sizes: Vec<usize> = feed.iter().map(Vec::len).collect();
    assert_eq!(sizes, [1_000, 500, 1]);
}

#[tokio::test]
async fn sto_5_10_the_records_of_a_failed_write_make_a_sign_of_life_due_and_go_with_it() {
    let store = TestStore::failing_feed_create(2, false);
    let ports = Ports::new(8);
    let mut writer = start(&store, &ports).await;
    writer.write(vec![large_alive()]).await;
    assert!(!writer.sign_of_life_due());
    assert!(writer.write(vec![announcement(7)]).await.failure.is_some());
    assert!(writer.sign_of_life_due());
    let next = writer.write(vec![large_alive()]).await;
    assert_eq!((next.written, next.failure), (1, None));
    assert!(!writer.sign_of_life_due());
    assert_eq!(
        records_of(&store.inner, &feed_of(writer.identity())).await,
        [
            vec![large_alive()],
            vec![announcement(7)],
            vec![large_alive()]
        ]
    );
}

#[tokio::test]
async fn sto_7_8_a_write_with_leaving_or_closed_is_internal_and_writes_nothing() {
    let store = TestStore::default();
    let ports = Ports::new(6);
    let mut writer = start(&store, &ports).await;
    for end in [FeedRecord::Leaving, FeedRecord::Closed] {
        let report = writer.write(vec![announcement(1), end]).await;
        assert_eq!(report.written, 0);
        assert_eq!(code(&report.failure.unwrap()), code(&Failure::internal()));
    }
    assert!(
        steps_of(&store.inner, &feed_of(writer.identity()))
            .await
            .is_empty()
    );
}

#[tokio::test]
async fn con_39_1_each_feed_step_is_one_feed_records_body_of_at_most_1_000_records_and_1_mib_in_order()
 {
    let store = TestStore::default();
    let ports = Ports::new(7);
    let mut writer = start(&store, &ports).await;
    let mut records = announcements(1_200);
    records.extend(vec![large_alive(); 400]);
    records.extend(announcements(300));
    let report = writer.write(records.clone()).await;
    assert_eq!((report.written, report.failure), (1_900, None));
    let steps = steps_of(&store.inner, &feed_of(writer.identity())).await;
    let mut read = Vec::new();
    for step in &steps {
        assert_eq!(step.document().kind, StepKind::Change);
        let body = step.document().body.as_ref().unwrap();
        assert_eq!(body.contract, "ceyx.feed_records");
        assert!(body_bytes(step).len() <= MOST_BODY_BYTES);
        let held = read_feed_step(step).unwrap();
        assert!((1..=1_000).contains(&held.len()));
        read.extend(held);
    }
    assert_eq!(read, records);
}
