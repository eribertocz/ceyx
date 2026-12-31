//! The names of the model in a search, and the broken references of an entry: each person learns
//! only of their own catalog (CON-16.15, CON-16.16, ROL-1.6, PRI-8).

use ceyx_contracts::generated::{
    EntryStateDocument, EntryStatePublished, EntryStateSearch, EntryStateSearchCatalogItem,
};
use ceyx_index::library::{CatalogItems, LibraryIndex, Search, SearchQuery};
use ceyx_roles::{Action, Actions, Level};
use ceyx_text::collation::{Collation, InterfaceLanguage};

use super::{Fresh, dashboard, folder, index, seed};
use crate::entry::{ListPage, ListViewer, ListedPage, model_state, search_entries};
use crate::folder::tests::{Someone, World};

/// `state`, which uses `items` and has the texts `texts`, published or not.
fn using(
    mut state: EntryStateDocument,
    items: &[(&str, Option<&str>)],
    texts: &[&str],
    is_published: bool,
) -> EntryStateDocument {
    let items = items
        .iter()
        .map(|(reference, id)| EntryStateSearchCatalogItem {
            id: id.map(str::to_owned),
            reference: (*reference).to_owned(),
        });
    state.search = Some(EntryStateSearch {
        catalog: Some(items.collect()),
        texts: Some(texts.iter().map(|text| (*text).to_owned()).collect()),
    });
    state.published = is_published.then(|| EntryStatePublished {
        at: state.created.at.clone(),
        by: state.created.by.clone(),
        content: state.first_version.clone(),
        note: None,
    });
    state
}

/// The items `references`, without `id`.
fn items(references: &[&str]) -> CatalogItems {
    CatalogItems::new(references.iter().map(|reference| (*reference, None)))
}

/// The first page, of at most `limit` entries, that `who` finds for `query`, the items of their
/// catalog it names being `named`.
fn found(
    (world, index): (&World, &LibraryIndex),
    who: &Someone,
    (query, named): (&str, &CatalogItems),
    limit: usize,
) -> ListedPage {
    let viewer = ListViewer::new(who.asker(), world.roles, index, &Fresh).unwrap();
    let query = SearchQuery::new(query).unwrap();
    let search = Search {
        query: &query,
        named,
    };
    let collation = Collation::of(InterfaceLanguage::English).unwrap();
    let page = ListPage { after: None, limit };
    search_entries((index, &Fresh), &viewer, search, None, &collation, page).unwrap()
}

/// The `id`s of `page`.
fn ids(page: &ListedPage) -> Vec<&str> {
    let entries = page.entries.iter();
    entries.map(|item| item.document.id.as_str()).collect()
}

#[tokio::test]
async fn con_16_15_case_3_a_metric_finds_a_dashboard_only_for_who_has_it() {
    let world = World::new().await;
    let sales = folder(&world, "Sales", &[("bi-readers", Level::View)]).await;
    let admin = Someone::administrator();
    let state = dashboard("d_a", "Overview", &sales, &admin);
    seed(&world, &using(state, &[("MARGIN", None)], &[], true)).await;
    let index = index(&world).await;
    let reader = Someone::reader("rui", &["bi-readers"]);
    let at = (&world, &index);

    assert!(ids(&found(at, &reader, ("margin", &items(&[])), 9)).is_empty());
    assert_eq!(
        ids(&found(at, &reader, ("margin", &items(&["MARGIN"])), 9)),
        ["d_a"]
    );
}

#[tokio::test]
async fn con_16_15_rol_1_6_two_people_of_one_role_learn_nothing_of_what_the_other_sees() {
    let world = World::new().await;
    let sales = folder(&world, "Sales", &[("bi-readers", Level::View)]).await;
    let admin = Someone::administrator();
    // The word is in the names of the first and the third; the second only uses the metric.
    for (id, name, used) in [
        ("d_1", "Margin by month", "SALES"),
        ("d_2", "Kept between them", "MARGIN"),
        ("d_3", "Margin by region", "SALES"),
    ] {
        let state = dashboard(id, name, &sales, &admin);
        seed(&world, &using(state, &[(used, None)], &[], true)).await;
    }
    let index = index(&world).await;
    let at = (&world, &index);
    let has_it = Someone::reader("rui", &["bi-readers"]);
    let has_not = Someone::reader("eva", &["bi-readers"]);

    let whole = found(at, &has_it, ("margin", &items(&["MARGIN"])), 2);
    assert_eq!((ids(&whole), whole.more), (vec!["d_2", "d_1"], true));
    let part = found(at, &has_not, ("margin", &items(&[])), 2);
    assert_eq!(
        (ids(&part), part.more),
        (vec!["d_1", "d_3"], false),
        "neither the order nor the count says that there was one more"
    );
}

#[tokio::test]
async fn con_16_15_rol_4_2_titles_of_a_published_dashboard_count_for_everyone_with_view() {
    let world = World::new().await;
    let sales = folder(&world, "Sales", &[("bi-readers", Level::View)]).await;
    let admin = Someone::administrator();
    let used = [("MARGIN", None)];
    let published = dashboard("d_published", "First", &sales, &admin);
    seed(&world, &using(published, &used, &["Margin card"], true)).await;
    let draft = dashboard("d_draft", "Second", &sales, &admin);
    seed(&world, &using(draft, &used, &["Margin card"], false)).await;
    let index = index(&world).await;
    let at = (&world, &index);
    let reader = Someone::reader("rui", &["bi-readers"]);

    for named in [items(&[]), items(&["MARGIN"])] {
        assert_eq!(
            ids(&found(at, &reader, ("margin", &named), 9)),
            ["d_published"],
            "what a draft holds is not told to who does not receive it (CON-65.2)"
        );
    }
}

#[test]
fn con_16_16_case_5_each_author_counts_what_their_own_catalog_lacks() {
    let admin = Someone::administrator();
    let state = dashboard("d_a", "Overview", &super::id("f_sales"), &admin);
    let used = [
        ("SALES", None),
        ("COST", Some("m_2")),
        ("GONE", None),
        ("GONE", None),
    ];
    let state = using(state, &used, &[], true);
    let author = Actions::of([Action::View, Action::Edit]);
    let broken = |catalog: &CatalogItems, may: &Actions, state: &EntryStateDocument| {
        let counted = model_state(state, may, catalog).unwrap();
        counted.map(|state| state.broken.get())
    };
    let all = CatalogItems::new([("SALES", None), ("RENAMED", Some("m_2"))]);

    assert_eq!(broken(&all, &author, &state), Some(1));
    assert_eq!(broken(&items(&["SALES"]), &author, &state), Some(2));
    assert_eq!(broken(&items(&[]), &author, &state), Some(3));
    let reader = Actions::of([Action::View]);
    assert_eq!(broken(&all, &reader, &state), None);
    let mut draft = state;
    draft.published = None;
    assert_eq!(broken(&all, &author, &draft), None);
}

#[tokio::test]
async fn con_16_16_no_entry_of_this_version_tells_of_broken_references() {
    let world = World::new().await;
    let sales = folder(&world, "Sales", &[]).await;
    let admin = Someone::administrator();
    let state = dashboard("d_a", "Overview", &sales, &admin);
    let state = using(state, &[("GONE", None)], &[], true);
    seed(&world, &state).await;
    let read = super::read(&world, &admin, &state.id).await.unwrap();
    assert!(read.model_state.is_none());
}
