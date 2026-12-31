//! The report of a check (CON-6.2, CON-6.5, CON-6.6, CON-6.8, CON-36.8): the stages run in their
//! order, what the author accepted is matched, and everything is put in the one order a report has.

use std::collections::BTreeMap;

use ceyx_contracts::document::{Identifier, JsonPointer, SafeInteger};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{
    CheckReportContract, CheckReportDocument, CheckReportFinding, CheckReportNeed,
    CheckReportNeedKind, CheckReportScope, DashboardDocument, DashboardPanel,
};

use super::catalog::Items;
use super::form::own;
use super::found::{Finding, Found, Part};
use super::layout::{Layout, id_of};
use super::node::{items_at, text};
use super::offered::Offered;
use super::{CheckInput, CheckScope, accessibility, form, rule, targets};

/// The one version of `ceyx.check_report` this server writes.
const REPORT_VERSION: &str = "1.0.0";

/// The most findings of a report (CON-6.8).
const MOST_FINDINGS: usize = 5_000;

/// The most needs of a report (CON-6.8).
const MOST_NEEDS: usize = 1_000;

/// The `pointer` of a finding as it is ordered: the positions of a list as numbers.
type PointerOrder<'a> = Vec<(Option<u64>, &'a str)>;

/// The place of a part in the order of CON-6.2: the dashboard's own first; then by tab, its own
/// before its panels in reading order; then the panels placed nowhere, in their order.
type PartOrder = (usize, usize);

/// What puts the findings and the needs in order.
struct Order<'a> {
    /// The position of each tab.
    tabs: BTreeMap<&'a Identifier, usize>,
    /// The position of each panel in the definition.
    panels: BTreeMap<&'a Identifier, usize>,
    /// Where each panel is placed.
    layout: &'a Layout<'a>,
}

impl<'a> Order<'a> {
    /// The order of the parts of `dashboard`.
    fn of(dashboard: &'a DashboardDocument, layout: &'a Layout<'a>) -> Self {
        let tabs = dashboard.tabs.iter().map(|tab| &tab.id);
        let panels = dashboard.panels.iter().map(id_of);
        Self {
            tabs: tabs.zip(0..).collect(),
            panels: panels.zip(0..).collect(),
            layout,
        }
    }

    /// The place of `part`.
    fn part(&self, part: &Part) -> PartOrder {
        if let Some(panel) = &part.panel {
            return self.layout.spot(panel).map_or_else(
                || {
                    let position = self.panels.get(panel).copied();
                    (self.tabs.len() + 1, position.unwrap_or(usize::MAX))
                },
                |spot| (spot.tab + 1, spot.order + 1),
            );
        }
        let tab = part.tab.as_ref().and_then(|tab| self.tabs.get(tab));
        tab.map_or((0, 0), |tab| (tab + 1, 0))
    }
}

/// `pointer` in the order of the document: its positions compared as numbers.
fn pointer_order(pointer: &str) -> PointerOrder<'_> {
    let steps = pointer.split('/').skip(1);
    steps.map(|step| (step.parse().ok(), step)).collect()
}

/// Everything the rules find in the dashboard of `input`, with what `offered` says this Ceyx has. A
/// panel with a finding of `form` that blocks is not taken to the later stages (CON-36.2).
fn found_in(input: &CheckInput<'_>, layout: &Layout<'_>, offered: &Offered) -> Found {
    let dashboard = input.version.definition;
    let items = Items::of(input.catalog);
    let mut found = Found::default();
    form::check_dashboard((dashboard, layout), offered, &mut found);
    targets::check_detail_tabs(dashboard, &mut found);
    let panels = JsonPointer::root().property("panels");
    for (index, panel) in dashboard.panels.iter().enumerate() {
        let id = id_of(panel);
        let part = Part {
            tab: layout.tab_of(id),
            panel: Some(id.clone()),
            item: Some(id.clone()),
        };
        let base = panels.index(index);
        let place = (&part, &base);
        let DashboardPanel::CeyxPanel(panel) = panel else {
            form::check_placed(layout, id, place, &mut found);
            // No library panel exists before 0.15.0 (CON-36.8).
            let kind = CheckReportNeedKind::LibraryPanel;
            found.lacks(rule::LIBRARY_PANEL, kind, &part, &base.property("library"));
            continue;
        };
        let before = found.findings.len();
        form::check_panel((dashboard, layout), panel, offered, place, &mut found);
        targets::check_targets(dashboard, panel, place, &mut found);
        let of_form = found.findings.iter().skip(before);
        if of_form.into_iter().any(|finding| finding.rule.blocks()) {
            continue;
        }
        items.check_panel(&panel.as_read, place, &mut found);
        accessibility::check_panel(panel, place, &mut found);
    }
    items.check_dashboard(dashboard, &mut found);
    accessibility::check_dashboard(dashboard, &mut found);
    found
}

/// Marks the findings that the acceptance of `code` for `reason` is of, those `is_of` tells, and
/// answers whether there is one (CON-6.5). A finding that blocks is never accepted.
fn accept(
    findings: &mut [Finding],
    (code, reason): (&str, &str),
    is_of: impl Fn(&Part) -> bool,
) -> bool {
    let mut is_used = false;
    for finding in findings {
        if finding.rule.code.as_str() == code && is_of(&finding.part) {
            is_used = true;
            if !finding.rule.blocks() {
                finding.accepted = Some(reason.to_owned());
            }
        }
    }
    is_used
}

