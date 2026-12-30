//! The receipt belongs to the request (RCT-2.4), and what the answer of a panel takes from it.

use ceyx_accipiter_client::{RequestIdentifier, SessionIdentifier};
use ceyx_contracts::document::{AccipiterValue, Node};
use ceyx_contracts::generated::{Instant, PanelResultConfidence, PanelResultNoticesItem};

use super::vectors::vector;
use super::world::{World, expected, json, receipt_of, text};
use crate::{CheckReceipts, ExpectedReceipt, ReceiptRefusal, ResultPart};

const NULL: Node = Node::Value(AccipiterValue::Null);
const ANOTHER: &str = "0193a1b2-0000-7e4f-8a5b-6c7d8e9f0a1b";

#[tokio::test]
async fn rct_2_4_test_case_4_a_valid_receipt_of_another_request_or_session_is_refused() {
    let world = World::new();
    for (member, value) in [
        ("receipt_id", text(ANOTHER)),
        ("session_id", text(ANOTHER)),
        ("session_id", NULL),
    ] {
        let receipt = receipt_of(&vector("one-row"), &[(member, value)]);
        assert_eq!(world.check(receipt).await, Err(ReceiptRefusal::Invalid));
    }
}

#[tokio::test]
async fn rct_2_4_an_answer_to_another_request_than_the_expected_one_is_refused() {
    let world = World::new();
    let result = json(vector("one-row"), receipt_of(&vector("one-row"), &[]));
    let other_request = ExpectedReceipt {
        request_id: RequestIdentifier(ANOTHER.to_owned()),
        ..expected()
    };
    let other_session = ExpectedReceipt {
        session: SessionIdentifier(ANOTHER.to_owned()),
        ..expected()
    };
    for expected in [other_request, other_session] {
        let verdict = world.checker.check_json(result.clone(), expected).await;
        assert_eq!(verdict, Err(ReceiptRefusal::Invalid));
    }
}

#[tokio::test]
async fn rct_2_3_rct_2_4_test_case_16_a_page_has_the_receipt_of_its_own_answer() {
    let world = World::new();
    let page = vector("one-row");
    // The receipt of a page signs the whole result, of three rows, and the page.
    let of_page = |changes: &[(&'static str, Node)]| {
        let mut members = vec![("result.page_fingerprint", text(&page.fingerprint))];
        members.extend_from_slice(changes);
        receipt_of(&vector("rows-in-order"), &members)
    };
    let of_another = text(&vector("empty").fingerprint);
    let cases = [
        (of_page(&[]), ResultPart::Page, true),
        // Never taken for a whole result, nor a whole result for a page.
        (of_page(&[]), ResultPart::Whole, false),
        (receipt_of(&page, &[]), ResultPart::Page, false),
        // The identifier of the set of pages.
        (
            of_page(&[("receipt_id", text(ANOTHER))]),
            ResultPart::Page,
            false,
        ),
        (
            of_page(&[("result.page_fingerprint", of_another)]),
            ResultPart::Page,
            false,
        ),
    ];
    for (receipt, part, accepted) in cases {
        let expected = ExpectedReceipt { part, ..expected() };
        let result = json(page.clone(), receipt);
        let verdict = world.checker.check_json(result, expected).await;
        assert_eq!(verdict.is_ok(), accepted, "{part:?}: {verdict:?}");
    }
}

#[tokio::test]
async fn con_10_7_a_verified_receipt_gives_what_the_answer_takes_from_it() {
    let world = World::new();
    let live = [
        ("freshness.data_as_of", NULL),
        ("confidence", text("not_reproducible")),
        (
            "notices",
            Node::List(vec![text("live_tables"), text("past_session")]),
        ),
        ("cache", Node::Boolean(false)),
    ];
    let example = world
        .check(receipt_of(&vector("one-row"), &[]))
        .await
        .unwrap();
    assert_eq!(example.request_id(), &expected().request_id);
    let as_of = example.data_as_of().map(Instant::as_str);
    assert_eq!(as_of, Some("2026-11-28T05:40:00Z"));
    assert_eq!(example.confidence(), PanelResultConfidence::Verifiable);
    assert!(example.notices().is_empty() && example.from_cache());

    let live = world
        .check(receipt_of(&vector("one-row"), &live))
        .await
        .unwrap();
    assert_eq!(live.data_as_of(), None);
    assert_eq!(live.confidence(), PanelResultConfidence::NotReproducible);
    let notices = [
        PanelResultNoticesItem::LiveTables,
        PanelResultNoticesItem::PastSession,
    ];
    assert_eq!(live.notices(), notices);
    assert!(!live.from_cache());
}

#[tokio::test]
async fn rct_2_5_a_signed_document_that_is_not_of_the_contract_is_refused() {
    let world = World::new();
    for (member, value) in [
        ("contract", text("accipiter.session_summary")),
        ("contract_version", text("2.0.0")),
        ("delivered_at", text("today")),
        ("confidence", text("probably")),
        ("notices", Node::List(vec![text("unheard_of")])),
        ("notices", text("live_tables")),
        ("freshness", text("yesterday")),
        ("freshness.data_as_of", text("yesterday")),
        ("cache", text("true")),
        ("result.rows", text("1")),
        ("result.page_fingerprint", Node::Boolean(false)),
        ("session_id", Node::Boolean(true)),
    ] {
        let receipt = receipt_of(&vector("one-row"), &[(member, value)]);
        let verdict = world.check(receipt).await;
        assert_eq!(verdict, Err(ReceiptRefusal::Invalid), "{member}");
    }
}
