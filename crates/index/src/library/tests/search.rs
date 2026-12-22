//! Search in the index (STO-5.12, CON-16.5, CON-16.15, CNV-4.1).

use std::collections::BTreeSet;

use super::super::{FoundEntry, LibraryIndex, SEARCH_PAGE, SearchQuery};
use super::{
    Fresh, MemoryStore, Person, Ports, dashboard, done, entry, entry_body, hand, identifier, ids,
};

/// The index of a test holding the example dashboard.
async fn the_dashboard() -> LibraryIndex {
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
    index
}

/// The ids of the entries `index` finds for `query`, for `person`, with no catalog item.
fn found(index: &LibraryIndex, person: &Person, query: &str) -> Vec<String> {
    let query = SearchQuery::new(query).unwrap();
    let page = index
        .search(&Fresh::default(), person, &query, &BTreeSet::new(), None)
        .unwrap();
    ids(&page.entries).into_iter().map(str::to_owned).collect()
}

#[tokio::test]
async fn sto_5_12_search_finds_part_of_a_name_a_description_a_tag_or_a_search_text() {
    let index = the_dashboard().await;
    let person = Person::default();

    for query in [
        "overv",
        "by region and",
        "monthly",
        "channels",
        "revenue by",
    ] {
        assert_eq!(
            found(&index, &person, query),
            ["d_sales_overview"],
            "{query}"
        );
    }
    assert!(found(&index, &person, "forecast").is_empty());
}

#[tokio::test]
async fn sto_5_12_search_compares_texts_in_the_search_form_of_the_text_door() {
    let index = the_dashboard().await;
    let person = Person::default();

    assert_eq!(found(&index, &person, "REGIÓN"), ["d_sales_overview"]);
    assert_eq!(found(&index, &person, "ｓａｌｅｓ"), ["d_sales_overview"]);
    assert!(found(&index, &person, "Reñion").is_empty());
    assert!(SearchQuery::new("").is_none());
}

#[tokio::test]
async fn sto_5_12_a_query_shorter_than_a_trigram_is_compared_with_every_text() {
    let index = the_dashboard().await;

    assert_eq!(
        found(&index, &Person::default(), "ov"),
        ["d_sales_overview"]
    );
    assert!(found(&index, &Person::default(), "zq").is_empty());
}

#[tokio::test]
async fn sto_5_12_a_word_of_the_body_of_a_text_block_is_not_found() {
    let (store, ports, index) = (MemoryStore::default(), Ports::new(), LibraryIndex::new());
    let document = entry("d_a", "Notes", "f_sales", &["Summary"]);
    ports
        .state(&store, "entries/d_a", None, entry_body(&document))
        .await;
    hand(&index, &store, &[done("entries/d_a", 1)]).await;

    assert!(found(&index, &Person::default(), "quarterly commentary").is_empty());
    assert_eq!(found(&index, &Person::default(), "summary"), ["d_a"]);
}

#[tokio::test]
async fn sto_5_12_three_hundred_matches_give_pages_of_two_hundred() {
    let (store, ports, index) = (MemoryStore::default(), Ports::new(), LibraryIndex::new());
    let mut records = Vec::new();
    for number in 0..300 {
        let id = format!("d_{number:03}");
        let document = entry(&id, &format!("Sales {number}"), "f_sales", &[]);
        let sequence = format!("entries/{id}");
        ports
            .state(&store, &sequence, None, entry_body(&document))
            .await;
        records.push(done(&sequence, 1));
    }
    hand(&index, &store, &records).await;
    let query = SearchQuery::new("sales").unwrap();
    let (fresh, person, catalog) = (Fresh::default(), Person::default(), BTreeSet::new());

    let first = index
        .search(&fresh, &person, &query, &catalog, None)
        .unwrap();
    let last = first.entries.last().map(|entry| entry.id.clone()).unwrap();
    let second = index
        .search(&fresh, &person, &query, &catalog, Some(&last))
        .unwrap();

    assert_eq!((first.entries.len(), first.more), (SEARCH_PAGE, true));
    assert_eq!((second.entries.len(), second.more), (100, false));
    assert_eq!(second.entries[0].id, identifier("d_200"));
}

