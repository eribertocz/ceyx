//! The view of the store the follower reads: sealed steps opened and sealed (STO-7.6).

use ceyx_contracts::error::ErrorCode;
use ceyx_storage::sequence::{StepNumber, StepRead, read_step};
use ceyx_storage::store::{CreateOutcome, ObjectName, ObjectStore};

use super::super::SealedView;
use super::{Setup, other_keys, session, step_name};

#[tokio::test]
async fn sgn_4_2_the_view_reads_a_sealed_step_as_its_plain_step() {
    let setup = Setup::new();
    let mut feed = setup.feed().await;
    let written = setup.create(&mut feed, 7, true).await;
    let sealed = setup.store.object(&step_name(&session(7), 1)).unwrap();
    let plain = read_step(&setup.store, &session(7), StepNumber::FIRST).await;
    assert_eq!(
        plain.unwrap_err().code_text(),
        ErrorCode::STO_CORRUPT.as_str()
    );
    let view = setup.view();
    let read = read_step(&view, &session(7), StepNumber::FIRST)
        .await
        .unwrap();
    assert_eq!(read, StepRead::Found(written));
    assert_eq!(
        setup.store.object(&step_name(&session(7), 1)).unwrap(),
        sealed
    );
}

#[tokio::test]
async fn sgn_4_2_a_step_that_does_not_open_is_damaged_in_the_view() {
    let setup = Setup::new();
    let mut feed = setup.feed().await;
    setup.create(&mut feed, 7, true).await;
    let keys = other_keys();
    let view = SealedView::new(&setup.store, &keys, &setup.follower);
    let read = read_step(&view, &session(7), StepNumber::FIRST).await;
    assert_eq!(
        read.unwrap_err().code_text(),
        ErrorCode::STO_CORRUPT.as_str()
    );
}

#[tokio::test]
async fn sgn_4_2_the_view_seals_what_it_creates_once() {
    let setup = Setup::new();
    let view = setup.view();
    let name = ObjectName::new(&step_name(&session(7), 1)).unwrap();
    let plaintext = b"{\"contract\":\"ceyx.step\"}".to_vec();
    assert_eq!(
        view.create(&name, plaintext.clone()).await.unwrap(),
        CreateOutcome::Created
    );
    let sealed = setup.store.object(name.as_str()).unwrap();
    assert_ne!(sealed, plaintext);
    assert!(!sealed.windows(8).any(|window| window == b"contract"));
    setup.store.objects.lock().unwrap().remove(name.as_str());
    view.create(&name, plaintext).await.unwrap();
    assert_eq!(setup.store.object(name.as_str()).unwrap(), sealed);
}

#[tokio::test]
async fn sgn_4_2_the_view_passes_other_objects_unchanged() {
    let setup = Setup::new();
    let view = setup.view();
    let name = ObjectName::new("registry/000000000001/x").unwrap();
    view.create(&name, b"plain".to_vec()).await.unwrap();
    assert_eq!(setup.store.object(name.as_str()).unwrap(), b"plain");
}
