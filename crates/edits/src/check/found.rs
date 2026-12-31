//! What the rules find, before it is put in order (CON-6.2, CON-6.3).

use ceyx_contracts::document::{Identifier, JsonPointer};
use ceyx_contracts::generated::{CheckReportNeedKind, CheckReportPlace};

use super::rule::Rule;

/// The part of a definition a rule looks at.
#[derive(Clone, Debug, Default)]
pub(super) struct Part {
    /// The tab it is in, or where its panel is placed; `None` for the dashboard's own.
    pub(super) tab: Option<Identifier>,
    /// The panel.
    pub(super) panel: Option<Identifier>,
    /// What an acceptance of the dashboard names it by (CON-2.11): the `id` of the panel, the tab,
    /// the filter, the choice or the view; `None` for the dashboard itself.
    pub(super) item: Option<Identifier>,
}

/// A finding.
#[derive(Clone, Debug)]
pub(super) struct Finding {
    /// Its rule.
    pub(super) rule: Rule,
    /// The part it is of.
    pub(super) part: Part,
    /// The field.
    pub(super) pointer: String,
    /// The reason of its acceptance (CON-6.5).
    pub(super) accepted: Option<String>,
}

/// Something the definition uses that this Ceyx or the catalog lacks (CON-2.9).
#[derive(Clone, Debug)]
pub(super) struct Need {
    /// What it is.
    pub(super) kind: CheckReportNeedKind,
    /// The part that uses it.
    pub(super) part: Part,
    /// The field.
    pub(super) pointer: String,
}

impl Part {
    /// The place of the field `pointer` in it (CON-6.11).
    pub(super) fn place(&self, pointer: &str) -> CheckReportPlace {
        CheckReportPlace {
            panel: self.panel.clone(),
            pointer: pointer.to_owned(),
            tab: self.tab.clone(),
        }
    }
}

/// Everything found in a definition.
#[derive(Debug, Default)]
pub(super) struct Found {
    /// The findings.
    pub(super) findings: Vec<Finding>,
    /// The needs.
    pub(super) needs: Vec<Need>,
}

impl Found {
    /// Adds the finding of `rule` in `part` at `pointer`.
    pub(super) fn add(&mut self, rule: Rule, part: &Part, pointer: &JsonPointer) {
        self.findings.push(Finding {
            rule,
            part: part.clone(),
            pointer: pointer.as_str().to_owned(),
            accepted: None,
        });
    }

    /// Adds the need of `kind` in `part` at `pointer`.
    pub(super) fn need(&mut self, kind: CheckReportNeedKind, part: &Part, pointer: &JsonPointer) {
        self.needs.push(Need {
            kind,
            part: part.clone(),
            pointer: pointer.as_str().to_owned(),
        });
    }

    /// Adds the finding of `rule`, and the need of `kind`, in `part` at `pointer`.
    pub(super) fn lacks(
        &mut self,
        rule: Rule,
        kind: CheckReportNeedKind,
        part: &Part,
        pointer: &JsonPointer,
    ) {
        self.add(rule, part, pointer);
        self.need(kind, part, pointer);
    }
}