#[tokio::test]
async fn sto_5_12_a_match_counts_only_on_what_the_person_may_find() {
    let index = the_dashboard().await;
    let (fresh, query) = (Fresh::default(), SearchQuery::new("margin").unwrap());
    let removed = Person {
        removed_texts: vec![2],
        ..Person::default()
    };
    let hidden = Person {
        hidden_folders: vec!["f_sales"],
        ..Person::default()
    };
    let in_catalog = BTreeSet::from(["sales.region".to_owned()]);

    let by_catalog = index
        .search(&fresh, &Person::default(), &query, &in_catalog, None)
        .unwrap();
    let without = index
        .search(&fresh, &Person::default(), &query, &BTreeSet::new(), None)
        .unwrap();
    let not_viewed = index
        .search(&fresh, &hidden, &query, &in_catalog, None)
        .unwrap();

    assert_eq!(ids(&by_catalog.entries), ["d_sales_overview"]);
    assert!(without.entries.is_empty());
    assert!(not_viewed.entries.is_empty());
    assert!(found(&index, &removed, "revenue by region").is_empty());
    assert_eq!(found(&index, &removed, "channels"), ["d_sales_overview"]);
}

#[tokio::test]
async fn sto_5_12_a_renamed_entry_is_found_only_by_its_new_name() {
    let (store, ports, index) = (MemoryStore::default(), Ports::new(), LibraryIndex::new());
    let first = ports
        .state(
            &store,
            "entries/d_a",
            None,
            entry_body(&entry("d_a", "Forecast", "f_sales", &[])),
        )
        .await;
    ports
        .state(
            &store,
            "entries/d_a",
            Some(&first),
            entry_body(&entry("d_a", "Budget", "f_sales", &[])),
        )
        .await;
    hand(&index, &store, &[done("entries/d_a", 1)]).await;

    assert!(found(&index, &Person::default(), "forecast").is_empty());
    assert_eq!(found(&index, &Person::default(), "budget"), ["d_a"]);
}

#[tokio::test]
async fn sto_5_12_an_entry_that_changes_among_others_is_found_only_by_what_it_holds_now() {
    let (store, ports, index) = (MemoryStore::default(), Ports::new(), LibraryIndex::new());
    let mut firsts = Vec::new();
    for id in ["d_a", "d_b", "d_c"] {
        let document = entry(id, "Forecast by region", "f_sales", &["Summary"]);
        let sequence = format!("entries/{id}");
        let step = ports
            .state(&store, &sequence, None, entry_body(&document))
            .await;
        hand(&index, &store, &[done(&sequence, 1)]).await;
        firsts.push(step);
    }
    let renamed = entry("d_b", "Budget by region", "f_sales", &["Summary"]);
    ports
        .state(
            &store,
            "entries/d_b",
            Some(&firsts[1]),
            entry_body(&renamed),
        )
        .await;
    ports.remove(&store, "entries/d_a", &firsts[0]).await;
    hand(
        &index,
        &store,
        &[done("entries/d_b", 2), done("entries/d_a", 2)],
    )
    .await;
    // The number d_a left is taken by d_0.
    let new = entry("d_0", "Budget", "f_sales", &[]);
    ports
        .state(&store, "entries/d_0", None, entry_body(&new))
        .await;
    hand(&index, &store, &[done("entries/d_0", 1)]).await;

    let person = Person::default();
    assert_eq!(found(&index, &person, "forecast"), ["d_c"]);
    assert_eq!(found(&index, &person, "budget"), ["d_0", "d_b"]);
    assert_eq!(found(&index, &person, "region"), ["d_b", "d_c"]);
    assert_eq!(found(&index, &person, "summary"), ["d_b", "d_c"]);
}

#[tokio::test]
async fn con_65_1_a_search_whole_finds_what_its_pages_find() {
    let index = the_dashboard().await;
    let (fresh, person) = (Fresh::default(), Person::default());
    for (query, catalog) in [
        ("sales", None),
        ("forecast", None),
        ("forecast", Some("sales.region")),
        ("ov", None),
    ] {
        let query = SearchQuery::new(query).unwrap();
        let catalog: BTreeSet<String> = catalog.into_iter().map(str::to_owned).collect();
        let page = index
            .search(&fresh, &person, &query, &catalog, None)
            .unwrap();
        let mut whole: Vec<FoundEntry> = Vec::new();
        index
            .search_found(&fresh, &person, (&query, &catalog), &mut whole)
            .unwrap();
        let mut whole: Vec<&str> = whole.iter().map(|entry| entry.head().id.as_str()).collect();
        whole.sort_unstable();
        assert_eq!(whole, ids(&page.entries));
    }
}
