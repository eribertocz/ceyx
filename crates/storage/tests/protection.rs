//! Protection of the store (STO-10.2, STO-10.3, storage test case 12): what the writers of
//! 0.1.0 ask of the store, and what the names of their objects hold. Every writer runs through
//! the public API on a store that records each call.

#[cfg(test)]
#[path = "protection/documents.rs"]
mod documents;
#[cfg(test)]
#[path = "protection/names.rs"]
mod names;
#[cfg(test)]
#[path = "protection/recording_store.rs"]
mod recording_store;
#[cfg(test)]
#[path = "protection/writers.rs"]
mod writers;

use documents::{PERSONAL_TEXTS, Texts, documents, personal_text};
use names::{follows_the_rules, holds_only_identifiers};
use recording_store::{CallKind, RecordingStore};
use writers::run_every_writer;

#[tokio::test]
async fn sto_10_2_every_writer_of_0_1_0_only_creates_reads_and_lists_the_names_of_the_store() {
    let store = RecordingStore::default();
    run_every_writer(&store, &documents(Texts::AsPublished)).await;
    let calls = store.calls();
    for kind in [CallKind::Create, CallKind::Read, CallKind::List] {
        assert!(calls.iter().any(|call| call.kind == kind), "no {kind:?}");
    }
    let deletes: Vec<_> = calls
        .iter()
        .filter(|call| call.kind == CallKind::Delete)
        .collect();
    assert!(deletes.is_empty(), "deletes: {deletes:?}");
    for call in &calls {
        assert!(
            !call.name.starts_with('/') && !call.name.split('/').any(|segment| segment == ".."),
            "outside the store: {call:?}"
        );
        assert!(follows_the_rules(call), "not a name of the store: {call:?}");
    }
}

#[tokio::test]
async fn sto_10_3_no_name_holds_a_name_an_e_mail_a_title_a_session_identifier_or_a_value() {
    let documents = documents(Texts::Personal);
    let stored = String::from_utf8(documents.dashboard_bytes.clone()).unwrap();
    assert!(PERSONAL_TEXTS.iter().all(|text| stored.contains(text)));
    assert_eq!(documents.edit.note, Some(personal_text()));
    let store = RecordingStore::default();
    run_every_writer(&store, &documents).await;
    let calls = store.calls();
    assert!(!calls.is_empty());
    for call in &calls {
        let lowercase = call.name.to_lowercase();
        for text in PERSONAL_TEXTS {
            let text = text.to_lowercase();
            let hyphenated = text.replace(' ', "-");
            assert!(
                !lowercase.contains(&text) && !lowercase.contains(&hyphenated),
                "{call:?} holds {text:?}"
            );
        }
        assert!(holds_only_identifiers(&call.name), "{call:?}");
    }
}
