//! The counts of a person's record (CON-19.5, CON-19.6, CON-19.10).

use std::collections::BTreeMap;

use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::PersonDocument;

/// The most favorites (CON-19.5).
const MOST_FAVORITES: usize = 500;

/// The most items pinned to the side bar of the application (CON-19.5).
const MOST_PINNED: usize = 20;

/// The most pinned tabs of one dashboard (CON-19.6).
const MOST_PINNED_TABS: usize = 10;

/// The most shortcuts of the map (CON-19.6).
const MOST_SHORTCUTS: usize = 200;

/// The most recent dashboards, the oldest dropped (CON-19.5).
const MOST_RECENTS: usize = 200;

/// The most dashboards with a layout of their own, the oldest dropped (CON-19.6).
const MOST_NAVIGATIONS: usize = 200;

/// The most dashboards of the side bar, the oldest dropped (CON-19.6).
const MOST_SIDE_BAR_DASHBOARDS: usize = 200;

/// Whether `count`, absent when its list or map is absent, is over `most`.
fn over(count: Option<usize>, most: usize) -> bool {
    count.is_some_and(|count| count > most)
}

/// Checks the counts of `record` (CON-19.10).
///
/// # Errors
///
/// `CYX_PERSON_TOO_MANY` when a count without an "oldest dropped" rule is over its limit:
/// favorites, pinned items, the pinned tabs of a dashboard or shortcuts. Otherwise
/// [`Failure::internal`] when a count with that rule is over its limit, recents, layouts of a
/// dashboard or dashboards of the side bar: dropping the oldest is the caller's, and a record
/// over it is a defect of the caller.
pub(super) fn check_counts(record: &PersonDocument) -> Result<(), Failure> {
    let preferences = &record.preferences;
    let side_bar = preferences
        .side_bar
        .as_ref()
        .and_then(|side_bar| side_bar.dashboards.as_ref());
    let pinned_tabs_over = side_bar.is_some_and(|dashboards| {
        dashboards.values().any(|dashboard| {
            over(
                dashboard.pinned_tabs.as_ref().map(Vec::len),
                MOST_PINNED_TABS,
            )
        })
    });
    let shortcuts = preferences
        .shortcuts
        .as_ref()
        .and_then(|shortcuts| shortcuts.map.as_ref())
        .map(BTreeMap::len);
    if over(record.favorites.as_ref().map(Vec::len), MOST_FAVORITES)
        || over(record.pinned.as_ref().map(Vec::len), MOST_PINNED)
        || pinned_tabs_over
        || over(shortcuts, MOST_SHORTCUTS)
    {
        return Err(Failure::new(ErrorCode::PERSON_TOO_MANY));
    }
    if over(record.recent.as_ref().map(Vec::len), MOST_RECENTS)
        || over(
            preferences.navigation.as_ref().map(BTreeMap::len),
            MOST_NAVIGATIONS,
        )
        || over(side_bar.map(BTreeMap::len), MOST_SIDE_BAR_DASHBOARDS)
    {
        return Err(Failure::internal());
    }
    Ok(())
}