/// Matches what the author accepted, in each panel and in the dashboard, with `found`, and adds a
/// finding for each acceptance that matches none (CON-6.5).
fn check_acceptances(dashboard: &DashboardDocument, layout: &Layout<'_>, found: &mut Found) {
    let root = JsonPointer::root();
    let mut unused = Vec::new();
    for (index, panel) in dashboard.panels.iter().enumerate() {
        let DashboardPanel::CeyxPanel(panel) = panel else {
            continue;
        };
        let accepted = items_at(&panel.as_read, &["accepted_findings"]);
        for (position, item) in accepted.iter().enumerate() {
            let read = |name| text(item, name).unwrap_or_default();
            let is_of = |part: &Part| part.panel.as_ref() == Some(&panel.id);
            if !accept(&mut found.findings, (read("code"), read("reason")), is_of) {
                let part = Part {
                    tab: layout.tab_of(&panel.id),
                    panel: Some(panel.id.clone()),
                    item: Some(panel.id.clone()),
                };
                let pointer = root.property("panels").index(index);
                unused.push((part, pointer.property("accepted_findings").index(position)));
            }
        }
    }
    for (position, item) in dashboard.accepted_findings.iter().flatten().enumerate() {
        let is_of = |part: &Part| part.item == item.item;
        if !accept(&mut found.findings, (&item.code, &item.reason), is_of) {
            let pointer = root.property("accepted_findings").index(position);
            unused.push((own(None), pointer));
        }
    }
    for (part, pointer) in unused {
        found.add(rule::ACCEPTANCE_UNUSED, &part, &pointer);
    }
}

/// `finding` as a report writes it. No text of these rules takes a value, and no fix is offered
/// (CON-36.8).
fn written(finding: Finding) -> CheckReportFinding {
    CheckReportFinding {
        accepted: finding.accepted,
        code: finding.rule.code.as_str().to_owned(),
        fixes: Vec::new(),
        level: finding.rule.level(),
        place: finding.part.place(&finding.pointer),
        reason: BTreeMap::new(),
        rule: finding.rule.enforces.to_owned(),
        stage: finding.rule.stage,
    }
}

/// Whether `part` is in `scope` (CON-6.6).
fn is_in(scope: CheckScope<'_>, part: &Part) -> bool {
    match scope {
        CheckScope::Whole => true,
        CheckScope::Tab(tab) => part.tab.as_ref() == Some(tab),
        CheckScope::Panel(panel) => part.panel.as_ref() == Some(panel),
    }
}

/// `scope` as a report writes it, absent for the whole dashboard.
///
/// # Errors
///
/// `CYX_CHECK_SCOPE_UNKNOWN` when `dashboard` has no such tab or panel.
fn scope_of(
    dashboard: &DashboardDocument,
    scope: CheckScope<'_>,
) -> Result<Option<CheckReportScope>, Failure> {
    let (tab, panel) = match scope {
        CheckScope::Whole => return Ok(None),
        CheckScope::Tab(tab) => (Some(tab), None),
        CheckScope::Panel(panel) => (None, Some(panel)),
    };
    let mut tabs = dashboard.tabs.iter().map(|tab| &tab.id);
    let mut panels = dashboard.panels.iter().map(id_of);
    if tabs.any(|held| Some(held) == tab) || panels.any(|held| Some(held) == panel) {
        return Ok(Some(CheckReportScope {
            panel: panel.cloned(),
            tab: tab.cloned(),
        }));
    }
    Err(Failure::new(ErrorCode::CHECK_SCOPE_UNKNOWN))
}

/// The report of `input` for a Ceyx that has `offered`.
///
/// # Errors
///
/// `CYX_CHECK_SCOPE_UNKNOWN` as [`scope_of`].
pub(super) fn report_of(
    input: &CheckInput<'_>,
    offered: &Offered,
) -> Result<CheckReportDocument, Failure> {
    let dashboard = input.version.definition;
    let scope = scope_of(dashboard, input.scope)?;
    let layout = Layout::of(dashboard);
    let mut found = found_in(input, &layout, offered);
    check_acceptances(dashboard, &layout, &mut found);
    let Found {
        mut findings,
        mut needs,
    } = found;
    findings.retain(|finding| is_in(input.scope, &finding.part));
    needs.retain(|need| is_in(input.scope, &need.part));
    let publishable = scope.is_none() && !findings.iter().any(|finding| finding.rule.blocks());
    let order = Order::of(dashboard, &layout);
    findings.sort_by(|left, right| {
        let key = |finding: &Finding| (order.part(&finding.part), finding.rule.code.as_str());
        let by_place = key(left).cmp(&key(right));
        by_place.then_with(|| pointer_order(&left.pointer).cmp(&pointer_order(&right.pointer)))
    });
    needs.sort_by(|left, right| {
        let by_place = order.part(&left.part).cmp(&order.part(&right.part));
        by_place.then_with(|| pointer_order(&left.pointer).cmp(&pointer_order(&right.pointer)))
    });
    let catalog = input.catalog;
    Ok(CheckReportDocument {
        catalog_version: catalog
            .map(|catalog| catalog.identity.version.clone())
            .unwrap_or_default(),
        contract: CheckReportContract::CeyxCheckReport,
        contract_version: REPORT_VERSION.to_owned(),
        dashboard: input.dashboard.clone(),
        findings: findings
            .into_iter()
            .take(MOST_FINDINGS)
            .map(written)
            .collect(),
        needs: needs
            .into_iter()
            .take(MOST_NEEDS)
            .map(|need| CheckReportNeed {
                kind: need.kind,
                place: need.part.place(&need.pointer),
            })
            .collect(),
        publishable,
        queries: Vec::new(),
        rules_version: SafeInteger::new(rule::RULES_VERSION).ok_or_else(Failure::internal)?,
        scope,
        version: input.version.identity.clone(),
    })
}
