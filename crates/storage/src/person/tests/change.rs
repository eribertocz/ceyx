//! Changing a person's record on the state read, without an activity record (CON-19.9).

use ceyx_contracts::generated::{PersonPreferencesDensity, PersonPreferencesTheme, StepKind};

use super::{Ports, first_record, person_sequence};
use crate::person::{HeldPerson, change_person, read_person};
use crate::sequence::tests::fake_store::FakeStore;

/// The held record before the first change.
async fn empty_record(store: &FakeStore) -> HeldPerson {
    read_person(store, &person_sequence()).await.unwrap()
}

/// A change writes one `state` step that holds the whole record, with no `record_id`: no
/// activity record is made for it.
#[tokio::test]
async fn con_19_9_a_change_writes_a_state_step_without_an_activity_record() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    let on = empty_record(&store).await;
    let held = change_person(
        &ports.writer(&store),
        &person_sequence(),
        &on,
        &first_record(),
    )
    .await
    .unwrap();
    assert_eq!(store.names().len(), 1);
    let step = held.last().unwrap();
    assert_eq!(step.number().get(), 1);
    assert_eq!(step.document().kind, StepKind::State);
    assert_eq!(step.document().record_id, None);
    assert_eq!(step.document().claim, None);
    assert_eq!(held.record(), Some(&first_record()));
}

/// A change made on the state just written is written after it.
#[tokio::test]
async fn con_19_9_a_change_on_the_current_state_is_written_after_it() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    let on = empty_record(&store).await;
    let first = change_person(
        &ports.writer(&store),
        &person_sequence(),
        &on,
        &first_record(),
    )
    .await
    .unwrap();
    let mut record = first_record();
    record.preferences.theme = Some(PersonPreferencesTheme::Dark);
    let second = change_person(&ports.writer(&store), &person_sequence(), &first, &record)
        .await
        .unwrap();
    assert_eq!(second.last().unwrap().number().get(), 2);
    assert_eq!(
        read_person(&store, &person_sequence())
            .await
            .unwrap()
            .record(),
        Some(&record)
    );
}

/// A change made on a state that is no longer the last answers `CYX_PERSON_STATE_CHANGED` and
/// writes nothing.
#[tokio::test]
async fn con_19_9_a_stale_change_answers_person_state_changed() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    let on = empty_record(&store).await;
    change_person(
        &ports.writer(&store),
        &person_sequence(),
        &on,
        &first_record(),
    )
    .await
    .unwrap();
    let names = store.names();
    let failure = change_person(
        &ports.writer(&store),
        &person_sequence(),
        &on,
        &first_record(),
    )
    .await
    .unwrap_err();
    assert_eq!(failure.code_text(), "CYX_PERSON_STATE_CHANGED");
    assert_eq!(store.names(), names);
}

/// Person test case 11: two windows change two preferences at once. The later change is stale;
/// read again and with its one preference applied, both end applied.
#[tokio::test]
async fn con_19_9_two_windows_change_two_preferences_and_both_end_applied() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    let on = empty_record(&store).await;
    let start = change_person(
        &ports.writer(&store),
        &person_sequence(),
        &on,
        &first_record(),
    )
    .await
    .unwrap();
    let first_window = start.clone();
    let second_window = start;
    let mut theme = first_record();
    theme.preferences.theme = Some(PersonPreferencesTheme::Dark);
    change_person(
        &ports.writer(&store),
        &person_sequence(),
        &first_window,
        &theme,
    )
    .await
    .unwrap();
    let mut density = first_record();
    density.preferences.density = Some(PersonPreferencesDensity::Compact);
    let failure = change_person(
        &ports.writer(&store),
        &person_sequence(),
        &second_window,
        &density,
    )
    .await
    .unwrap_err();
    assert_eq!(failure.code_text(), "CYX_PERSON_STATE_CHANGED");
    let again = read_person(&store, &person_sequence()).await.unwrap();
    let mut both = again.record().unwrap().clone();
    both.preferences.density = Some(PersonPreferencesDensity::Compact);
    change_person(&ports.writer(&store), &person_sequence(), &again, &both)
        .await
        .unwrap();
    let last = read_person(&store, &person_sequence()).await.unwrap();
    let preferences = &last.record().unwrap().preferences;
    assert_eq!(preferences.theme, Some(PersonPreferencesTheme::Dark));
    assert_eq!(preferences.density, Some(PersonPreferencesDensity::Compact));
}
