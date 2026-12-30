//! A check report as a person may receive it (CON-6.10).

use std::collections::BTreeSet;

use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::FindingCode;
use ceyx_contracts::generated::{
    CheckReportDocument, CheckReportFinding, CheckReportFindingLevel, CheckReportFindingStage,
    CheckReportPlace, DashboardDocument, write_edit,
};

use crate::derived::Received;
use crate::pointer::Located;
use crate::seen::Seen;

/// The code of the one finding that stands for those of a part the person does not receive: neither
/// Accipiter nor Ceyx can tell an item that is gone from one they may not see.
const SILENT_CODE: FindingCode = FindingCode::CHECK_REFERENCE_BROKEN;

/// The rule of the one finding that stands for those of a part the person does not receive.
const SILENT_RULE: &str = "CON-6.10";

/// The place `place` as the person receives it, or `None` when it is of a part they do not.
fn received_place(version: &Received, place: &CheckReportPlace) -> Option<CheckReportPlace> {
    let withheld = &version.withheld;
    let silent = place
        .tab
        .as_ref()
        .is_some_and(|tab| withheld.tabs.contains(tab))
        || place
            .panel
            .as_ref()
            .is_some_and(|panel| withheld.has_no_figures(panel));
    if silent {
        return None;
    }
    match version.locate(&place.pointer) {
        Located::At(pointer) | Located::Missing(pointer) => Some(CheckReportPlace {
            pointer,
            ..place.clone()
        }),
        Located::Gone => None,
    }
}

/// `finding` as the person receives it, or `None` when it tells of a part they do not.
fn received_finding(
    version: &Received,
    finding: &CheckReportFinding,
) -> Option<CheckReportFinding> {
    let place = received_place(version, &finding.place)?;
    if finding
        .reason
        .values()
        .any(|value| version.is_silent(value))
    {
        return None;
    }
    let mut finding = CheckReportFinding {
        place,
        ..finding.clone()
    };
    finding
        .fixes
        .retain(|fix| !version.tells("", &write_edit(&fix.edit)));
    Some(finding)
}

/// The panel whose finding stands for one at `place`, with its tab; none when the panel itself goes:
/// then the finding is of the dashboard.
fn silent_place(version: &Received, place: &CheckReportPlace) -> CheckReportPlace {
    let gone = |id: &Identifier| version.withheld.is_gone(id);
    let panel = place.panel.clone().filter(|panel| !gone(panel));
    let tab = place.tab.clone().filter(|tab| !gone(tab));
    CheckReportPlace {
        tab: tab.filter(|_| panel.is_some()),
        panel,
        pointer: String::new(),
    }
}

/// The finding that says only that something at `place` is not available with the permissions of the
/// person.
fn silent_finding(place: CheckReportPlace) -> CheckReportFinding {
    CheckReportFinding {
        accepted: None,
        code: SILENT_CODE.as_str().to_owned(),
        fixes: Vec::new(),
        level: CheckReportFindingLevel::Blocks,
        place,
        reason: std::collections::BTreeMap::new(),
        rule: SILENT_RULE.to_owned(),
        stage: CheckReportFindingStage::Catalog,
    }
}

/// The findings a person receives, in the order of the report (CON-6.2), those of a part they do not
/// receive told once for each panel and once for the dashboard.
struct Findings {
    /// The findings.
    told: Vec<CheckReportFinding>,
    /// The panels told once already; `None` is the dashboard.
    silent: BTreeSet<Option<Identifier>>,
}

impl Findings {
    /// Tells once that something at `place` is not available.
    fn tell_silently(&mut self, place: CheckReportPlace) {
        if !self.silent.insert(place.panel.clone()) {
            return;
        }
        let of_dashboard = place.panel.is_none();
        let finding = silent_finding(place);
        if of_dashboard {
            // The findings of the dashboard come first (CON-6.2).
            let is_own =
                |told: &&CheckReportFinding| told.place.tab.is_none() && told.place.panel.is_none();
            let at = self.told.iter().take_while(is_own).count();
            self.told.insert(at, finding);
        } else {
            self.told.push(finding);
        }
    }
}

/// The report `report` of `version` for the person who sees `seen`.
pub(crate) fn deliver_report(
    seen: &Seen,
    version: &DashboardDocument,
    mut report: CheckReportDocument,
) -> CheckReportDocument {
    let version = Received::of(version, seen);
    if version.is_whole() {
        return report;
    }
    let mut findings = Findings {
        told: Vec::new(),
        silent: BTreeSet::new(),
    };
    for finding in &report.findings {
        match received_finding(&version, finding) {
            Some(finding) => findings.told.push(finding),
            None => findings.tell_silently(silent_place(&version, &finding.place)),
        }
    }
    let mut needs = Vec::new();
    for need in report.needs {
        match received_place(&version, &need.place) {
            Some(place) => needs.push(ceyx_contracts::generated::CheckReportNeed { place, ..need }),
            None => findings.tell_silently(silent_place(&version, &need.place)),
        }
    }
    report.needs = needs;
    // A silent finding blocks, whatever the level of those it stands for (CON-6.8).
    report.publishable &= findings.silent.is_empty();
    report.findings = findings.told;
    let withheld = &version.withheld;
    report.queries.retain(|counted| {
        let panel = counted.panel.as_ref();
        !panel.is_some_and(|panel| withheld.has_no_figures(panel))
            && !counted
                .tab
                .as_ref()
                .is_some_and(|tab| withheld.tabs.contains(tab))
    });
    report
}
