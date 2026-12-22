//! The library built from the feeds (STO-5.2, STO-5.3, STO-5.8).

use ceyx_contracts::generated::EntryStateKind;
use ceyx_storage::removal::read_sequence;
use ceyx_storage::sequence::{StepNumber, StepPlace};
use ceyx_telemetry::Metrics;

use super::super::{
    EntryHead, EntryState, FolderView, LibraryIndex, TextNameForm, TextPlace, Viewer,
};
use super::{
    Fresh, MemoryStore, Person, Ports, dashboard, done, entry, entry_body, grants_body, hand,
    has_code, identifier, ids, name,
};
use crate::follow::FeedSink;

/// A person of the group `group`, who may view what is in a folder that grants it.
struct OfGroup(&'static str);

impl Viewer for OfGroup {
    fn may_view(&self, entry: &EntryHead, folders: &FolderView) -> bool {
        folders.folder(&entry.folder).is_some()
            && folders
                .grants(&entry.folder)
                .iter()
                .any(|grant| grant.group == self.0)
    }

    fn counts_text(&self, _: &EntryHead, _: TextPlace) -> bool {
        true
    }
}

#[tokio::test]
async fn sto_5_2_the_index_holds_each_entry_as_its_step_gives_it() {
    let (store, ports, index) = (MemoryStore::default(), Ports::new(), LibraryIndex::new());
    ports
        .state(
            &store,
            "entries/d_sales_overview",
            None,
            entry_body(&dashboard()),
        )
        .await;
    hand(&index, &store, &[done("entries/d_sales_overview", 1)]).await;

    let listed = index
        .list(&Fresh::default(), &Person::default(), None)
        .unwrap();
    let [held] = listed.as_slice() else {
        panic!("one entry is listed");
    };
    assert_eq!(held.id.as_str(), "d_sales_overview");
    assert_eq!(held.kind, EntryStateKind::Dashboard);
    assert_eq!(held.name, "Sales overview");
    assert_eq!(held.folder.as_str(), "f_sales");
    assert_eq!(held.tags, ["sales", "monthly"]);
    assert!(matches!(held.state, EntryState::Published(_)));
    assert_eq!(held.last_step, StepNumber::FIRST);
    assert_eq!(held.catalog, ["sales.revenue", "sales.region"]);
    assert_eq!(held.uses, [identifier("lp_margin_card")]);
}

#[tokio::test]
async fn sto_5_2_the_state_with_the_highest_step_is_kept_in_any_order() {
    let (store, ports, index) = (MemoryStore::default(), Ports::new(), LibraryIndex::new());
    let first = ports
        .state(
            &store,
            "entries/d_a",
            None,
            entry_body(&entry("d_a", "Sales", "f_sales", &[])),
        )
        .await;
    ports
        .state(
            &store,
            "entries/d_a",
            Some(&first),
            entry_body(&entry("d_a", "Margins", "f_sales", &[])),
        )
        .await;
    hand(&index, &store, &[done("entries/d_a", 2)]).await;
    hand(
        &index,
        &store,
        &[done("entries/d_a", 1), done("entries/d_a", 2)],
    )
    .await;

    let listed = index
        .list(&Fresh::default(), &Person::default(), None)
        .unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].name, "Margins");
    assert_eq!(listed[0].last_step.get(), 2);
}

#[tokio::test]
async fn sto_5_2_an_entry_whose_sequence_ended_is_dropped() {
    let (store, ports, index) = (MemoryStore::default(), Ports::new(), LibraryIndex::new());
    let first = ports
        .state(
            &store,
            "entries/d_a",
            None,
            entry_body(&entry("d_a", "Sales", "f_sales", &[])),
        )
        .await;
    hand(&index, &store, &[done("entries/d_a", 1)]).await;
    ports.remove(&store, "entries/d_a", &first).await;
    hand(&index, &store, &[done("entries/d_a", 2)]).await;

    let listed = index
        .list(&Fresh::default(), &Person::default(), None)
        .unwrap();
    assert!(listed.is_empty());
    assert!(index.states().unwrap().is_empty());
}

