//! The limits of a person's record (CON-19.10): over a count without an "oldest dropped" rule,
//! `CYX_PERSON_TOO_MANY`; nothing over a limit is written.

use std::collections::BTreeMap;

use ceyx_contracts::document::{Identifier, canonical_bytes};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    Identity, Instant, PersonDashboardSideBar, PersonDocument, PersonLayout,
    PersonPreferencesShortcuts, PersonPreferencesSideBar, PersonRecentDashboard, PersonVisit,
    write_person,
};

use super::{Ports, first_record, identifier, identifiers, person_sequence};
use crate::person::{change_person, read_person};
use crate::sequence::tests::fake_store::FakeStore;

/// The most bytes of a person's record (CON-19.10).
const MOST_RECORD_BYTES: usize = 256 * 1024;

/// The outcome of writing `record` as the first record of an empty store, and whether the
/// store holds a step after it.
async fn first_change(record: &PersonDocument) -> (Result<(), Failure>, bool) {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    let on = read_person(&store, &person_sequence()).await.unwrap();
    let outcome = change_person(&ports.writer(&store), &person_sequence(), &on, record)
        .await
        .map(|_| ());
    (outcome, !store.names().is_empty())
}

/// Asserts that `record` is refused with `code` and that nothing is written.
async fn assert_refused(record: &PersonDocument, code: &str) {
    let (outcome, written) = first_change(record).await;
    assert_eq!(outcome.unwrap_err().code_text(), code);
    assert!(!written);
}

/// Asserts that `record` is written.
async fn assert_written(record: &PersonDocument) {
    let (outcome, written) = first_change(record).await;
    outcome.unwrap();
    assert!(written);
}

/// A side bar whose one dashboard has `count` pinned tabs.
fn side_bar_with_pinned_tabs(count: usize) -> PersonPreferencesSideBar {
    let dashboard = PersonDashboardSideBar {
        open_groups: None,
        pinned_tabs: Some(identifiers("t_tab", count)),
    };
    PersonPreferencesSideBar {
        collapsed: None,
        dashboards: Some(BTreeMap::from([(identifier("d_sales"), dashboard)])),
        width: None,
    }
}

/// A map of `count` shortcuts, each of `combination`.
fn shortcuts(count: usize, combination: &str) -> PersonPreferencesShortcuts {
    PersonPreferencesShortcuts {
        map: Some(
            identifiers("c_command", count)
                .into_iter()
                .map(|command| (command, combination.to_owned()))
                .collect(),
        ),
        single_key: None,
    }
}

/// A visit at 09:00 of 10 December 2026, to an invented publication.
fn visit() -> PersonVisit {
    PersonVisit {
        at: Instant::parse("2026-12-10T09:00:00Z").unwrap(),
        publication: Identity::parse(&format!("sha256:{}", "ab".repeat(32))).unwrap(),
    }
}

/// `count` recent dashboards.
fn recents(count: usize) -> Vec<PersonRecentDashboard> {
    identifiers("d_recent", count)
        .into_iter()
        .map(|id| PersonRecentDashboard {
            current_visit: visit(),
            id,
            left_at: None,
            previous_visit: None,
        })
        .collect()
}

/// 500 favorites are written; the 501st is `CYX_PERSON_TOO_MANY`.
#[tokio::test]
async fn con_19_10_more_than_500_favorites_are_too_many() {
    let mut record = first_record();
    record.favorites = Some(identifiers("d_favorite", 500));
    assert_written(&record).await;
    record.favorites = Some(identifiers("d_favorite", 501));
    assert_refused(&record, "CYX_PERSON_TOO_MANY").await;
}

/// 20 pinned items are written; the 21st is `CYX_PERSON_TOO_MANY`.
#[tokio::test]
async fn con_19_10_more_than_20_pinned_items_are_too_many() {
    let mut record = first_record();
    record.pinned = Some(identifiers("d_pinned", 20));
    assert_written(&record).await;
    record.pinned = Some(identifiers("d_pinned", 21));
    assert_refused(&record, "CYX_PERSON_TOO_MANY").await;
}

