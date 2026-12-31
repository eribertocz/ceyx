//! The tests of the check (CON-6, CON-36): each rule of CON-36.8 with a definition that meets its
//! condition and one that does not, and the report they make.

mod reports;
mod rules;
mod rules_of_items;

use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentLimits, Identifier, MaxDepth, MaxDocumentBytes, Node,
    canonical_bytes, read_document,
};
use ceyx_contracts::generated::{
    CheckReportDocument, DashboardDocument, Identity, PanelType, read_check_report, read_dashboard,
    write_check_report,
};
use ceyx_delivery::Catalog;

use super::offered::Offered;
use super::{CheckDefinition, CheckInput, CheckScope, DefinitionCheck};
use crate::Version;
use crate::tests::{catalog_of, item};

/// The limits every document of a test is within.
fn limits() -> DocumentLimits {
    DocumentLimits {
        bytes: MaxDocumentBytes::new(4_000_000).unwrap(),
        depth: MaxDepth::new(32).unwrap(),
    }
}

/// A Ceyx of the tests that has every type of panel, one palette, one typeface and two sets of design
/// defaults: what the rules of 0.5.0 find besides what this version lacks.
const LATER: DefinitionCheck = DefinitionCheck {
    offered: Offered {
        panel_types: &PanelType::ALL,
        design_defaults: 2,
        palettes: &["ceyx"],
        typefaces: &["ceyx"],
    },
};

/// The dashboard whose members, besides those every one has, are `members`.
fn dashboard(members: &str) -> DashboardDocument {
    let text = format!(
        "{{\"contract\":\"ceyx.dashboard\",\"contract_version\":\"1.0.0\",\"id\":\"d_1\",\
         \"name\":\"Sales\",\"language\":\"en\",{members}}}"
    );
    let versions = [ContractVersion::parse("1.0.0").unwrap()];
    let name = ContractName::Dashboard;
    let read = read_document(text.as_bytes(), name, &versions, limits(), &|_| true);
    read_dashboard(&read.unwrap_or_else(|error| panic!("{error:?}: {text}"))).unwrap()
}

/// The dashboard of the tab `t_1` with the panels `panels`, each its `id` and the rest of its members,
/// one under the other, and the members `more` of the dashboard.
fn of_panels(panels: &[(&str, &str)], more: &str) -> DashboardDocument {
    let placements = panels.iter().enumerate();
    let placements: Vec<String> = placements
        .map(|(index, (id, _))| placement(id, index + 1))
        .collect();
    let bodies: Vec<String> = panels.iter().map(|(id, body)| panel(id, body)).collect();
    dashboard(&format!(
        "\"design_defaults\":1,\"structure\":[{{\"tab\":\"t_1\"}}],\"tabs\":[{{\"id\":\"t_1\",\
         \"name\":\"One\",\"placements\":[{}]}}],\"panels\":[{}]{more}",
        placements.join(","),
        bodies.join(",")
    ))
}

/// The placement of the panel `id` at `row`.
fn placement(id: &str, row: usize) -> String {
    format!("{{\"panel\":\"{id}\",\"column\":1,\"columns\":4,\"row\":{row},\"rows\":1}}")
}

/// The panel `id` with the members `body`.
fn panel(id: &str, body: &str) -> String {
    format!("{{\"contract\":\"ceyx.panel\",\"contract_version\":\"1.0.0\",\"id\":\"{id}\",{body}}}")
}

/// The members of a card without any finding that shows `SALES`, and the members `more` of its
/// `data`.
fn card(more: &str) -> String {
    format!(
        "\"type\":\"kpi\",\"title\":\"Sales\",\"description\":\"The sales.\",\"data\":{{\
         \"places\":{{\"value\":[{{\"metric\":{{\"reference\":\"SALES\"}}}}]}}{more}}}"
    )
}

/// The catalog of the tests: `SALES`, `COST` and `TARGET` in EUR, `UNITS` in pieces, `BARE` without a
/// unit, `m_new` renamed to `NEW`, and the field `STORE.REGION`.
fn catalog() -> Catalog {
    let with_unit = |reference: &str, unit: &str| {
        let mut item = item(reference);
        item.unit = Some(unit.to_owned());
        item
    };
    let mut renamed = item("NEW");
    renamed.id = Some("m_new".to_owned());
    catalog_of(vec![
        with_unit("SALES", "EUR"),
        with_unit("COST", "EUR"),
        with_unit("TARGET", "EUR"),
        with_unit("UNITS", "pieces"),
        item("BARE"),
        renamed,
        item("STORE.REGION"),
    ])
}

/// The identity the versions of the tests have.
fn identity() -> Identity {
    Identity::parse(&format!("sha256:{}", "4c".repeat(32))).unwrap()
}

/// The report `check` makes of `scope` of `definition` with `catalog`, read back strictly by its
/// contract.
fn report_with(
    check: DefinitionCheck,
    definition: &DashboardDocument,
    scope: CheckScope<'_>,
    catalog: Option<&Catalog>,
) -> CheckReportDocument {
    let identity = identity();
    let input = CheckInput {
        dashboard: &definition.id,
        version: Version {
            identity: &identity,
            definition,
        },
        scope,
        catalog,
    };
    let report = check.check(&input).unwrap();
    let bytes = canonical_bytes(&write_check_report(&report));
    let versions = [ContractVersion::parse("1.0.0").unwrap()];
    let name = ContractName::CheckReport;
    let read = read_document(&bytes, name, &versions, limits(), &|_| true).unwrap();
    assert_eq!(read_check_report(&read).unwrap(), report);
    report
}

/// The report of the whole of `definition` with the catalog of the tests, for this Ceyx.
fn report(definition: &DashboardDocument) -> CheckReportDocument {
    let catalog = catalog();
    report_with(
        DefinitionCheck::default(),
        definition,
        CheckScope::Whole,
        Some(&catalog),
    )
}

/// The code, without its prefix, the panel or the tab, and the pointer of each finding of `report`.
fn told(report: &CheckReportDocument) -> Vec<(String, String, String)> {
    let findings = report.findings.iter();
    findings
        .map(|finding| {
            let place = &finding.place;
            let of = place.panel.as_ref().or(place.tab.as_ref());
            (
                finding.code.splitn(3, '_').nth(2).unwrap().to_owned(),
                of.map_or_else(String::new, |of| of.as_str().to_owned()),
                place.pointer.clone(),
            )
        })
        .collect()
}

/// The identifier `text`.
fn id(text: &str) -> Identifier {
    Identifier::parse(text).unwrap()
}

/// The node at `pointer` in `node`, if there is one.
fn node_at<'a>(node: &'a Node, pointer: &str) -> Option<&'a Node> {
    let steps = pointer.split('/').skip(1);
    steps.into_iter().try_fold(node, |node, step| match node {
        Node::Object(members) => {
            let mut members = members.iter();
            members.find_map(|(name, value)| (name == step).then_some(value))
        }
        Node::List(items) => items.get(step.parse::<usize>().ok()?),
        _ => None,
    })
}