#[tokio::test]
async fn sto_5_2_the_folder_tree_and_each_folders_grants_come_from_the_feeds() {
    let (store, ports, index) = (MemoryStore::default(), Ports::new(), LibraryIndex::new());
    ports.folder(&store, "f_sales", "Sales").await;
    ports
        .state(&store, "grants/f_sales", None, grants_body())
        .await;
    ports
        .state(
            &store,
            "entries/d_a",
            None,
            entry_body(&entry("d_a", "Sales", "f_sales", &[])),
        )
        .await;
    hand(
        &index,
        &store,
        &[done("entries/d_a", 1), done("folders", 1)],
    )
    .await;
    assert!(
        index
            .list(&Fresh::default(), &OfGroup("sales-team"), None)
            .unwrap()
            .is_empty()
    );

    hand(&index, &store, &[done("grants/f_sales", 1)]).await;

    let listed = index
        .list(&Fresh::default(), &OfGroup("sales-team"), None)
        .unwrap();
    assert_eq!(ids(&listed), ["d_a"]);
    assert!(
        index
            .list(&Fresh::default(), &OfGroup("finance"), None)
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
async fn sto_5_2_an_announcement_settled_is_read() {
    let (store, ports, index) = (MemoryStore::default(), Ports::new(), LibraryIndex::new());
    ports
        .state(
            &store,
            "entries/d_a",
            None,
            entry_body(&entry("d_a", "Sales", "f_sales", &[])),
        )
        .await;
    index.settled(&StepPlace {
        sequence: name("entries/d_a"),
        number: StepNumber::FIRST,
    });
    index
        .read_named(&store, &TextNameForm::new().unwrap())
        .await
        .unwrap();

    let listed = index
        .list(&Fresh::default(), &Person::default(), None)
        .unwrap();
    assert_eq!(ids(&listed), ["d_a"]);
}

#[tokio::test]
async fn sto_5_3_the_server_that_made_the_change_sees_it_at_once() {
    let (store, ports, index) = (MemoryStore::default(), Ports::new(), LibraryIndex::new());
    ports
        .state(
            &store,
            "entries/d_a",
            None,
            entry_body(&entry("d_a", "Sales", "f_sales", &[])),
        )
        .await;
    let read = read_sequence(&store, &name("entries/d_a")).await.unwrap();
    index
        .take(&store, &TextNameForm::new().unwrap(), read)
        .await
        .unwrap();

    let listed = index
        .list(&Fresh::default(), &Person::default(), None)
        .unwrap();
    assert_eq!(ids(&listed), ["d_a"]);
}

#[tokio::test]
async fn sto_5_2_a_damaged_state_keeps_the_one_held_before() {
    let (store, ports, index) = (MemoryStore::default(), Ports::new(), LibraryIndex::new());
    let first = ports
        .state(
            &store,
            "entries/d_a",
            None,
            entry_body(&entry("d_a", "Sales", "f_sales", &[])),
        )
        .await;
    hand(&index, &store, &[done("entries/d_a", 1)]).await;
    ports
        .state(
            &store,
            "entries/d_a",
            Some(&first),
            entry_body(&entry("d_b", "Other", "f_sales", &[])),
        )
        .await;
    index.record(
        &ceyx_contracts::generated::Uuid::parse("01938f2a-0000-7000-8000-0000000000bb").unwrap(),
        &StepPlace {
            sequence: name("feeds/01938f2a-0000-7000-8000-0000000000bb"),
            number: StepNumber::FIRST,
        },
        &[done("entries/d_a", 2)],
    );

    let failure = index
        .read_named(&store, &TextNameForm::new().unwrap())
        .await
        .unwrap_err();

    assert!(has_code(&failure, "CYX_STO_CORRUPT"));
    let listed = index
        .list(&Fresh::default(), &Person::default(), None)
        .unwrap();
    assert_eq!(listed[0].name, "Sales");
}

#[tokio::test]
async fn sto_5_2_the_memory_of_the_index_is_counted() {
    let (store, ports, index) = (MemoryStore::default(), Ports::new(), LibraryIndex::new());
    let empty = index.memory_bytes().unwrap();
    ports
        .state(
            &store,
            "entries/d_sales_overview",
            None,
            entry_body(&dashboard()),
        )
        .await;
    hand(&index, &store, &[done("entries/d_sales_overview", 1)]).await;

    assert!(index.memory_bytes().unwrap() > empty + 500);
    index.report_memory(&Metrics::disabled()).unwrap();
}

#[tokio::test]
async fn sto_5_2_a_step_that_failed_to_read_is_read_at_the_next_call() {
    let (store, ports, index) = (MemoryStore::default(), Ports::new(), LibraryIndex::new());
    ports
        .state(
            &store,
            "entries/d_a",
            None,
            entry_body(&entry("d_a", "Sales", "f_sales", &[])),
        )
        .await;
    let forms = TextNameForm::new().unwrap();
    store.fail(true);
    index.record(
        &ceyx_contracts::generated::Uuid::parse("01938f2a-0000-7000-8000-0000000000bb").unwrap(),
        &StepPlace {
            sequence: name("feeds/01938f2a-0000-7000-8000-0000000000bb"),
            number: StepNumber::FIRST,
        },
        &[done("entries/d_a", 1), done("entries/d_absent", 1)],
    );

    let failure = index.read_named(&store, &forms).await.unwrap_err();
    store.fail(false);
    index.read_named(&store, &forms).await.unwrap();

    assert!(has_code(&failure, "CYX_STO_UNAVAILABLE"));
    let listed = index
        .list(&Fresh::default(), &Person::default(), None)
        .unwrap();
    assert_eq!(ids(&listed), ["d_a"]);
}

#[tokio::test]
async fn sto_5_2_what_the_library_does_not_index_is_ignored() {
    let (store, ports, index) = (MemoryStore::default(), Ports::new(), LibraryIndex::new());
    let forms = TextNameForm::new().unwrap();
    ports.state(&store, "drafts/d_a", None, grants_body()).await;

    for sequence in ["drafts/d_a", "entries/d_none"] {
        let read = read_sequence(&store, &name(sequence)).await.unwrap();
        index.take(&store, &forms, read).await.unwrap();
    }

    assert!(index.states().unwrap().is_empty());
}

#[tokio::test]
async fn sto_5_2_a_body_of_another_contract_or_a_change_is_damaged() {
    let (store, ports, index) = (MemoryStore::default(), Ports::new(), LibraryIndex::new());
    let forms = TextNameForm::new().unwrap();
    ports
        .state(&store, "entries/d_a", None, grants_body())
        .await;
    ports
        .write(
            &store,
            "entries/d_b",
            None,
            ceyx_storage::sequence::StepHolding::Change(entry_body(&entry(
                "d_b",
                "B",
                "f_sales",
                &[],
            ))),
        )
        .await;

    for sequence in ["entries/d_a", "entries/d_b"] {
        let read = read_sequence(&store, &name(sequence)).await.unwrap();
        let failure = index.take(&store, &forms, read).await.unwrap_err();
        assert!(has_code(&failure, "CYX_STO_CORRUPT"), "{sequence}");
    }
    assert!(index.states().unwrap().is_empty());
}

#[tokio::test]
async fn sto_5_2_grants_whose_sequence_ended_are_dropped() {
    let (store, ports, index) = (MemoryStore::default(), Ports::new(), LibraryIndex::new());
    ports.folder(&store, "f_sales", "Sales").await;
    let grants = ports
        .state(&store, "grants/f_sales", None, grants_body())
        .await;
    ports
        .state(
            &store,
            "entries/d_a",
            None,
            entry_body(&entry("d_a", "Sales", "f_sales", &[])),
        )
        .await;
    hand(
        &index,
        &store,
        &[
            done("entries/d_a", 1),
            done("folders", 1),
            done("grants/f_sales", 1),
        ],
    )
    .await;
    ports.remove(&store, "grants/f_sales", &grants).await;

    hand(&index, &store, &[done("grants/f_sales", 2)]).await;

    assert!(
        index
            .list(&Fresh::default(), &OfGroup("sales-team"), None)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn sto_5_2_a_content_name_is_64_lowercase_hexadecimal_digits_and_a_generation() {
    use super::super::content_name_of;

    let digits = "ab".repeat(32);
    assert_eq!(content_name_of(&digits, 3).unwrap().digest(), [0xab; 32]);
    for (sha256, generation) in [
        ("ab", 0),
        (&"AB".repeat(32)[..], 0),
        (&"aZ".repeat(32)[..], 0),
        (&digits[..], -1),
    ] {
        assert!(has_code(
            &content_name_of(sha256, generation).unwrap_err(),
            "CYX_STO_CORRUPT"
        ));
    }
}

#[tokio::test]
async fn sto_5_10_a_follower_before_its_first_round_is_behind() {
    use ceyx_clock_and_randomness::{ManualClock, ScriptedRandomness, WallTime};

    let store = MemoryStore::default();
    let clock = ManualClock::new(WallTime::from_unix_nanoseconds(0));
    let randomness = ScriptedRandomness::new(vec![0; 64]);
    let follower = crate::follow::Follower::new(
        &store,
        &clock,
        &randomness,
        ceyx_contracts::generated::Uuid::parse("01938f2a-0000-7000-8000-0000000000aa").unwrap(),
    );
    let index = LibraryIndex::new();

    let failure = index.list(&follower, &Person::default(), None).unwrap_err();

    assert!(has_code(&failure, "CYX_STO_INDEX_BEHIND"));
    assert!(!super::super::Freshness::is_unsettled(
        &follower,
        &name("entries/d_a")
    ));
}

#[tokio::test]
async fn sto_5_8_a_read_older_than_the_step_known_changes_nothing() {
    let (store, ports, index) = (MemoryStore::default(), Ports::new(), LibraryIndex::new());
    let first = ports
        .state(
            &store,
            "entries/d_a",
            None,
            entry_body(&entry("d_a", "Sales", "f_sales", &[])),
        )
        .await;
    ports
        .state(
            &store,
            "entries/d_a",
            Some(&first),
            entry_body(&entry("d_a", "Margins", "f_sales", &[])),
        )
        .await;
    hand(&index, &store, &[done("entries/d_a", 2)]).await;
    let older = ceyx_storage::removal::SequenceState::Open {
        last: Some(first.clone()),
        state: Some(first),
    };

    index
        .take(&store, &TextNameForm::new().unwrap(), older)
        .await
        .unwrap();

    let listed = index
        .list(&Fresh::default(), &Person::default(), None)
        .unwrap();
    assert_eq!(listed[0].name, "Margins");
}

#[tokio::test]
async fn sto_12_22_the_count_holds_the_folders_the_trash_bin_and_the_grants() {
    let (store, ports, index) = (MemoryStore::default(), Ports::new(), LibraryIndex::new());
    let forms = TextNameForm::new().unwrap();
    let mut counted = vec![index.memory_bytes().unwrap()];
    let mut trashed = entry("d_a", "Sales", "f_sales", &[]);
    trashed.trash = Some(ceyx_contracts::generated::EntryStateTrash {
        by: trashed.created.by.clone(),
        from: identifier("f_sales"),
        since: trashed.changed.clone(),
        until: trashed.changed.clone(),
        with: Some(identifier("f_top")),
    });
    ports
        .state(&store, "entries/d_a", None, entry_body(&trashed))
        .await;
    hand(&index, &store, &[done("entries/d_a", 1)]).await;
    counted.push(index.memory_bytes().unwrap());
    ports.folders_of_every_kind(&store).await;
    hand(&index, &store, &[done("folders", 3)]).await;
    counted.push(index.memory_bytes().unwrap());
    ports
        .state(&store, "grants/f_sales", None, grants_body())
        .await;
    hand(&index, &store, &[done("grants/f_sales", 1)]).await;
    counted.push(index.memory_bytes().unwrap());

    assert!(
        counted.is_sorted_by(|less, more| less < more),
        "{counted:?}"
    );
    let view = index.folder_view(&Fresh::default()).unwrap();
    assert_eq!(view.tree().unwrap().folders().count(), 3);
    let read = read_sequence(&store, &name("folders")).await.unwrap();
    index.take(&store, &forms, read).await.unwrap();
    assert_eq!(index.memory_bytes().unwrap(), *counted.last().unwrap());
}

#[tokio::test]
async fn sto_5_8_a_tree_that_failed_to_read_is_read_at_the_next_call() {
    let (store, ports, index) = (MemoryStore::default(), Ports::new(), LibraryIndex::new());
    let forms = TextNameForm::new().unwrap();
    ports.folder(&store, "f_sales", "Sales").await;
    index.settled(&StepPlace {
        sequence: name("folders"),
        number: StepNumber::FIRST,
    });
    store.fail_content(true);
    let failure = index.read_named(&store, &forms).await.unwrap_err();
    store.fail_content(false);
    index.read_named(&store, &forms).await.unwrap();

    assert!(has_code(&failure, "CYX_STO_UNAVAILABLE"));
    let view = index.folder_view(&Fresh::default()).unwrap();
    assert!(view.folder(&identifier("f_sales")).is_some());
}
