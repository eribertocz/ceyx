//! The other kinds cleaning removes (STO-9.10 items 2, 4 and 7): the activity past its
//! keeping (STO-8.5), the snapshots older than the last 3 with what they cover (STO-5.5), and
//! the steps of its own work older than 30 days.

use super::cleaning::turn;
use super::days::{empty_index, key, sign_in};
use super::{Server, settings};
use crate::cleaning::Cleaned;
use crate::{DayClosed, Snapshotted};

/// A condemn turn, then the delete turn a day later, and what it deleted.
async fn condemn_and_delete(server: &Server) -> usize {
    let Cleaned::Condemned(condemned) = turn(server, &[]).await else {
        panic!("no condemn turn");
    };
    server.advance_hours(25);
    let Cleaned::Deleted(deleted) = turn(server, &[]).await else {
        panic!("no delete turn");
    };
    assert_eq!(deleted, condemned);
    deleted
}

#[tokio::test]
async fn sto_5_5_the_snapshots_older_than_the_last_3_go_after_24_hours_with_the_feed_they_cover() {
    let server = Server::new().await;
    let turns = server.turns(settings());
    assert_eq!(
        turns
            .snapshots_turn(&empty_index(&server), 0)
            .await
            .unwrap(),
        Snapshotted::Written
    );
    server.clock.advance(std::time::Duration::from_mins(11));
    let feeds = server.store.names("feeds/");
    let feed_id = feeds[0].split('/').nth(1).unwrap().to_owned();
    let mut content = empty_index(&server);
    content.positions.feeds[0].server = ceyx_contracts::generated::Uuid::parse(&feed_id).unwrap();
    content.positions.feeds[0].number = 4;
    for _ in 0..4 {
        assert_eq!(
            turns.snapshots_turn(&content, 0).await.unwrap(),
            Snapshotted::Written
        );
        server.clock.advance(std::time::Duration::from_mins(11));
    }
    let feed = format!("feeds/{feed_id}/");
    let steps_before = server.store.names(&feed).len();
    server.advance_hours(25);
    assert!(condemn_and_delete(&server).await >= 2);
    assert_eq!(server.store.names("work/snapshots/").len(), 3);
    assert!(server.store.names(&feed).len() < steps_before);
}

#[tokio::test]
async fn sto_8_5_sto_9_10_a_day_past_its_keeping_and_old_work_steps_go() {
    let server = Server::new().await;
    sign_in(&server, "ana").await;
    assert_eq!(turn(&server, &[]).await, Cleaned::Condemned(0));
    server.advance_hours(16);
    let turns = server.turns(settings());
    assert!(matches!(
        turns.day_close_turn(&key()).await.unwrap(),
        DayClosed::Closed(_)
    ));
    assert!(!server.store.names("activity/2026-12-18/").is_empty());
    server.advance_hours(401 * 24);
    assert_eq!(turn(&server, &[]).await, Cleaned::Deleted(0));
    assert!(condemn_and_delete(&server).await >= 1);
    assert!(server.store.names("activity/2026-12-18/").is_empty());
    let first = "work/cleaning/000000000/000000000001".to_owned();
    assert!(!server.store.names("work/cleaning/").contains(&first));
}
