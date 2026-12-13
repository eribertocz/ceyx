//! When a sign of life is due (STO-7.5).

use std::time::Duration;

use super::{Ports, TestStore, announcement, large_alive, start};

#[tokio::test]
async fn sto_7_5_a_sign_of_life_is_due_at_start_and_30_seconds_after_the_last_one_written() {
    let store = TestStore::default();
    let ports = Ports::new(1);
    let mut writer = start(&store, &ports).await;
    assert!(writer.sign_of_life_due());
    let report = writer.write(vec![large_alive()]).await;
    assert_eq!(report.failure, None);
    assert!(!writer.sign_of_life_due());
    ports.clock.advance(Duration::from_secs(29));
    assert!(!writer.sign_of_life_due());
    ports.clock.advance(Duration::from_secs(1));
    assert!(writer.sign_of_life_due());
}

#[tokio::test]
async fn sto_7_5_records_without_a_sign_of_life_leave_it_due() {
    let store = TestStore::default();
    let ports = Ports::new(1);
    let mut writer = start(&store, &ports).await;
    writer.write(vec![large_alive()]).await;
    ports.clock.advance(Duration::from_secs(30));
    let report = writer.write(vec![announcement(1)]).await;
    assert_eq!(report.failure, None);
    assert!(writer.sign_of_life_due());
}

#[tokio::test]
async fn sto_7_5_a_sign_of_life_whose_write_failed_is_still_due() {
    let store = TestStore::failing_feed_create(1, false);
    let ports = Ports::new(1);
    let mut writer = start(&store, &ports).await;
    let report = writer.write(vec![large_alive()]).await;
    assert_eq!(report.written, 0);
    assert!(writer.sign_of_life_due());
}
