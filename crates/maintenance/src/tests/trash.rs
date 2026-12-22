//! What is past its time in the trash bin (STO-9.10 item 1, STO-9.8, CON-16.8, CON-17.7):
//! condemned at one turn, deleted at the next, the sequence of an entry ended with `removed`
//! and a folder out of the tree.

use ceyx_clock_and_randomness::Clock as _;
use ceyx_contracts::document::{Identifier, SafeInteger};
use ceyx_contracts::generated::{
    EntryStateContentName, EntryStateContract, EntryStateCreated, EntryStateDocument,
    EntryStateKind, EntryStatePerson, EntryStateTrash, Instant,
};
use ceyx_library::entry::{entry_body, entry_sequence};
use ceyx_library::trash::trash_time;
use ceyx_storage::act::run_act;
use ceyx_storage::person::{ForgottenFolder, trash_personal_folder};
use ceyx_storage::removal::{SequenceState, read_sequence};
use ceyx_storage::sequence::{NewStep, SequenceName, StepHolding};
use ceyx_storage::tree::{FolderOwner, TreeAct, TreeChange, read_tree};

use super::cleaning::{Unrecorded, turn};
use super::{NoneCondemned, Server, kept};
use crate::cleaning::Cleaned;

/// The person of the tests.
fn ana() -> FolderOwner {
    FolderOwner {
        issuer: "https://id.example.test".to_owned(),
        subject: "ana".to_owned(),
    }
}

/// A dashboard in the trash bin until `until`, whose first version is the content `digits`.
pub(super) fn trashed_dashboard(id: &Identifier, digits: &str, until: &str) -> EntryStateDocument {
    let at = Instant::parse("2026-12-18T09:00:00.000Z").unwrap();
    let person = EntryStatePerson {
        issuer: ana().issuer,
        subject: ana().subject,
    };
    EntryStateDocument {
        changed: at.clone(),
        contract: EntryStateContract::CeyxEntryState,
        contract_version: "1.0.0".to_owned(),
        created: EntryStateCreated {
            at: at.clone(),
            by: person.clone(),
        },
        description: None,
        endorsed: None,
        first_version: EntryStateContentName {
            generation: SafeInteger::new(0).unwrap(),
            sha256: digits.to_owned(),
        },
        folder: Identifier::parse("f_sales").unwrap(),
        id: id.clone(),
        kind: EntryStateKind::Dashboard,
        name: "Sales".to_owned(),
        published: None,
        search: None,
        tags: None,
        trash: Some(EntryStateTrash {
            by: person,
            from: Identifier::parse("f_sales").unwrap(),
            since: at,
            until: Instant::parse(until).unwrap(),
            with: None,
        }),
        uses: None,
    }
}

#[tokio::test]
async fn sto_9_10_sto_9_8_con_16_8_an_entry_past_its_time_ends_with_removed_and_its_content_goes() {
    let server = Server::new().await;
    let id = Identifier::parse("d_old").unwrap();
    let digits = "cd".repeat(32);
    server
        .store
        .put(&format!("content/{digits}/0"), b"version".to_vec());
    let state = trashed_dashboard(&id, &digits, "2026-12-18T10:00:00.000Z");
    let step = NewStep {
        holding: StepHolding::State(entry_body(&state).unwrap()),
        record_id: None,
        claim: None,
    };
    let sequence = entry_sequence(&id).unwrap();
    server.writer.write(&sequence, None, step).await.unwrap();
    server.advance_hours(2);
    let Cleaned::Condemned(condemned) = turn(&server, &[]).await else {
        panic!("no condemn turn");
    };
    assert!(condemned >= 2);
    server.advance_hours(25);
    assert_eq!(turn(&server, &[]).await, Cleaned::Deleted(condemned));
    assert!(server.store.names(&format!("content/{digits}")).is_empty());
    assert!(matches!(
        read_sequence(server.store, &sequence).await.unwrap(),
        SequenceState::Gone { .. }
    ));
}

#[tokio::test]
async fn sto_9_10_con_17_7_a_folder_past_its_time_leaves_the_tree_at_the_delete_turn() {
    let server = Server::new().await;
    let forms = kept(ceyx_index::library::TextNameForm::new().unwrap());
    let day = ceyx_library::folder::day_of(server.clock.wall_time()).unwrap();
    let folder_id = ceyx_library::folder::personal_folder_id(&ana()).unwrap();
    let folder =
        ceyx_library::folder::new_personal_folder(folder_id.clone(), &ana(), "Ana".to_owned(), day);
    let act = TreeAct {
        changes: vec![TreeChange::Create(folder)],
        forms,
        condemned: kept(NoneCondemned),
        levels: 8,
    };
    let folders = SequenceName::new("folders").unwrap();
    run_act(server.writer, &folders, &act, &Unrecorded)
        .await
        .unwrap();
    let time = trash_time(
        server.clock.wall_time(),
        std::time::Duration::from_hours(1),
        ana(),
    )
    .unwrap();
    let trashed = ForgottenFolder {
        forms,
        condemned: kept(NoneCondemned),
        levels: 8,
        time: &time,
    };
    trash_personal_folder(server.writer, &ana(), trashed, &Unrecorded)
        .await
        .unwrap();
    server.advance_hours(2);
    assert!(matches!(turn(&server, &[]).await, Cleaned::Condemned(_)));
    assert!(
        read_tree(server.store, forms)
            .await
            .unwrap()
            .folder(&folder_id)
            .is_some()
    );
    server.advance_hours(25);
    assert!(matches!(turn(&server, &[]).await, Cleaned::Deleted(_)));
    assert!(
        read_tree(server.store, forms)
            .await
            .unwrap()
            .folder(&folder_id)
            .is_none()
    );
}
