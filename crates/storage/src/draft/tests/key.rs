//! Finding a repeated key in the steps after a `base` (STO-6.4, CON-5.15).

use super::{Extra, NoteAsName, Ports, new_draft, read, save, save_many, stored};
use crate::draft::{find_key, refresh};
use crate::sequence::StepNumber;
use crate::sequence::tests::fake_store::FakeStore;

#[tokio::test]
async fn sto_6_4_a_key_after_base_gives_its_step_and_the_version_before_and_writes_nothing() {
    let store = FakeStore::default();
    let on_a = Ports::new(1);
    let draft = new_draft(&store).await;
    let base = save_many(&store, &on_a, &draft, read(&store, &draft).await, 1).await;
    let keyed = Extra {
        key: Some("layout-2026-06-30"),
        ..Extra::default()
    };
    let after_key = save(&store, &on_a, &draft, base.clone(), "edit 2", &keyed, false).await;
    let on_b = refresh(&store, &draft, &read(&store, &draft).await, &NoteAsName)
        .await
        .unwrap();
    assert_eq!(on_b, after_key);
    save_many(&store, &Ports::new(2), &draft, on_b, 3).await;
    store.take_sent();
    let base_step = Some(StepNumber::new(1).unwrap());
    let found = find_key(&store, &draft, base_step, "layout-2026-06-30", &NoteAsName)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(found.step.number().get(), 2);
    assert_eq!(&found.version_before, base.version());
    assert_eq!(found.edit, stored(&store, &draft, 2).await);
    let missing = find_key(&store, &draft, base_step, "another-key", &NoteAsName)
        .await
        .unwrap();
    assert!(missing.is_none());
    assert!(store.take_sent().is_empty());
}

#[tokio::test]
async fn sto_6_4_a_key_from_the_first_version_gives_the_version_before_its_step() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    let draft = new_draft(&store).await;
    let first = read(&store, &draft).await;
    let held = save_many(&store, &ports, &draft, first.clone(), 2).await;
    let keyed = Extra {
        key: Some("third"),
        ..Extra::default()
    };
    let before_key = held.clone();
    save(&store, &ports, &draft, held, "edit 3", &keyed, false).await;
    let found = find_key(&store, &draft, None, "third", &NoteAsName)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(found.step.number().get(), 3);
    assert_eq!(&found.version_before, before_key.version());
    assert_ne!(&found.version_before, first.version());
}
