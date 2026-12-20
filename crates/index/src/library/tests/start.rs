//! The library built from storage alone (STO-5.16).

use super::super::{LibraryIndex, TextNameForm};
use super::{
    Fresh, MemoryStore, Person, Ports, dashboard, done, entry, entry_body, grants_body, hand, ids,
};

/// Writes the entries, folder and grants of a test in `store`, and the records that announce
/// them.
pub(crate) async fn library_in(
    store: &MemoryStore,
    ports: &Ports,
) -> Vec<ceyx_storage::feed::FeedRecord> {
    ports
        .state(
            store,
            "entries/d_sales_overview",
            None,
            entry_body(&dashboard()),
        )
        .await;
    let first = ports
        .state(
            store,
            "entries/d_a",
            None,
            entry_body(&entry("d_a", "Sales", "f_sales", &[])),
        )
        .await;
    ports
        .state(
            store,
            "entries/d_a",
            Some(&first),
            entry_body(&entry("d_a", "Margins", "f_sales", &[])),
        )
        .await;
    let removed = ports
        .state(
            store,
            "entries/d_gone",
            None,
            entry_body(&entry("d_gone", "Gone", "f_sales", &[])),
        )
        .await;
    ports.remove(store, "entries/d_gone", &removed).await;
    ports.folder(store, "f_sales", "Sales").await;
    ports
        .state(store, "grants/f_sales", None, grants_body())
        .await;
    vec![
        done("entries/d_sales_overview", 1),
        done("entries/d_a", 1),
        done("entries/d_a", 2),
        done("entries/d_gone", 1),
        done("entries/d_gone", 2),
        done("folders", 1),
        done("grants/f_sales", 1),
    ]
}

#[tokio::test]
async fn sto_5_16_without_a_snapshot_the_index_is_built_from_storage_as_from_the_feeds() {
    let (store, ports) = (MemoryStore::default(), Ports::new());
    let records = library_in(&store, &ports).await;
    let (from_feeds, rebuilt) = (LibraryIndex::new(), LibraryIndex::new());
    hand(&from_feeds, &store, &records).await;

    rebuilt
        .rebuild(&store, &TextNameForm::new().unwrap())
        .await
        .unwrap();

    assert_eq!(rebuilt.states().unwrap(), from_feeds.states().unwrap());
    let listed = rebuilt
        .list(&Fresh::default(), &Person::default(), None)
        .unwrap();
    assert_eq!(ids(&listed), ["d_a", "d_sales_overview"]);
    assert_eq!(listed[0].name, "Margins");
    assert_eq!(
        rebuilt.memory_bytes().unwrap(),
        from_feeds.memory_bytes().unwrap()
    );
}
