//! The dashboards of the laboratory of speed (PRF-2.7, PRF-2.8): the planner plans the questions
//! that their fixtures have, and no other. The laboratory refuses a query no fixture has.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};

use ceyx_accipiter_client::{
    Catalog, CatalogIdentity, CatalogItem, CatalogItemKind, PermissionScope,
};
use ceyx_contracts::document::{ContractName, Node, canonical_bytes, read_open_json_object};
use ceyx_contracts::generated::read_dashboard;

use super::{Documents, call, limits, member, read, session, text, values};
use crate::nodes::{count, items};
use crate::{Plan, PlannedRequest};

/// The laboratory with one fixture, which ends with the test.
struct Laboratory {
    /// Its process.
    process: Child,
    /// Its address, without the scheme.
    address: String,
}

impl Drop for Laboratory {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}

/// The path of the laboratory, which the recipe `laboratory` builds.
fn program() -> PathBuf {
    let path = std::env::var_os("CEYX_LABORATORY");
    PathBuf::from(path.expect("CEYX_LABORATORY: run it by `just test`"))
}

/// The object `text` writes.
fn object(text: &str) -> Node {
    read_open_json_object(text.as_bytes(), limits()).unwrap()
}

/// What the program `fixtures` prints for `arguments`.
fn fixtures(arguments: &[&str]) -> String {
    let command = Command::new(program().with_file_name("fixtures"))
        .args(arguments)
        .output();
    let output = command.unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap()
}

impl Laboratory {
    /// The laboratory that answers from `fixture`.
    fn start(fixture: &str) -> Self {
        let mut process = Command::new(program())
            .args(["--with-parent", "--fixtures", fixture])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut line = String::new();
        BufReader::new(process.stdout.take().unwrap())
            .read_line(&mut line)
            .unwrap();
        let address = text(&object(&line), "address")
            .unwrap()
            .replace("http://", "");
        Self { process, address }
    }

    /// The status and the body of the answer to `method` `path` with `body`.
    fn ask(&self, method: &str, path: &str, body: &str) -> (String, String) {
        let mut stream = TcpStream::connect(&self.address).unwrap();
        let length = body.len();
        write!(
            stream,
            "{method} {path} HTTP/1.1\r\nHost: {}\r\nAuthorization: Bearer invented\r\nContent-Type: application/json\r\nConnection: close\r\nContent-Length: {length}\r\n\r\n{body}",
            self.address
        )
        .unwrap();
        let mut answer = Vec::new();
        stream.read_to_end(&mut answer).unwrap();
        let answer = String::from_utf8_lossy(&answer).into_owned();
        let (head, body) = answer.split_once("\r\n\r\n").unwrap();
        (head.split(' ').nth(1).unwrap().to_owned(), body.to_owned())
    }

    /// The catalog it gives.
    fn catalog(&self) -> Catalog {
        let (status, body) = self.ask("GET", "/v1/catalog", "");
        assert_eq!(status, "200");
        let start = body.find('{').unwrap();
        let whole = object(&body[start..=body.rfind('}').unwrap()]);
        let item = |kind, node: &Node| CatalogItem {
            kind,
            reference: text(node, "reference").unwrap().to_owned(),
            id: None,
            label: text(node, "label").map(str::to_owned),
            unit: None,
            as_read: node.clone(),
        };
        let datasets = items(&whole, "datasets").iter();
        let fields = datasets.flat_map(|dataset| items(dataset, "fields"));
        let fields = fields.map(|node| item(CatalogItemKind::Field, node));
        let metrics = items(&whole, "metrics").iter();
        let metrics = metrics.map(|node| item(CatalogItemKind::Metric, node));
        Catalog {
            identity: CatalogIdentity {
                version: "v1".to_owned(),
                permissions: PermissionScope::PersonOnly,
            },
            items: fields.chain(metrics).collect(),
            as_read: whole.clone(),
        }
    }
}

/// The plan of every panel of the dashboard `name`, and how many questions its fixture has.
fn planned(name: &str, laboratory: &Laboratory) -> (Plan, usize) {
    let definition = fixtures(&["definition", name]);
    let panels = object(&definition);
    let ids = items(&panels, "panels")
        .iter()
        .filter_map(|panel| text(panel, "id"));
    let mut asks = call(&[]);
    asks.asks = ids.map(values).collect::<Vec<_>>().join(",");
    let documents = Documents {
        definition: read(definition.trim(), ContractName::Dashboard, read_dashboard),
        catalog: laboratory.catalog(),
        session: session("2026-07-15T12:00:00Z", "UTC"),
        ..asks.documents()
    };
    let described = object(&fixtures(&["describe", name]));
    (documents.plan(), count(&described, "questions").unwrap())
}

/// Asks the laboratory every query of `plan`, and says which it refused.
fn refused(plan: &Plan, laboratory: &Laboratory) -> Vec<String> {
    let mut refused = Vec::new();
    for query in &plan.queries {
        let PlannedRequest::Query(query) = &query.request else {
            panic!("a query");
        };
        let body = String::from_utf8(canonical_bytes(&query.body)).unwrap();
        let (status, answer) = laboratory.ask("POST", "/v1/query", &body);
        if status != "200" {
            refused.push(format!("{status} {body} {answer}"));
        }
    }
    refused
}

#[test]
fn prf_2_7_prf_2_8_the_planner_plans_the_questions_of_the_dashboards_of_the_laboratory() {
    for (name, questions) in [("dashboard_a", 30), ("dashboard_b", 50)] {
        let laboratory = Laboratory::start(name);
        let (plan, there) = planned(name, &laboratory);
        assert_eq!(
            (plan.queries.len(), there),
            (questions, questions),
            "{name}"
        );
        // Each query is another one, and each is a question of the fixture: they are all of them.
        assert_eq!(refused(&plan, &laboratory), Vec::<String>::new());
    }
}

#[test]
fn prf_2_12_the_laboratory_refuses_a_query_that_no_fixture_has() {
    let laboratory = Laboratory::start("dashboard_a");
    let (mut plan, _) = planned("dashboard_a", &laboratory);
    plan.queries.truncate(1);
    let PlannedRequest::Query(query) = &mut plan.queries[0].request else {
        panic!("a query");
    };
    assert!(member(&query.body, "query").is_some());
    query.body = super::node(
        r#"{"contract":"accipiter.request","contract_version":"1.0.0","query":{"metrics":["amount_99"]}}"#,
    );
    assert_eq!(refused(&plan, &laboratory).len(), 1);
}
