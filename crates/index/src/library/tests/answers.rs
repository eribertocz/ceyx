//! What the library in the index answers, and what it does not (STO-5.4, STO-5.10, CON-16.4).

use ceyx_contracts::generated::EntryStateTrash;

use super::super::{CatalogItems, FoundEntry, LibraryIndex, PublishedAnswer, Search, SearchQuery};
use super::{
    Behind, Fresh, MemoryStore, Person, Ports, dashboard, done, entry, entry_body, hand, has_code,
    identifier, ids, name,
};

/// The index of a test holding the example dashboard, one entry unpublished and one in the Trash
/// bin, each in its folder.
async fn three_entries() -> (MemoryStore, LibraryIndex) {
    let (store, ports, index) = (MemoryStore::default(), Ports::new(), LibraryIndex::new());
    ports
        .state(
            &store,
            "entries/d_sales_overview",
            None,
            entry_body(&dashboard()),
        )
        .await;
    let mut draft = entry("d_draft", "Draft", "f_finance", &[]);
    draft.published = None;
    ports
        .state(&store, "entries/d_draft", None, entry_body(&draft))
        .await;
    let mut trashed = entry("d_trashed", "Old", "f_sales", &[]);
    trashed.trash = Some(EntryStateTrash {
        from: identifier("f_sales"),
        since: dashboard().created.at,
        until: dashboard().created.at,
        with: Some(identifier("f_sales")),
        by: dashboard().created.by,
    });
    ports
        .state(&store, "entries/d_trashed", None, entry_body(&trashed))
        .await;
    hand(
        &index,
        &store,
        &[
            done("entries/d_sales_overview", 1),
            done("entries/d_draft", 1),
            done("entries/d_trashed", 1),
        ],
    )
    .await;
    (store, index)
}

#[tokio::test]
async fn sto_5_4_the_index_answers_nothing_while_it_is_behind() {
    let (_store, index) = three_entries().await;
    let person = Person::default();
    let query = SearchQuery::new("sales").unwrap();
    let named = CatalogItems::default();
    let search = Search {
        query: &query,
        named: &named,
    };
    let id = identifier("d_sales_overview");

    let failures = [
        index.list(&Behind, &person, None).unwrap_err(),
        index
            .used_in(&Behind, &person, &identifier("lp_margin_card"))
            .unwrap_err(),
        index.search(&Behind, &person, search, None).unwrap_err(),
        index.published(&Behind, &person, &id).unwrap_err(),
    ];

    for failure in failures {
        assert!(has_code(&failure, "CYX_STO_INDEX_BEHIND"));
    }
}

#[tokio::test]
async fn sto_5_4_whether_a_person_may_open_a_published_version() {
    let (_store, index) = three_entries().await;
    let fresh = Fresh::default();
    let person = Person::default();
    let hidden = Person {
        hidden_folders: vec!["f_sales"],
        ..Person::default()
    };

    let published = index
        .published(&fresh, &person, &identifier("d_sales_overview"))
        .unwrap();
    let PublishedAnswer::Published(content) = published else {
        panic!("the dashboard is published");
    };
    assert_eq!(content.digest(), [0x11; 32]);
    for (viewer, id) in [
        (&person, "d_draft"),
        (&person, "d_trashed"),
        (&person, "d_unknown"),
        (&hidden, "d_sales_overview"),
    ] {
        let answer = index.published(&fresh, viewer, &identifier(id)).unwrap();
        assert_eq!(answer, PublishedAnswer::NotPublished, "{id}");
    }
}

#[tokio::test]
async fn sto_5_4_an_entry_whose_announcement_is_not_settled_is_read_from_storage() {
    let (_store, index) = three_entries().await;
    let fresh = Fresh {
        unsettled: vec![name("entries/d_sales_overview")],
    };

    let answer = index
        .published(&fresh, &Person::default(), &identifier("d_sales_overview"))
        .unwrap();

    assert_eq!(answer, PublishedAnswer::ReadStorage);
}

#[tokio::test]
async fn sto_5_4_lists_and_used_in_hold_only_what_the_person_may_view() {
    let (_store, index) = three_entries().await;
    let fresh = Fresh::default();
    let person = Person::default();
    let hidden = Person {
        hidden_folders: vec!["f_sales"],
        ..Person::default()
    };
    let panel = identifier("lp_margin_card");

    let every = index.list(&fresh, &person, None).unwrap();
    let in_sales = index
        .list(&fresh, &person, Some(&identifier("f_sales")))
        .unwrap();
    let seen = index.list(&fresh, &hidden, None).unwrap();

    assert_eq!(ids(&every), ["d_draft", "d_sales_overview", "d_trashed"]);
    assert_eq!(ids(&in_sales), ["d_sales_overview", "d_trashed"]);
    assert_eq!(ids(&seen), ["d_draft"]);
    assert_eq!(
        ids(&index.used_in(&fresh, &person, &panel).unwrap()),
        ["d_sales_overview"]
    );
    assert!(index.used_in(&fresh, &hidden, &panel).unwrap().is_empty());
}

#[tokio::test]
async fn con_48_2_an_indexed_entry_holds_its_last_change_and_its_trash() {
    let (_store, index) = three_entries().await;
    let listed = index
        .list(&Fresh::default(), &Person::default(), None)
        .unwrap();
    let trashed = listed
        .iter()
        .find(|entry| entry.id == identifier("d_trashed"))
        .unwrap();
    let trash = trashed.trash.as_ref().unwrap();
    assert_eq!(trash.from, identifier("f_sales"));
    assert_eq!(trash.with, Some(identifier("f_sales")));
    assert_eq!(trashed.changed, dashboard().changed);
    let state = index
        .entry_state(&identifier("d_trashed"))
        .unwrap()
        .unwrap();
    assert_eq!(state.body.contract, "ceyx.entry_state");
    assert!(index.entry_state(&identifier("d_none")).unwrap().is_none());
    let view = index.folder_view(&Fresh::default()).unwrap();
    assert_eq!(view.folders().count(), 0);
}

#[tokio::test]
async fn con_64_5_a_list_finds_what_is_in_a_folder_and_what_left_it_for_the_trash_bin() {
    let (store, index) = three_entries().await;
    let fresh = Fresh::default();
    let person = Person::default();
    let mut moved = entry("d_moved", "Moved", "f_other", &[]);
    moved.trash = Some(EntryStateTrash {
        from: identifier("f_finance"),
        since: dashboard().created.at,
        until: dashboard().created.at,
        with: None,
        by: dashboard().created.by,
    });
    let ports = Ports::new();
    ports
        .state(&store, "entries/d_moved", None, entry_body(&moved))
        .await;
    hand(&index, &store, &[done("entries/d_moved", 1)]).await;

    let found = |folder: Option<&str>| -> Vec<String> {
        let folder = folder.map(identifier);
        let mut found: Vec<FoundEntry> = Vec::new();
        index
            .list_found(&fresh, &person, folder.as_ref(), &mut found)
            .unwrap();
        found
            .iter()
            .map(|entry| entry.head().id.as_str().to_owned())
            .collect()
    };
    assert_eq!(found(Some("f_finance")), ["d_draft", "d_moved"]);
    assert_eq!(found(Some("f_other")), ["d_moved"]);
    assert!(found(Some("f_none")).is_empty());
    assert_eq!(found(None).len(), 4);
    let listed = index
        .list(&fresh, &person, Some(&identifier("f_finance")))
        .unwrap();
    assert_eq!(ids(&listed), ["d_draft"]);
}
