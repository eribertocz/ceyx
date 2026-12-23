//! A feed closed by another server, after a step taken or after a write that failed, and leaving
//! (STO-5.9, STO-7.8, storage test case 29).

use super::{
    Ports, TestStore, announcement, announcements, assert_identifiers_only, body_of, code, feed_of,
    put_first, records_of, sequence, start, steps_of,
};
use crate::feed::{FeedRecord, read_feed_step, read_registry_step};
use crate::store::corrupt;

#[tokio::test]
async fn sto_5_9_a_closed_feed_takes_a_new_identity_registers_and_writes_to_the_new_feed() {
    let store = TestStore::default();
    let ports = Ports::new(1);
    let mut writer = start(&store, &ports).await;
    let old = writer.identity().clone();
    put_first(&store.inner, &feed_of(&old), body_of(&[FeedRecord::Closed])).await;
    let report = writer.write(announcements(3)).await;
    assert_eq!(
        (report.written, report.identity_changed, report.failure),
        (3, true, None)
    );
    let new = writer.identity().clone();
    assert_ne!(new, old);
    let registry = steps_of(&store.inner, &sequence("registry")).await;
    let registered: Vec<_> = registry
        .iter()
        .map(|step| read_registry_step(step).unwrap())
        .collect();
    assert_eq!(registered, [old.clone(), new.clone()]);
    assert_eq!(
        records_of(&store.inner, &feed_of(&new)).await,
        [announcements(3)]
    );
    assert_eq!(
        records_of(&store.inner, &feed_of(&old)).await,
        [vec![FeedRecord::Closed]]
    );
    assert_identifiers_only(&store.inner).await;
}

#[tokio::test]
async fn sto_5_9_records_written_before_the_closing_count_with_those_of_the_new_feed() {
    let store = TestStore::default();
    let ports = Ports::new(2);
    let mut writer = start(&store, &ports).await;
    writer.write(announcements(2)).await;
    let old = writer.identity().clone();
    let last = steps_of(&store.inner, &feed_of(&old)).await.pop();
    let closer = Ports::new(91);
    closer
        .other(&store.inner, super::OTHER_SERVER)
        .write(
            &feed_of(&old),
            last.as_ref(),
            super::change(body_of(&[FeedRecord::Closed])),
        )
        .await
        .unwrap();
    let report = writer.write(announcements(1_200)).await;
    assert_eq!(
        (report.written, report.identity_changed, report.failure),
        (1_200, true, None)
    );
    let sizes: Vec<usize> = records_of(&store.inner, &feed_of(writer.identity()))
        .await
        .iter()
        .map(Vec::len)
        .collect();
    assert_eq!(sizes, [1_000, 200]);
}

#[tokio::test]
async fn sto_5_9_a_taken_step_holding_an_announcement_is_corrupt() {
    let store = TestStore::default();
    let ports = Ports::new(3);
    let mut writer = start(&store, &ports).await;
    let feed = feed_of(writer.identity());
    put_first(&store.inner, &feed, body_of(&[announcement(1)])).await;
    let report = writer.write(announcements(3)).await;
    assert_eq!((report.written, report.identity_changed), (0, false));
    assert_eq!(code(&report.failure.unwrap()), code(&corrupt()));
}

#[tokio::test]
async fn sto_5_9_a_taken_step_holding_closed_and_more_is_corrupt() {
    let store = TestStore::default();
    let ports = Ports::new(4);
    let mut writer = start(&store, &ports).await;
    let feed = feed_of(writer.identity());
    put_first(
        &store.inner,
        &feed,
        body_of(&[FeedRecord::Closed, FeedRecord::Closed]),
    )
    .await;
    let report = writer.write(announcements(1)).await;
    assert_eq!(code(&report.failure.unwrap()), code(&corrupt()));
}

#[tokio::test]
async fn sto_7_8_leave_writes_a_last_step_holding_only_leaving() {
    let store = TestStore::default();
    let ports = Ports::new(5);
    let mut writer = start(&store, &ports).await;
    writer.write(announcements(4)).await;
    let feed = feed_of(writer.identity());
    writer.leave().await.unwrap();
    let steps = steps_of(&store.inner, &feed).await;
    assert_eq!(steps.len(), 2);
    assert_eq!(read_feed_step(&steps[1]).unwrap(), [FeedRecord::Leaving]);
    assert_identifiers_only(&store.inner).await;
}

