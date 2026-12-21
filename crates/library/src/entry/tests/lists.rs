//! The lists and search of entries from the index (CON-16.4, CON-64.5, CON-65; test cases 4,
//! 12, 13 and 14 of library-and-access and library-requests).

use ceyx_index::library::SearchQuery;
use ceyx_roles::Level;
use ceyx_text::collation::{Collation, InterfaceLanguage};

use super::{Fresh, act, dashboard, folder, id, index, seed};
use crate::entry::{EntryChange, ListFilter, ListOrder, ListViewer, list_entries, search_entries};
use crate::folder::tests::{Someone, World};

/// The `id`s of `listed`.
fn ids(listed: &[crate::entry::Listed]) -> Vec<&str> {
    listed
        .iter()
        .map(|item| item.document.id.as_str())
        .collect()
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
    let collation = Collation::of(InterfaceLanguage::English).unwrap();
    let filter = ListFilter {
        folder: None,
        kind: None,
        trash: false,
    };
    let listed = list_entries(
        &index,
        &Fresh,
        &viewer,
        &filter,
        ListOrder::Name,
        &collation,
    )
    .unwrap();
    assert_eq!(ids(&listed), ["d_a", "d_b"]);
    let in_sales = ListFilter {
        folder: Some(sales),
        ..filter
    };
    let listed = list_entries(
        &index,
        &Fresh,
        &viewer,
        &in_sales,
        ListOrder::Changed,
        &collation,
    )
    .unwrap();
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
    let collation = Collation::of(InterfaceLanguage::English).unwrap();
    let filter = ListFilter {
        folder: Some(sales),
        kind: None,
        trash: true,
    };
    let listed = list_entries(
        &index,
        &Fresh,
        &viewer,
        &filter,
        ListOrder::Name,
        &collation,
    )
    .unwrap();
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
    let collation = Collation::of(InterfaceLanguage::English).unwrap();
    let query = SearchQuery::new("margin").unwrap();
    let found = search_entries(&index, &Fresh, &viewer, &query, None, &collation).unwrap();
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
    let collation = Collation::of(InterfaceLanguage::English).unwrap();
    let query = SearchQuery::new("gross_revenue").unwrap();
    let found = search_entries(&index, &Fresh, &viewer, &query, None, &collation).unwrap();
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
    let collation = Collation::of(InterfaceLanguage::English).unwrap();
    let query = SearchQuery::new("margin").unwrap();
    let found = search_entries(&index, &Fresh, &viewer, &query, None, &collation).unwrap();
    assert_eq!(found.len(), ceyx_index::library::SEARCH_PAGE + 1);
    let query = SearchQuery::new("summary").unwrap();
    let found = search_entries(&index, &Fresh, &viewer, &query, None, &collation).unwrap();
    assert!(found.is_empty(), "`edit` comes with 0.10.0 (RDM-4.1)");
}
