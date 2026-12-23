//! The lists and search of entries from the index (CON-16.4, CON-64.5, CON-65; test cases 4,
//! 12, 13 and 14 of library-and-access and library-requests).

use ceyx_index::library::{LibraryIndex, SearchQuery};
use ceyx_roles::Level;
use ceyx_text::collation::{Collation, InterfaceLanguage};

use super::{Fresh, act, dashboard, folder, id, index, seed};
use crate::entry::{
    EntryChange, ListFilter, ListOrder, ListPage, ListViewer, Listed, list_entries, search_entries,
};
use crate::folder::tests::{Someone, World};

/// The `id`s of `listed`.
fn ids(listed: &[Listed]) -> Vec<&str> {
    listed
        .iter()
        .map(|item| item.document.id.as_str())
        .collect()
}

/// More entries than a test has.
const EVERY: ListPage<'static> = ListPage {
    after: None,
    limit: 1_000,
};

/// The collation of the tests.
fn english() -> Collation {
    Collation::of(InterfaceLanguage::English).unwrap()
}

/// Every entry `viewer` lists with `filter` in `order`.
fn every_listed(
    index: &LibraryIndex,
    viewer: &ListViewer<'_>,
    filter: &ListFilter,
    order: ListOrder,
) -> Vec<Listed> {
    let page = list_entries((index, &Fresh), viewer, filter, (order, &english()), EVERY);
    page.unwrap().entries
}

/// Every entry `viewer` finds with `query`.
fn searched(index: &LibraryIndex, viewer: &ListViewer<'_>, query: &SearchQuery) -> Vec<Listed> {
    let page = search_entries((index, &Fresh), viewer, query, None, &english(), EVERY);
    page.unwrap().entries
}

#[tokio::test]
async fn con_16_4_case_4_a_list_holds_only_what_the_person_may_view_by_name() {
    let world = World::new().await;
    let sales = folder(&world, "Sales", &[("bi-readers", Level::View)]).await;
    let hidden = folder(&world, "Board", &[]).await;
    let admin = Someone::administrator();
    seed(&world, &dashboard("d_b", "beta", &sales, &admin)).await;
    seed(&world, &dashboard("d_a", "Alpha", &sales, &admin)).await;
    seed(&world, &dashboard("d_c", "Secret", &hidden, &admin)).await;
    let index = index(&world).await;
    let reader = Someone::reader("rui", &["bi-readers"]);
    let viewer = ListViewer::new(reader.asker(), world.roles, &index, &Fresh).unwrap();
    let filter = ListFilter {
        folder: None,
        kind: None,
        trash: false,
    };
    let listed = every_listed(&index, &viewer, &filter, ListOrder::Name);
    assert_eq!(ids(&listed), ["d_a", "d_b"]);
    let in_sales = ListFilter {
        folder: Some(sales),
        ..filter
    };
    let listed = every_listed(&index, &viewer, &in_sales, ListOrder::Changed);
    assert_eq!(ids(&listed), ["d_a", "d_b"]);
}

#[tokio::test]
async fn con_64_5_case_12_the_trash_bin_lists_only_what_came_from_the_folder() {
    let world = World::new().await;
    let sales = folder(&world, "Sales", &[]).await;
    let finance = folder(&world, "Finance", &[]).await;
    let admin = Someone::administrator();
    seed(&world, &dashboard("d_a", "Margin", &sales, &admin)).await;
    seed(&world, &dashboard("d_b", "Costs", &finance, &admin)).await;
    seed(&world, &dashboard("d_c", "Kept", &sales, &admin)).await;
    act(&world, &admin, &id("d_a"), EntryChange::Delete)
        .await
        .unwrap();
    act(&world, &admin, &id("d_b"), EntryChange::Delete)
        .await
        .unwrap();
    let index = index(&world).await;
    let viewer = ListViewer::new(admin.asker(), world.roles, &index, &Fresh).unwrap();
    let filter = ListFilter {
        folder: Some(sales),
        kind: None,
        trash: true,
    };
    let listed = every_listed(&index, &viewer, &filter, ListOrder::Name);
    assert_eq!(ids(&listed), ["d_a"]);
    assert!(listed[0].document.trash.is_some());
}

