//! What is past its time in the trash bin (STO-9.10 item 1, STO-9.8, CON-16.8, CON-17.7):
//! condemned at one turn, deleted at the next, the sequence of an entry ended with `removed`
//! and a folder out of the tree.

use ceyx_clock_and_randomness::Clock as _;
use ceyx_contracts::document::{Identifier, SafeInteger};
use ceyx_contracts::generated::{
    EntryStateContentName, EntryStateContract, EntryStateCreated, EntryStateDocument,
    EntryStateDraft, EntryStateKind, EntryStatePerson, EntryStateTrash, Instant,
};
use ceyx_library::entry::{entry_body, entry_sequence, read_entry};
use ceyx_library::trash::trash_time;
use ceyx_storage::act::run_act;
use ceyx_storage::person::{ForgottenFolder, trash_personal_folder};
use ceyx_storage::removal::{SequenceState, read_sequence};
use ceyx_storage::sequence::{NewStep, SequenceName, StepHolding};
use ceyx_storage::tree::{
    FolderKind, FolderOwner, HeldTree, RecoveredInto, TreeAct, TreeChange, read_tree,
    recover_changes, trash_changes,
};

use super::cleaning::{Unrecorded, inputs, turn};
use super::{NoneCondemned, Server, kept, settings};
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
        draft: None,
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
    let restored = "ce".repeat(32);
    server
        .store
        .put(&format!("content/{restored}/0"), b"restored".to_vec());
    let mut state = trashed_dashboard(&id, &digits, "2026-12-18T10:00:00.000Z");
    state.draft = Some(EntryStateDraft {
        after: SafeInteger::new(0).unwrap(),
        at: state.changed.clone(),
        by: state.created.by.clone(),
        content: EntryStateContentName {
            generation: SafeInteger::new(0).unwrap(),
            sha256: restored.clone(),
        },
    });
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
    assert!(
        server
            .store
            .names(&format!("content/{restored}"))
            .is_empty()
    );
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

/// The folder `id` in `parent`, shared.
fn shared_folder(server: &Server, id: &str, parent: Option<&str>) -> TreeChange {
    let day = ceyx_library::folder::day_of(server.clock.wall_time()).unwrap();
    let id = Identifier::parse(id).unwrap();
    let name = id.as_str().to_owned();
    let mut folder = ceyx_library::folder::new_personal_folder(id, &ana(), name, day);
    folder.kind = FolderKind::Shared;
    folder.parent = parent.and_then(Identifier::parse);
    TreeChange::Create(folder)
}

/// Runs `changes` as one act on the tree of `server`.
async fn change_tree(server: &Server, changes: Vec<TreeChange>) {
    let act = TreeAct {
        changes,
        forms: kept(ceyx_index::library::TextNameForm::new().unwrap()),
        condemned: kept(NoneCondemned),
        levels: 8,
    };
    let folders = SequenceName::new("folders").unwrap();
    run_act(server.writer, &folders, &act, &Unrecorded)
        .await
        .unwrap();
}

/// The tree of `server`.
async fn tree_of(server: &Server) -> HeldTree {
    let forms = ceyx_index::library::TextNameForm::new().unwrap();
    read_tree(server.store, &forms).await.unwrap()
}

/// The folder `f_top`, `f_under` in it, and the entries `d_a` in the first, `d_b` and `d_c` in
/// the other, all sent to the trash bin for an hour by the deletion of `f_top`.
async fn a_folder_deleted_with_3_entries(server: &Server) {
    let folders = vec![
        shared_folder(server, "f_top", None),
        shared_folder(server, "f_under", Some("f_top")),
    ];
    change_tree(server, folders).await;
    for (id, folder) in [("d_a", "f_top"), ("d_b", "f_under"), ("d_c", "f_under")] {
        let id = Identifier::parse(id).unwrap();
        let mut state = trashed_dashboard(&id, &"cd".repeat(32), "2026-12-18T10:00:00.000Z");
        state.trash = None;
        id.as_str().clone_into(&mut state.name);
        state.folder = Identifier::parse(folder).unwrap();
        let step = NewStep {
            holding: StepHolding::State(entry_body(&state).unwrap()),
            record_id: None,
            claim: None,
        };
        let sequence = entry_sequence(&id).unwrap();
        server.writer.write(&sequence, None, step).await.unwrap();
    }
    let hour = std::time::Duration::from_hours(1);
    let time = trash_time(server.clock.wall_time(), hour, ana()).unwrap();
    let top = Identifier::parse("f_top").unwrap();
    let deleted = trash_changes(&tree_of(server).await, &top, &time).unwrap();
    change_tree(server, deleted).await;
}

/// Which of the folders and entries of [`a_folder_deleted_with_3_entries`] are left.
async fn left(server: &Server) -> Vec<&'static str> {
    let tree = tree_of(server).await;
    let mut left = Vec::new();
    for id in ["f_top", "f_under", "d_a", "d_b", "d_c"] {
        let named = Identifier::parse(id).unwrap();
        let entry = read_entry(server.store, &named).await.unwrap();
        if tree.folder(&named).is_some() || entry.is_some() {
            left.push(id);
        }
    }
    left
}

#[tokio::test]
async fn con_66_4_sto_9_10_case_43_a_folder_goes_with_its_3_entries_in_one_turn() {
    let server = Server::new().await;
    a_folder_deleted_with_3_entries(&server).await;
    server.advance_hours(2);
    assert!(matches!(turn(&server, &[]).await, Cleaned::Condemned(_)));
    assert_eq!(left(&server).await.len(), 5);
    server.advance_hours(25);
    assert!(matches!(turn(&server, &[]).await, Cleaned::Deleted(_)));
    assert_eq!(left(&server).await, Vec::<&str>::new());
}

#[tokio::test]
async fn con_66_4_con_66_3_what_was_recovered_before_the_delete_turn_stays() {
    let server = Server::new().await;
    a_folder_deleted_with_3_entries(&server).await;
    server.advance_hours(2);
    assert!(matches!(turn(&server, &[]).await, Cleaned::Condemned(_)));
    let top = Identifier::parse("f_top").unwrap();
    let recovered = recover_changes(&tree_of(&server).await, &top, &RecoveredInto::Before).unwrap();
    change_tree(&server, recovered).await;
    server.advance_hours(25);
    assert!(matches!(turn(&server, &[]).await, Cleaned::Deleted(_)));
    assert_eq!(left(&server).await.len(), 5, "folders and entries");
}

#[tokio::test]
async fn con_66_4_con_66_3_sto_9_7_what_is_recovered_during_the_delete_turn_keeps_all_it_had() {
    let server = Server::new().await;
    a_folder_deleted_with_3_entries(&server).await;
    let digits = "cd".repeat(32);
    let content = format!("content/{digits}/0");
    server.store.put(&content, b"version".to_vec());
    server.advance_hours(2);
    let turns = server.turns(settings());
    let removable = turns.removable(inputs(&server, &[])).await.unwrap();
    assert!(removable.names.len() >= 4, "3 entries and their content");

    let top = Identifier::parse("f_top").unwrap();
    let recovered = recover_changes(&tree_of(&server).await, &top, &RecoveredInto::Before).unwrap();
    change_tree(&server, recovered).await;
    let ended = turns
        .delete_found(inputs(&server, &[]), &removable.names, &removable)
        .await
        .unwrap();

    assert_eq!(ended, Cleaned::Deleted(0));
    assert_eq!(left(&server).await.len(), 5, "folders and entries");
    assert_eq!(server.store.names(&content).len(), 1);
}
