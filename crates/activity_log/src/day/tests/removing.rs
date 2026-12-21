//! Removing whole days past their keeping time (CON-15.5, STO-8.5).

use std::time::Duration;

use ceyx_contracts::document::SafeInteger;
use ceyx_contracts::generated::{ActivityRecordAct, ActivityRecordActingKind};

use super::{NothingCondemned, OTHER_SERVER, key, steps_of};
use crate::chain::tests::{MemoryStore, Ports};
use crate::day::{KeepingTime, close_day, close_open_chains, expired_days, join_day};
use crate::record::tests::{act_of, recorder};
use crate::record::{Ended, RecordedAct};

#[tokio::test]
async fn con_15_5_sto_8_5_a_day_past_its_keeping_time_is_removed_whole_and_recorded() {
    let store = MemoryStore::default();
    let ports = Ports::new(1);
    let writer = recorder(&ports, &store);
    writer
        .ended(&act_of(RecordedAct::SignIn, None), Ended::Done)
        .await
        .unwrap();
    writer.close().await.unwrap();
    let closer = Ports::new(2);
    closer.to_july_1();
    let steps = steps_of(&closer, &store, OTHER_SERVER);
    let chains = close_open_chains(&steps, "2026-06-30").await.unwrap();
    join_day(&steps, "2026-06-30", &NothingCondemned)
        .await
        .unwrap();
    close_day(&steps, "2026-06-30", &chains, &key())
        .await
        .unwrap();
    let keeping = KeepingTime::new(30).unwrap();
    assert_eq!(
        expired_days(&store, &closer.clock, keeping).await.unwrap(),
        []
    );
    closer.clock.advance(Duration::from_hours(31 * 24));
    let expired = expired_days(&store, &closer.clock, keeping).await.unwrap();
    assert_eq!(expired.len(), 1);
    assert_eq!(expired[0].day, "2026-06-30");
    assert_eq!(expired[0].records, 3);
    assert!(
        expired[0]
            .names
            .iter()
            .all(|name| name.as_str().starts_with("activity/2026-06-30/"))
    );
    assert!(
        expired[0]
            .names
            .iter()
            .any(|name| name.as_str().contains("/joined/"))
    );
    let cleaner = recorder(&closer, &store);
    cleaner.records_removed(3).await.unwrap();
    let removed = crate::chain::tests::groups_of(&store, "2026-08-01")
        .await
        .concat();
    let removed = removed.last().unwrap();
    assert_eq!(removed.act, ActivityRecordAct::RecordsRemoved);
    assert_eq!(removed.count.map(SafeInteger::get), Some(3));
    assert_eq!(removed.actor.kind, ActivityRecordActingKind::System);
}

#[test]
fn con_15_5_the_keeping_time_is_never_under_30_days() {
    assert_eq!(KeepingTime::new(29), None);
    assert!(KeepingTime::new(30).is_some());
    assert!(KeepingTime::new(400).is_some());
}
