//! The records of the writes that failed, kept within a bound (STO-5.14, STO-5.9, STO-5.10).

use super::{Ports, TestStore, announcement, feed_of, large_alive, records_of, sequence, start};
use crate::feed::unwritten::{MOST_KEPT, Unwritten};
use crate::feed::{FeedRecord, Notice};

/// The notice of step `step` of the session `session`.
fn session_step(session: usize, step: u64) -> FeedRecord {
    FeedRecord::Notice(Notice::SessionStep {
        sequence: sequence(&format!("sessions/{session:064}")),
        number: super::number(step),
    })
}

/// A presence of the session `digit` in one draft at the second `second`.
fn presence(digit: char, second: u32) -> FeedRecord {
    FeedRecord::Notice(Notice::Presence {
        draft: sequence("drafts/d_sales"),
        session: super::identity(digit),
        at: ceyx_contracts::generated::Instant::parse(&format!("2026-06-30T09:15:{second:02}Z"))
            .unwrap(),
    })
}

/// The notices of step `step` of a draft and of a work.
fn draft_and_work(step: u64) -> [FeedRecord; 2] {
    let number = super::number(step);
    [
        FeedRecord::Notice(Notice::DraftStep {
            sequence: sequence("drafts/d_sales"),
            number,
        }),
        FeedRecord::Notice(Notice::WorkStep {
            sequence: sequence("work/snapshots"),
            number,
        }),
    ]
}

#[test]
fn sto_5_14_only_the_last_notice_of_each_thing_is_kept_and_no_sign_of_life() {
    let mut kept = Unwritten::default();
    kept.keep(vec![session_step(1, 2), session_step(2, 2), large_alive()]);
    kept.keep(vec![presence('4', 1), presence('5', 1), announcement(1)]);
    kept.keep(draft_and_work(4).to_vec());
    let last = [
        session_step(1, 3),
        presence('4', 2),
        announcement(1),
        announcement(2),
    ];
    kept.keep(last.to_vec());
    kept.keep(draft_and_work(5).to_vec());
    let expected = [
        vec![session_step(2, 2), presence('5', 1)],
        last.to_vec(),
        draft_and_work(5).to_vec(),
    ]
    .concat();
    assert_eq!(kept.records(), expected);
}

#[test]
fn sto_5_10_over_the_bound_the_notices_of_sessions_go_last() {
    let mut kept = Unwritten::default();
    kept.keep(vec![session_step(0, 2), announcement(1)]);
    let sessions: Vec<_> = (1..MOST_KEPT)
        .map(|session| session_step(session, 2))
        .collect();
    kept.keep(sessions);
    assert_eq!(kept.records().len(), MOST_KEPT);
    assert_eq!(kept.records()[0], session_step(0, 2));
    assert!(!kept.records().contains(&announcement(1)));
    kept.keep(vec![session_step(MOST_KEPT, 2)]);
    assert_eq!(kept.records().len(), MOST_KEPT);
    assert_eq!(kept.records()[0], session_step(1, 2));
}

#[tokio::test]
async fn sto_5_14_the_records_of_several_failed_writes_go_together_in_one_step() {
    let store = TestStore::default();
    let ports = Ports::new(1);
    let mut writer = start(&store, &ports).await;
    store.cut_feeds(true);
    for session in 1..=3 {
        let failed = writer.write(vec![session_step(session, 2)]).await;
        assert!(failed.failure.is_some());
    }
    store.cut_feeds(false);
    assert_eq!(writer.write(vec![large_alive()]).await.failure, None);
    let ended: Vec<_> = (1..=3).map(|session| session_step(session, 2)).collect();
    assert_eq!(
        records_of(&store.inner, &feed_of(writer.identity())).await,
        [ended, vec![large_alive()]]
    );
}

#[tokio::test]
async fn sto_7_8_leaving_writes_the_records_of_a_failed_write_first() {
    let store = TestStore::default();
    let ports = Ports::new(2);
    let mut writer = start(&store, &ports).await;
    let feed = feed_of(writer.identity());
    store.cut_feeds(true);
    writer.write(vec![session_step(1, 2)]).await;
    store.cut_feeds(false);
    writer.leave().await.unwrap();
    assert_eq!(
        records_of(&store.inner, &feed).await,
        [vec![session_step(1, 2)], vec![FeedRecord::Leaving]]
    );
}
