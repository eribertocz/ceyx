//! Each step of a session after the first is followed by a notice (STO-7.1, STO-5.11).

use super::{KEY, Ports, keys, session, session_sequence, state};
use crate::feed::{FeedRecord, FeedWriter, Notice, Version, read_feed_step};
use crate::sequence::tests::fake_store::FakeStore;
use crate::sequence::{SequenceName, StepNumber, StepRead, WriteOutcome, end_of, read_step};
use crate::session::write_session_step;

/// The records of the feed `feed` of `store`, in order.
async fn records(store: &FakeStore, feed: &SequenceName) -> Vec<FeedRecord> {
    let mut records = Vec::new();
    let mut number = StepNumber::FIRST;
    while let StepRead::Found(step) = read_step(store, feed, number).await.unwrap() {
        records.extend(read_feed_step(&step).unwrap());
        number = number.next().unwrap();
    }
    records
}

#[tokio::test]
async fn sto_7_1_each_session_step_after_the_first_is_followed_by_a_notice() {
    let store = FakeStore::default();
    let keys = keys(&[KEY]);
    let ports = Ports::new(1);
    let version = Version::parse("0.2.0").unwrap();
    let mut feed = FeedWriter::start(&store, &ports.clock, &ports.randomness, version)
        .await
        .unwrap();
    let feed_name = SequenceName::new(&format!("feeds/{}", feed.identity().as_str())).unwrap();
    let steps = ports.steps(&store, &keys);
    let first = write_session_step(&steps, &mut feed, &session(), None, state("signed in"))
        .await
        .unwrap();
    assert_eq!(first.notice, None);
    let Ok(WriteOutcome::Written(step)) = first.outcome else {
        panic!("not written");
    };
    assert_eq!(end_of(&store, &feed_name).await.unwrap(), None);
    let second = write_session_step(&steps, &mut feed, &session(), Some(&step), state("used"))
        .await
        .unwrap();
    assert!(matches!(second.outcome, Ok(WriteOutcome::Written(_))));
    assert_eq!(second.notice.unwrap().written, 1);
    assert_eq!(
        records(&store, &feed_name).await,
        [FeedRecord::Notice(Notice::SessionStep {
            sequence: session_sequence(),
            number: StepNumber::new(2).unwrap(),
        })]
    );
    let taken = write_session_step(&steps, &mut feed, &session(), Some(&step), state("late"))
        .await
        .unwrap();
    assert!(matches!(taken.outcome, Ok(WriteOutcome::Taken(_))));
    assert_eq!(taken.notice, None);
}