#[tokio::test]
async fn sto_7_8_leaving_a_feed_another_server_closed_writes_nothing_more() {
    let store = TestStore::default();
    let ports = Ports::new(6);
    let writer = start(&store, &ports).await;
    let feed = feed_of(writer.identity());
    put_first(&store.inner, &feed, body_of(&[FeedRecord::Closed])).await;
    let names = store.inner.names();
    writer.leave().await.unwrap();
    assert_eq!(store.inner.names(), names);
    assert_eq!(
        records_of(&store.inner, &feed).await,
        [vec![FeedRecord::Closed]]
    );
}

/// Closes the feed `feed` after its last step, from another server (STO-5.9).
async fn close(store: &TestStore, feed: &crate::sequence::SequenceName) {
    let last = steps_of(&store.inner, feed).await.pop();
    Ports::new(91)
        .other(&store.inner, super::OTHER_SERVER)
        .write(
            feed,
            last.as_ref(),
            super::change(body_of(&[FeedRecord::Closed])),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn sto_5_9_a_feed_closed_after_a_write_that_failed_gets_no_step_more() {
    let store = TestStore::failing_feed_create(3, false);
    let ports = Ports::new(7);
    let mut writer = start(&store, &ports).await;
    writer.write(announcements(2)).await;
    let old = feed_of(writer.identity());
    writer.write(vec![super::large_alive()]).await;
    let failed = writer.write(vec![announcement(3)]).await;
    assert_eq!(code(&failed.failure.unwrap()), "CYX_STO_UNAVAILABLE");
    close(&store, &old).await;
    let report = writer.write(vec![announcement(4)]).await;
    assert_eq!(
        (report.written, report.identity_changed, report.failure),
        (1, true, None)
    );
    assert_eq!(
        records_of(&store.inner, &old).await,
        [
            announcements(2),
            vec![super::large_alive()],
            vec![FeedRecord::Closed]
        ]
    );
    assert!(writer.sign_of_life_due());
    let new = feed_of(writer.identity());
    assert_ne!(new, old);
    assert_eq!(
        records_of(&store.inner, &new).await.concat(),
        [announcement(3), announcement(4)]
    );
    let registry = steps_of(&store.inner, &sequence("registry")).await;
    assert_eq!(
        &read_registry_step(registry.last().unwrap()).unwrap(),
        writer.identity()
    );
    assert_identifiers_only(&store.inner).await;
}

#[tokio::test]
async fn sto_5_9_a_failed_write_whose_step_is_in_the_closed_feed_is_not_written_again() {
    let store = TestStore::failing_feed_create(1, true);
    let ports = Ports::new(8);
    let mut writer = start(&store, &ports).await;
    let old = feed_of(writer.identity());
    let failed = writer.write(vec![announcement(1)]).await;
    assert_eq!(failed.written, 0);
    close(&store, &old).await;
    let report = writer.write(vec![announcement(2)]).await;
    assert_eq!((report.written, report.identity_changed), (1, true));
    assert_eq!(
        records_of(&store.inner, &old).await,
        [vec![announcement(1)], vec![FeedRecord::Closed]]
    );
    assert_eq!(
        records_of(&store.inner, &feed_of(writer.identity())).await,
        [vec![announcement(2)]]
    );
}

#[tokio::test]
async fn sto_5_9_sto_7_8_leaving_after_a_failed_write_adds_nothing_to_a_closed_feed() {
    let store = TestStore::failing_feed_create(1, false);
    let ports = Ports::new(9);
    let mut writer = start(&store, &ports).await;
    let feed = feed_of(writer.identity());
    assert!(writer.write(vec![announcement(1)]).await.failure.is_some());
    close(&store, &feed).await;
    let names = store.inner.names();
    writer.leave().await.unwrap();
    assert_eq!(store.inner.names(), names);
}
