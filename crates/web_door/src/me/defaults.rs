//! A preference equal to its default is not stored (CON-46.3, CON-19.5).

use std::collections::BTreeMap;

use ceyx_contracts::generated::{
    PersonPreferences, PersonPreferencesEditor, PersonPreferencesHighContrast,
    PersonPreferencesReducedMotion, PersonPreferencesShortcuts, PersonPreferencesSideBar,
    PersonPreferencesTheme,
};

/// `preferences` without what equals its default (CON-46.3): `theme`, `high_contrast` and
/// `reduced_motion` `system`; `patterns` `false`; `shortcuts.single_key` `true`;
/// `side_bar.collapsed` `false`; an empty `navigation`, `shortcuts.map` or
/// `side_bar.dashboards`; and an object left with no member. `language`, `formats`, `editor`
/// and `side_bar.width` are kept as sent.
pub(super) fn without_defaults(preferences: PersonPreferences) -> PersonPreferences {
    PersonPreferences {
        theme: preferences
            .theme
            .filter(|theme| *theme != PersonPreferencesTheme::System),
        high_contrast: preferences
            .high_contrast
            .filter(|contrast| *contrast != PersonPreferencesHighContrast::System),
        reduced_motion: preferences
            .reduced_motion
            .filter(|motion| *motion != PersonPreferencesReducedMotion::System),
        patterns: preferences.patterns.filter(|patterns| *patterns),
        navigation: preferences.navigation.filter(|map| !map.is_empty()),
        shortcuts: preferences.shortcuts.and_then(shortcuts_without_defaults),
        side_bar: preferences.side_bar.and_then(side_bar_without_defaults),
        editor: preferences.editor.filter(|editor| *editor != EMPTY_EDITOR),
        ..preferences
    }
}

/// An `editor` with no member.
const EMPTY_EDITOR: PersonPreferencesEditor = PersonPreferencesEditor {
    left_width: None,
    right_width: None,
};

/// `shortcuts` without `single_key` `true` and an empty `map`, or `None` when no member is
/// left.
fn shortcuts_without_defaults(
    shortcuts: PersonPreferencesShortcuts,
) -> Option<PersonPreferencesShortcuts> {
    let kept = PersonPreferencesShortcuts {
        single_key: shortcuts.single_key.filter(|single_key| !single_key),
        map: shortcuts.map.filter(|map| !map.is_empty()),
    };
    (kept.single_key.is_some() || kept.map.is_some()).then_some(kept)
}

/// `side_bar` without `collapsed` `false`, its dashboards left with no member and an empty
/// `dashboards`, or `None` when no member is left.
fn side_bar_without_defaults(
    side_bar: PersonPreferencesSideBar,
) -> Option<PersonPreferencesSideBar> {
    let dashboards = side_bar.dashboards.map(|dashboards| {
        dashboards
            .into_iter()
            .filter(|(_, dashboard)| {
                dashboard.pinned_tabs.is_some() || dashboard.open_groups.is_some()
            })
            .collect::<BTreeMap<_, _>>()
    });
    let kept = PersonPreferencesSideBar {
        collapsed: side_bar.collapsed.filter(|collapsed| *collapsed),
        dashboards: dashboards.filter(|dashboards| !dashboards.is_empty()),
        width: side_bar.width,
    };
    (kept.collapsed.is_some() || kept.dashboards.is_some() || kept.width.is_some()).then_some(kept)
}
