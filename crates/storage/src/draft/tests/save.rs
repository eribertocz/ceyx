//! Saving an applied edit as a step (STO-6.1, STO-6.5, STO-6.6, CON-5.22).

use ceyx_contracts::document::canonical_bytes;
use ceyx_contracts::generated::{EditStoredDoor, write_edit};

use super::{
    Extra, Ports, edit, names_under, new_draft, program_author, read, save, save_many, step, stored,
};
use crate::draft::{Author, SaveOutcome, save_edit};
use crate::sequence::tests::fake_store::FakeStore;

#[tokio::test]
async fn sto_6_1_steps_1_51_and_101_of_120_name_a_snapshot_and_3_contents_are_written() {
    let store = FakeStore::default();
    let draft = new_draft(&store).await;
    let held = read(&store, &draft).await;
    save_many(&store, &Ports::new(1), &draft, held, 120).await;
    for number in 1..=120 {
        let snapshot = stored(&store, &draft, number)
            .await
            .stored
            .unwrap()
            .snapshot;
        let expected = matches!(number, 1 | 51 | 101);
        assert_eq!(snapshot.is_some(), expected, "step {number}");
    }
    assert_eq!(names_under(&store, "content/").len(), 3);
}

#[tokio::test]
async fn sto_6_1_a_restore_point_names_a_snapshot_at_the_next_step_and_before_its_own() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    let draft = new_draft(&store).await;
    let held = save_many(&store, &ports, &draft, read(&store, &draft).await, 6).await;
    let point = Extra {
        restore_point: Some("Before the stores tab"),
        ..Extra::default()
    };
    let held = save(&store, &ports, &draft, held, "edit 7", &point, false).await;
    let held = save_many(&store, &ports, &draft, held, 4).await;
    save(
        &store,
        &ports,
        &draft,
        held,
        "edit 12",
        &Extra::default(),
        true,
    )
    .await;
    for number in 1..=12 {
        let kept = stored(&store, &draft, number).await.stored.unwrap();
        let expected = matches!(number, 1 | 8 | 12);
        assert_eq!(kept.snapshot.is_some(), expected, "step {number}");
        assert_eq!(kept.restore_point_before, (number == 12).then_some(true));
    }
}

#[tokio::test]
async fn con_5_22_the_step_body_is_the_edit_without_mode_with_who_saved_it() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    let draft = new_draft(&store).await;
    let held = read(&store, &draft).await;
    let with_mode = Extra {
        mode: Some("apply"),
        key: Some("layout-2026-06-30"),
        ..Extra::default()
    };
    let sent = edit(held.version(), "edit 1", &with_mode);
    save(&store, &ports, &draft, held, "edit 1", &with_mode, false).await;
    let body = step(&store, &draft, 1)
        .await
        .document()
        .body
        .clone()
        .unwrap();
    let kept = stored(&store, &draft, 1).await;
    let stored_part = kept.stored.clone().unwrap();
    assert_eq!(stored_part.person, program_author().person);
    assert_eq!(stored_part.door, EditStoredDoor::Program);
    assert_eq!(stored_part.client.as_deref(), Some("Planning assistant"));
    let expected = ceyx_contracts::generated::EditDocument {
        mode: None,
        stored: Some(stored_part),
        ..sent
    };
    assert_eq!(kept, expected);
    assert_eq!(
        canonical_bytes(&body.as_read),
        canonical_bytes(&write_edit(&expected))
    );
}

#[tokio::test]
async fn con_5_22_a_client_with_the_browser_or_none_with_a_program_is_internal() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    let draft = new_draft(&store).await;
    let held = read(&store, &draft).await;
    let sent = edit(held.version(), "edit 1", &Extra::default());
    let browser_with_client = Author {
        door: EditStoredDoor::Browser,
        ..program_author()
    };
    let program_without_client = Author {
        client: None,
        ..program_author()
    };
    store.take_sent();
    for author in [browser_with_client, program_without_client] {
        let writer = ports.writer(&store);
        let failure = save_edit(&writer, &draft, &held, &sent, &author, false, 0)
            .await
            .unwrap_err();
        assert_eq!(failure.code_text(), "CYX_INTERNAL");
    }
    assert!(store.take_sent().is_empty());
}

#[tokio::test]
async fn sto_6_5_of_two_writers_on_the_same_held_draft_one_saves_and_one_finds_it_taken() {
    let store = FakeStore::default();
    let draft = new_draft(&store).await;
    let held = read(&store, &draft).await;
    let mut outcomes = Vec::new();
    for seed in [1, 2] {
        let ports = Ports::new(seed);
        let sent = edit(
            held.version(),
            &format!("edit of {seed}"),
            &Extra::default(),
        );
        let writer = ports.writer(&store);
        let author = program_author();
        outcomes.push(
            save_edit(&writer, &draft, &held, &sent, &author, false, 0)
                .await
                .unwrap(),
        );
    }
    assert!(matches!(outcomes[0], SaveOutcome::Saved(_)));
    assert_eq!(outcomes[1], SaveOutcome::Taken);
    assert_eq!(names_under(&store, "drafts/").len(), 1);
}

#[tokio::test]
async fn sto_6_6_saving_costs_one_create_plus_one_of_content_at_a_snapshot() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    let draft = new_draft(&store).await;
    let held = read(&store, &draft).await;
    store.take_sent();
    store.take_reads();
    store.take_lists();
    let held = save_many(&store, &ports, &draft, held, 1).await;
    assert_eq!(store.take_sent().len(), 2);
    save_many(&store, &ports, &draft, held, 1).await;
    assert_eq!(store.take_sent().len(), 1);
    assert!(store.take_reads().is_empty());
    assert_eq!(store.take_lists(), 0);
}
