//! The rules of the check of 0.5.0 (CON-36.2, CON-36.3, CON-36.5, CON-36.8): the code of each, its
//! stage and the first rule its row names. Its level is that of the registry of codes.

use ceyx_contracts::error::{FindingCode, FindingSeverity};
use ceyx_contracts::generated::{CheckReportFindingLevel, CheckReportFindingStage as Stage};

/// The version of these rules (CON-6.7): 0.10.0 raises it.
pub(super) const RULES_VERSION: i64 = 1;

/// A rule of the check.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Rule {
    /// Its code.
    pub(super) code: FindingCode,
    /// Its stage.
    pub(super) stage: Stage,
    /// The rule of the specification it enforces.
    pub(super) enforces: &'static str,
}

impl Rule {
    /// The rule of `code` in `stage` that enforces `enforces`.
    const fn new(code: FindingCode, stage: Stage, enforces: &'static str) -> Self {
        Self {
            code,
            stage,
            enforces,
        }
    }

    /// Its level (CON-6.3), fixed by the registry (CON-36.1).
    pub(super) const fn level(self) -> CheckReportFindingLevel {
        match self.code.severity() {
            FindingSeverity::Blocks => CheckReportFindingLevel::Blocks,
            FindingSeverity::Warning => CheckReportFindingLevel::Warning,
            FindingSeverity::Advice => CheckReportFindingLevel::Advice,
        }
    }

    /// Whether a finding of it blocks.
    pub(super) fn blocks(self) -> bool {
        self.level() == CheckReportFindingLevel::Blocks
    }
}

/// The panel still lacks something.
pub(super) const PANEL_INCOMPLETE: Rule =
    Rule::new(FindingCode::CHECK_PANEL_INCOMPLETE, Stage::Form, "CON-5.8");

/// A panel is placed in no tab.
pub(super) const PANEL_UNPLACED: Rule =
    Rule::new(FindingCode::CHECK_PANEL_UNPLACED, Stage::Form, "CON-2.8");

/// The panel keeps items its type has no place for.
pub(super) const ITEMS_UNPLACED: Rule =
    Rule::new(FindingCode::CHECK_ITEMS_UNPLACED, Stage::Form, "EDT-5.4");

/// A filter reaches no panel.
pub(super) const FILTER_NO_EFFECT: Rule =
    Rule::new(FindingCode::CHECK_FILTER_NO_EFFECT, Stage::Form, "EDT-10.4");

/// A choice acts on no panel.
pub(super) const CHOICE_NO_EFFECT: Rule =
    Rule::new(FindingCode::CHECK_CHOICE_NO_EFFECT, Stage::Form, "EDT-12");

/// A locked filter has no value.
pub(super) const LOCKED_FILTER_EMPTY: Rule =
    Rule::new(FindingCode::CHECK_LOCKED_FILTER_EMPTY, Stage::Form, "DSH-2");

/// A drill or a button has no target.
pub(super) const TARGET_MISSING: Rule =
    Rule::new(FindingCode::CHECK_TARGET_MISSING, Stage::Form, "CON-2.18");

/// A detail tab cannot be reached.
pub(super) const DETAIL_TAB_UNREACHED: Rule = Rule::new(
    FindingCode::CHECK_DETAIL_TAB_UNREACHED,
    Stage::Form,
    "NAV-3",
);

/// No tab is sure to be shown.
pub(super) const NO_TAB_SHOWN: Rule =
    Rule::new(FindingCode::CHECK_NO_TAB_SHOWN, Stage::Form, "EDT-13.5");

/// A link goes to a site that is not allowed here.
pub(super) const LINK_HOST: Rule = Rule::new(FindingCode::CHECK_LINK_HOST, Stage::Form, "CON-3.12");

/// The dashboard uses something this Ceyx does not have.
pub(super) const TYPE_NOT_AVAILABLE: Rule = Rule::new(
    FindingCode::CHECK_TYPE_NOT_AVAILABLE,
    Stage::Form,
    "CON-2.9",
);

/// The dashboard names a palette or a typeface that is not installed.
pub(super) const LOOK_NOT_AVAILABLE: Rule = Rule::new(
    FindingCode::CHECK_LOOK_NOT_AVAILABLE,
    Stage::Form,
    "CON-2.9",
);