#[tokio::test]
async fn con_65_2_case_14_search_finds_nothing_in_the_trash_bin() {
    let world = World::new().await;
    let sales = folder(&world, "Sales", &[]).await;
    let admin = Someone::administrator();
    seed(&world, &dashboard("d_a", "Margin by month", &sales, &admin)).await;
    seed(
        &world,
        &dashboard("d_b", "Margin by region", &sales, &admin),
    )
    .await;
    act(&world, &admin, &id("d_b"), EntryChange::Delete)
        .await
        .unwrap();
    let index = index(&world).await;
    let viewer = ListViewer::new(admin.asker(), world.roles, &index, &Fresh).unwrap();
    let query = SearchQuery::new("margin").unwrap();
    let found = searched(&index, &viewer, &query);
    assert_eq!(ids(&found), ["d_a"]);
}

#[tokio::test]
async fn con_16_15_a_search_by_the_name_of_a_metric_finds_nothing_without_the_catalog() {
    let world = World::new().await;
    let sales = folder(&world, "Sales", &[]).await;
    let admin = Someone::administrator();
    let mut state = dashboard("d_a", "Margin", &sales, &admin);
    state.search = Some(ceyx_contracts::generated::EntryStateSearch {
        catalog: Some(vec![
            ceyx_contracts::generated::EntryStateSearchCatalogItem {
                id: None,
                reference: "GROSS_REVENUE".to_owned(),
            },
        ]),
        texts: None,
    });
    seed(&world, &state).await;
    let index = index(&world).await;
    let viewer = ListViewer::new(admin.asker(), world.roles, &index, &Fresh).unwrap();
    let query = SearchQuery::new("gross_revenue").unwrap();
    let found = searched(&index, &viewer, &query);
    assert!(
        found.is_empty(),
        "the catalog of the person enters with CON-16.15 in 0.5.0"
    );
}

#[tokio::test]
async fn con_65_1_a_search_reads_every_page_of_the_index_and_texts_need_edit() {
    let world = World::new().await;
    let sales = folder(&world, "Sales", &[]).await;
    let admin = Someone::administrator();
    for number in 0..=ceyx_index::library::SEARCH_PAGE {
        let entry = format!("d_{number:03}");
        let name = format!("Margin {number:03}");
        seed(&world, &dashboard(&entry, &name, &sales, &admin)).await;
    }
    let mut texts = dashboard("d_texts", "Revenue", &sales, &admin);
    texts.search = Some(ceyx_contracts::generated::EntryStateSearch {
        catalog: None,
        texts: Some(vec!["Summary".to_owned()]),
    });
    seed(&world, &texts).await;
    let index = index(&world).await;
    let viewer = ListViewer::new(admin.asker(), world.roles, &index, &Fresh).unwrap();
    let query = SearchQuery::new("margin").unwrap();
    let found = searched(&index, &viewer, &query);
    assert_eq!(found.len(), ceyx_index::library::SEARCH_PAGE + 1);
    let query = SearchQuery::new("summary").unwrap();
    let found = searched(&index, &viewer, &query);
    assert!(found.is_empty(), "`edit` comes with 0.10.0 (RDM-4.1)");
}

