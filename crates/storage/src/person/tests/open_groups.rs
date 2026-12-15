//! `open_groups` of a dashboard's side bar, written by 0.1.0: read and kept as it is
//! (CON-1.15).

use ceyx_contracts::document::{Identifier, Node, canonical_bytes};
use ceyx_contracts::generated::StepBody;

use super::{Ports, identifier, person_sequence};
use crate::person::{HeldPerson, change_person, read_person};
use crate::sequence::tests::fake_store::FakeStore;
use crate::sequence::{NewStep, StepHolding, WriteOutcome};

/// The text node of `text`.
fn text(text: &str) -> Node {
    Node::Text(text.to_owned())
}

/// The object node of `properties`.
fn object(properties: Vec<(&str, Node)>) -> Node {
    Node::Object(
        properties
            .into_iter()
            .map(|(name, node)| (name.to_owned(), node))
            .collect(),
    )
}

/// The list node of the identifiers `identifiers`.
fn list(identifiers: &[&str]) -> Node {
    Node::List(identifiers.iter().map(|one| text(one)).collect())
}

/// The record of an invented person as a document, built by hand as a server wrote it: the
/// side bar of the dashboard `d_sales` holds two pinned tabs and, when given, `open_groups`.
fn person_document(open_groups: Option<&[&str]>) -> Node {
    let mut dashboard = vec![("pinned_tabs", list(&["t_first", "t_second"]))];
    if let Some(groups) = open_groups {
        dashboard.push(("open_groups", list(groups)));
    }
    let dashboards = object(vec![("d_sales", object(dashboard))]);
    let side_bar = object(vec![("dashboards", dashboards)]);
    let identity = object(vec![
        ("issuer", text("https://login.example.invalid/tenant")),
        ("subject", text("person-0001")),
    ]);
    object(vec![
        ("contract", text("ceyx.person")),
        ("contract_version", text("1.0.0")),
        ("id", identity),
        ("last_sign_in", text("2026-12-10")),
        ("preferences", object(vec![("side_bar", side_bar)])),
    ])
}

/// Writes `document` as the first state of the person's sequence on `store`, as another server
/// would have, and answers the record read from it.
async fn read_after_writing(store: &FakeStore, ports: &Ports, document: Node) -> HeldPerson {
    let step = NewStep {
        holding: StepHolding::State(StepBody {
            contract: "ceyx.person".to_owned(),
            contract_version: "1.0.0".to_owned(),
            as_read: document,
        }),
        record_id: None,
        claim: None,
    };
    let outcome = ports
        .writer(store)
        .write(&person_sequence(), None, step)
        .await
        .unwrap();
    assert!(matches!(outcome, WriteOutcome::Written(_)));
    read_person(store, &person_sequence()).await.unwrap()
}

/// The `open_groups` the record `held` holds for the dashboard `d_sales`.
fn open_groups_of(held: &HeldPerson) -> Option<Vec<Identifier>> {
    let side_bar = held.record()?.preferences.side_bar.as_ref()?;
    let dashboard = side_bar.dashboards.as_ref()?.get(&identifier("d_sales"))?;
    dashboard.open_groups.clone()
}

/// The canonical bytes of the record the server writes back, unchanged, on the state `read`.
async fn written_back(store: &FakeStore, ports: &Ports, read: &HeldPerson) -> Vec<u8> {
    let record = read.record().unwrap();
    let held = change_person(&ports.writer(store), &person_sequence(), read, record)
        .await
        .unwrap();
    let step = held.last().unwrap();
    assert_eq!(step.number().get(), 2);
    canonical_bytes(&step.document().body.as_ref().unwrap().as_read)
}

/// A record written with `open_groups`, as 0.1.0 wrote it, is read, and is written back with
/// the same `open_groups`.
#[tokio::test]
async fn con_1_15_a_record_with_open_groups_is_read_and_written_back_with_them() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    let groups = ["g_region", "g_channel"];
    let document = person_document(Some(&groups));
    let read = read_after_writing(&store, &ports, document.clone()).await;
    assert_eq!(
        open_groups_of(&read),
        Some(vec![identifier("g_region"), identifier("g_channel")])
    );
    let bytes = written_back(&store, &ports, &read).await;
    assert_eq!(bytes, canonical_bytes(&document));
    let again = read_person(&store, &person_sequence()).await.unwrap();
    assert_eq!(open_groups_of(&again), open_groups_of(&read));
}

/// A record without `open_groups` is read, and is written back without it.
#[tokio::test]
async fn con_1_15_a_record_without_open_groups_is_read_and_written_without_it() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    let document = person_document(None);
    let read = read_after_writing(&store, &ports, document.clone()).await;
    assert_eq!(open_groups_of(&read), None);
    let bytes = written_back(&store, &ports, &read).await;
    assert_eq!(bytes, canonical_bytes(&document));
    assert!(!bytes.windows(11).any(|window| window == b"open_groups"));
}