/// A newer set of design defaults exists.
pub(super) const DESIGN_DEFAULTS_OLD: Rule = Rule::new(
    FindingCode::CHECK_DESIGN_DEFAULTS_OLD,
    Stage::Form,
    "CON-2.3",
);

/// An accepted finding no longer occurs.
pub(super) const ACCEPTANCE_UNUSED: Rule =
    Rule::new(FindingCode::CHECK_ACCEPTANCE_UNUSED, Stage::Form, "CON-6.5");

/// The dashboard uses something that is no longer in the model.
pub(super) const REFERENCE_BROKEN: Rule = Rule::new(
    FindingCode::CHECK_REFERENCE_BROKEN,
    Stage::Catalog,
    "CON-1.14",
);

/// An item was renamed in the model.
pub(super) const REFERENCE_RENAMED: Rule = Rule::new(
    FindingCode::CHECK_REFERENCE_RENAMED,
    Stage::Catalog,
    "CON-3.2",
);

/// The target is in another unit.
pub(super) const TARGET_UNIT: Rule =
    Rule::new(FindingCode::CHECK_TARGET_UNIT, Stage::Catalog, "KPI-1.5");

/// A reference typed by the author is in another unit.
pub(super) const CONSTANT_UNIT: Rule =
    Rule::new(FindingCode::CHECK_CONSTANT_UNIT, Stage::Catalog, "CON-3.10");

/// A library panel is not available.
pub(super) const LIBRARY_PANEL: Rule =
    Rule::new(FindingCode::CHECK_LIBRARY_PANEL, Stage::Catalog, "CON-2.15");

/// A panel has no title.
pub(super) const TITLE_MISSING: Rule = Rule::new(
    FindingCode::CHECK_TITLE_MISSING,
    Stage::Accessibility,
    "VIS-14.3",
);

/// A panel has no description for a screen reader.
pub(super) const DESCRIPTION_MISSING: Rule = Rule::new(
    FindingCode::CHECK_DESCRIPTION_MISSING,
    Stage::Accessibility,
    "VIS-14.3",
);

/// An image has no description.
pub(super) const IMAGE_DESCRIPTION: Rule = Rule::new(
    FindingCode::CHECK_IMAGE_DESCRIPTION,
    Stage::Accessibility,
    "CON-3.13",
);

/// A button does not say what it does.
pub(super) const BUTTON_TEXT: Rule = Rule::new(
    FindingCode::CHECK_BUTTON_TEXT,
    Stage::Accessibility,
    "CON-3.14",
);

/// A format rule uses color as its only sign.
pub(super) const COLOR_ONLY: Rule = Rule::new(
    FindingCode::CHECK_COLOR_ONLY,
    Stage::Accessibility,
    "EDT-16.3",
);

/// More than eight members of a field have their own color.
pub(super) const MEMBER_COLORS: Rule = Rule::new(
    FindingCode::CHECK_MEMBER_COLORS,
    Stage::Accessibility,
    "DSG-3.7",
);

/// The headings of a text skip a level.
pub(super) const HEADING_ORDER: Rule = Rule::new(
    FindingCode::CHECK_HEADING_ORDER,
    Stage::Accessibility,
    "NAV-6.8",
);

/// Every rule of the check of 0.5.0 (CON-36.8).
#[cfg(test)]
pub(super) const ALL: [Rule; 26] = [
    PANEL_INCOMPLETE,
    PANEL_UNPLACED,
    ITEMS_UNPLACED,
    FILTER_NO_EFFECT,
    CHOICE_NO_EFFECT,
    LOCKED_FILTER_EMPTY,
    TARGET_MISSING,
    DETAIL_TAB_UNREACHED,
    NO_TAB_SHOWN,
    LINK_HOST,
    TYPE_NOT_AVAILABLE,
    LOOK_NOT_AVAILABLE,
    DESIGN_DEFAULTS_OLD,
    ACCEPTANCE_UNUSED,
    REFERENCE_BROKEN,
    REFERENCE_RENAMED,
    TARGET_UNIT,
    CONSTANT_UNIT,
    LIBRARY_PANEL,
    TITLE_MISSING,
    DESCRIPTION_MISSING,
    IMAGE_DESCRIPTION,
    BUTTON_TEXT,
    COLOR_ONLY,
    MEMBER_COLORS,
    HEADING_ORDER,
];