#[tokio::test]
async fn con_31_3_the_pages_of_a_list_are_the_whole_list_in_its_order() {
    let world = World::new().await;
    let sales = folder(&world, "Sales", &[]).await;
    let admin = Someone::administrator();
    let finance = folder(&world, "Finance", &[]).await;
    // Names in no order, two of them the same in two folders: ties go by `id`.
    for (number, name) in ["Tau", "beta", "Same", "Same", "alpha", "Eta", "Zeta"]
        .iter()
        .enumerate()
    {
        let entry = format!("d_{}", 9 - number);
        let folder = if number % 2 == 0 { &sales } else { &finance };
        seed(&world, &dashboard(&entry, name, folder, &admin)).await;
    }
    let index = index(&world).await;
    let viewer = ListViewer::new(admin.asker(), world.roles, &index, &Fresh).unwrap();
    let filter = ListFilter {
        folder: None,
        kind: None,
        trash: false,
    };
    for order in [ListOrder::Name, ListOrder::Changed] {
        let whole = every_listed(&index, &viewer, &filter, order);
        assert_eq!(whole.len(), 7);
        for limit in 1..=8 {
            let mut pages: Vec<Listed> = Vec::new();
            loop {
                let last = pages.last().cloned();
                let after = last
                    .as_ref()
                    .map(|last| (last.key.as_str(), last.document.id.as_str()));
                let page = list_entries(
                    (&index, &Fresh),
                    &viewer,
                    &filter,
                    (order, &english()),
                    ListPage { after, limit },
                )
                .unwrap();
                assert!(page.entries.len() == limit || !page.more);
                pages.extend(page.entries);
                if !page.more {
                    break;
                }
            }
            assert_eq!(pages, whole, "{order:?}, {limit} by {limit}");
        }
    }
}

/// Writes an entry in a folder with a grant, in one without, in two folders below each and in two
/// below the personal folder of `author`, and one in a folder that adds a grant of its own.
async fn entries_at_every_depth(world: &World, author: &Someone) {
    let admin = Someone::administrator();
    let top = folder(world, "Top", &[("bi-readers", Level::View)]).await;
    let closed = folder(world, "Closed", &[]).await;
    let own = crate::folder::personal_folder_id(&author.owner()).unwrap();
    let mut every = vec![("d_top", top.clone()), ("d_closed", closed.clone())];
    for (who, name, above) in [
        (&admin, "d_below_top", &top),
        (&admin, "d_below_closed", &closed),
        (author, "d_below_own", &own),
    ] {
        let below = world.create(who, Some(above), "Below").await;
        every.push((name, world.create(who, Some(&below), "Deep").await));
    }
    let granted = world.create(&admin, Some(&closed), "Granted").await;
    crate::folder::tests::grants::grant(world, &granted, &[("bi-readers", Level::Edit)]).await;
    every.push(("d_granted", granted));
    for (entry, place) in &every {
        seed(world, &dashboard(entry, entry, place, &admin)).await;
    }
}

#[tokio::test]
async fn rol_3_3_an_entry_far_below_a_grant_is_listed_as_the_entries_of_the_folder_that_gives_it() {
    let world = World::new().await;
    let admin = Someone::administrator();
    let author = Someone::author("ana", &["bi-authors"]);
    entries_at_every_depth(&world, &author).await;
    let index = index(&world).await;
    let filter = ListFilter {
        folder: None,
        kind: None,
        trash: false,
    };
    let reader = Someone::reader("rui", &["bi-readers"]);
    for (person, seen) in [
        (&reader, &["d_below_top", "d_granted", "d_top"][..]),
        (&author, &["d_below_own"]),
        (
            &admin,
            &[
                "d_below_closed",
                "d_below_top",
                "d_closed",
                "d_granted",
                "d_top",
            ],
        ),
    ] {
        let viewer = ListViewer::new(person.asker(), world.roles, &index, &Fresh).unwrap();
        let entries = every_listed(&index, &viewer, &filter, ListOrder::Name);
        assert_eq!(ids(&entries), seen);
        // The `may` listed is the one the entry is read with from storage.
        for listed in &entries {
            let read = super::read(&world, person, &listed.document.id)
                .await
                .unwrap();
            assert_eq!(listed.document.may, read.may);
        }
    }
}