/// 10 pinned tabs of one dashboard are written; the 11th is `CYX_PERSON_TOO_MANY`.
#[tokio::test]
async fn con_19_10_more_than_10_pinned_tabs_of_a_dashboard_are_too_many() {
    let mut record = first_record();
    record.preferences.side_bar = Some(side_bar_with_pinned_tabs(10));
    assert_written(&record).await;
    record.preferences.side_bar = Some(side_bar_with_pinned_tabs(11));
    assert_refused(&record, "CYX_PERSON_TOO_MANY").await;
}

/// 200 shortcuts are written; the 201st is `CYX_PERSON_TOO_MANY`: the map has no "oldest
/// dropped" rule.
#[tokio::test]
async fn con_19_10_more_than_200_shortcuts_are_too_many() {
    let mut record = first_record();
    record.preferences.shortcuts = Some(shortcuts(200, "Ctrl+K"));
    assert_written(&record).await;
    record.preferences.shortcuts = Some(shortcuts(201, "Ctrl+K"));
    assert_refused(&record, "CYX_PERSON_TOO_MANY").await;
}

/// A count that has an "oldest dropped" rule is never answered with `CYX_PERSON_TOO_MANY`:
/// dropping the oldest is its caller's, and a record still over it is not written.
#[tokio::test]
async fn con_19_10_a_count_with_an_oldest_dropped_rule_is_not_too_many() {
    let mut record = first_record();
    record.recent = Some(recents(50));
    assert_written(&record).await;
    record.recent = Some(recents(51));
    assert_refused(&record, "CYX_INTERNAL").await;
    let mut record = first_record();
    let layouts = |count| {
        identifiers("d_dashboard", count)
            .into_iter()
            .map(|id| (id, PersonLayout::Pages))
            .collect()
    };
    record.preferences.navigation = Some(layouts(200));
    assert_written(&record).await;
    record.preferences.navigation = Some(layouts(201));
    assert_refused(&record, "CYX_INTERNAL").await;
}

/// The longest identifier: 64 characters that start with `prefix` and end with `index`.
fn long_identifier(prefix: &str, index: usize) -> Identifier {
    let suffix = format!("_{index:04}");
    let filler = "x".repeat(64 - prefix.len() - suffix.len());
    identifier(&format!("{prefix}{filler}{suffix}"))
}

/// A record within every count of CON-19.5 and CON-19.6, each list and map full of the longest
/// identifiers, whose canonical form is over 256 KiB.
fn record_over_the_size() -> PersonDocument {
    let mut record = first_record();
    record.id.issuer = "\u{1F600}".repeat(2000);
    record.favorites = Some((0..500).map(|index| long_identifier("f", index)).collect());
    let dashboards = (0..200)
        .map(|index| {
            let tabs = (0..10).map(|tab| long_identifier("t", tab)).collect();
            let side_bar = PersonDashboardSideBar {
                open_groups: None,
                pinned_tabs: Some(tabs),
            };
            (long_identifier("d", index), side_bar)
        })
        .collect();
    record.preferences.side_bar = Some(PersonPreferencesSideBar {
        collapsed: None,
        dashboards: Some(dashboards),
        width: None,
    });
    let map = (0..200)
        .map(|index| (long_identifier("c", index), "\u{1F600}".repeat(40)))
        .collect();
    record.preferences.shortcuts = Some(PersonPreferencesShortcuts {
        map: Some(map),
        single_key: None,
    });
    let layouts = (0..200)
        .map(|index| (long_identifier("n", index), PersonLayout::LongPage))
        .collect();
    record.preferences.navigation = Some(layouts);
    let recent = (0..50)
        .map(|index| PersonRecentDashboard {
            current_visit: visit(),
            id: long_identifier("r", index),
            left_at: Some("\u{1F600}".repeat(64)),
            previous_visit: Some(visit()),
        })
        .collect();
    record.recent = Some(recent);
    record
}

/// A record within its counts but over 256 KiB is `CYX_CON_LIMIT`, and is not written.
#[tokio::test]
async fn con_19_10_a_record_over_256_kib_is_over_the_limit() {
    let record = record_over_the_size();
    assert!(canonical_bytes(&write_person(&record)).len() > MOST_RECORD_BYTES);
    assert_refused(&record, "CYX_CON_LIMIT").await;
}
