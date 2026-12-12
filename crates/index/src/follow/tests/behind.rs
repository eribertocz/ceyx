//! Failing closed when the last complete round is too old (STO-5.10, STO-4.16, storage test
//! case 28).

use super::{MemoryStore, Ports, RecordingSink, alive, code, write};

#[tokio::test]
async fn sto_5_10_the_index_is_behind_before_a_round_and_11_seconds_after_the_last_complete_one() {
    let store = MemoryStore::default();
    let ports = Ports::new();
    let mut writer = ports.server(&store, 0).await;
    write(&mut writer, vec![alive("0.1.0")]).await;
    let sink = RecordingSink::default();
    let mut follower = ports.follower(&store);
    let behind = follower.behind().unwrap_err();
    assert_eq!(code(&behind), ("CYX_STO_INDEX_BEHIND", Some(2)));
    follower.round(&sink).await.unwrap();
    assert_eq!(follower.behind(), Ok(()));
    store.fail(true);
    for _ in 0..5 {
        ports.advance(2);
        assert!(follower.round(&sink).await.is_err());
        assert_eq!(follower.behind(), Ok(()));
    }
    ports.advance(1);
    let behind = follower.behind().unwrap_err();
    assert_eq!(code(&behind), ("CYX_STO_INDEX_BEHIND", Some(2)));
    store.fail(false);
    follower.round(&sink).await.unwrap();
    assert_eq!(follower.behind(), Ok(()));
}
