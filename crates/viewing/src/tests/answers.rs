//! What an answer says: its states, its receipts and its errors (CON-10).

use std::sync::atomic::Ordering;

use ceyx_accipiter_client::ResultFormat;
use ceyx_contracts::document::{Identifier, Node};
use ceyx_contracts::error::ErrorClass;
use ceyx_contracts::generated::PanelResultReceiptRole;

use super::planner::{Asks, comparison, months, one, unknown, value, values};
use super::sink::{Browser, code, count};
use super::world::{World, ana, asks};
use crate::QueryOutcome;
use crate::view::node::{items, member, text};

/// What a browser receives of the call that asks `asks`.
async fn answered(world: &World, asks: &str) -> Browser {
    let opening = world.opened(&ana()).await;
    let call = world.call("c", &opening.open, asks).await.unwrap();
    let browser = Browser::default();
    call.run(&browser).await;
    browser
}

/// The ask of the members of the filter, with the parameters `params`.
fn members_ask(params: &str) -> String {
    format!(r#"{{"ask":"m","part":"members","filter":"f_region","sequence":1,"params":{params}}}"#)
}

/// The roles of the receipts of `answer`.
fn roles(answer: &Node) -> Vec<&str> {
    let receipts = items(answer, "receipts").iter();
    receipts
        .map(|receipt| text(receipt, "role").unwrap())
        .collect()
}

#[tokio::test]
async fn con_10_1_rct_2_5_criterion_3_a_refused_receipt_shows_no_figure_and_its_neighbors_do() {
    for fault in [r#""changed_value""#, r#""wrong_signature""#] {
        let world = World::new();
        world.planner.tell("p_2", one(value(2)));
        let failure = ("query:p_kpi_02/value", 0, fault);
        world.laboratory.fails(&[failure]).await;
        let browser = answered(&world, &asks(&["p_1", "p_2"])).await;
        assert_eq!(text(&browser.answer(0), "state"), Some("ready"));
        let refused = browser.answer(1);
        assert_eq!(code(&refused), "CYX_RCT_INVALID");
        for figure in ["rows", "columns", "receipts", "calculated"] {
            assert!(member(&refused, figure).is_none(), "{figure}");
        }
        let records = world.records.refused.lock().unwrap();
        let [(person, request, neighbor)] = records.as_slice() else {
            panic!("{records:?}");
        };
        assert_eq!(person, "ana");
        assert_eq!(request, "0190a000-0000-7000-8000-000000000001");
        assert!(!neighbor.is_empty() && neighbor != request);
    }
}

#[tokio::test]
async fn con_10_4_a_filter_without_value_asks_nothing_and_no_rows_have_a_receipt() {
    let world = World::new();
    let region = Identifier::parse("f_region").unwrap();
    world.planner.tell("p_1", Asks::Waits(vec![region]));
    world
        .planner
        .tell("p_2", one(values("stores.region", "no region has this")));
    let browser = answered(&world, &asks(&["p_1", "p_2"])).await;
    let waiting = browser.answer(0);
    assert_eq!(text(&waiting, "state"), Some("waiting_for_filter"));
    assert_eq!(
        items(&waiting, "waiting_for"),
        [Node::Text("f_region".to_owned())]
    );
    assert!(member(&waiting, "receipts").is_none());
    let empty = browser.answer(1);
    assert_eq!(text(&empty, "state"), Some("no_results"));
    assert_eq!(count(&empty, "receipts"), 1);
    assert!(member(&empty, "rows").is_none());
    assert_eq!(world.laboratory.count("requests", "query").await, 0);
}

#[tokio::test]
async fn con_10_8_con_10_13_part_of_the_queries_failed_and_the_errors_keep_their_code() {
    let world = World::new();
    let two = |request| {
        Asks::Queries(vec![
            (PanelResultReceiptRole::Comparison, comparison(1)),
            (PanelResultReceiptRole::Values, request),
        ])
    };
    world.planner.tell("p_1", two(value(1)));
    world.planner.tell("p_2", two(unknown(ResultFormat::Json)));
    let changed = r#"{"refusal":{"code":"ACC_JOB_PERMISSIONS_CHANGED"}}"#;
    let failure = ("query:p_kpi_01/comparison", 1, changed);
    world.laboratory.fails(&[failure]).await;
    let browser = answered(&world, &asks(&["p_1", "p_2", "p_3"])).await;
    let partial = browser.answer(0);
    assert_eq!(text(&partial, "state"), Some("partial"));
    assert_eq!(count(&partial, "rows"), 1);
    assert_eq!(roles(&partial), ["values"]);
    let [failed] = items(&partial, "partial") else {
        panic!("{partial:?}");
    };
    assert_eq!(text(failed, "role"), Some("comparison"));
    assert_eq!(code(failed), "ACC_JOB_PERMISSIONS_CHANGED");
    let error = member(failed, "error").unwrap();
    assert_eq!(text(error, "class"), Some("not_allowed"));
    let upstream = member(error, "upstream").unwrap();
    assert!(member(upstream, "location").is_none());
    // The query of the values failed: nothing can be shown, and the place is of the definition.
    let refused = browser.answer(1);
    assert_eq!(text(&refused, "state"), Some("error"));
    assert!(member(&refused, "partial").is_none());
    let error = member(&refused, "error").unwrap();
    assert_ne!(text(error, "source"), Some("ceyx"));
    let place = member(error, "upstream").and_then(|upstream| text(upstream, "location"));
    assert_eq!(place, Some("/panels/0"));
    assert_eq!(text(&browser.answer(2), "state"), Some("ready"));
    // ERR-3.4: a name the model no longer has is no defect of Ceyx.
    assert_eq!(text(error, "class"), Some("model_changed"));
    assert_eq!(world.records.defective.load(Ordering::SeqCst), 0);
    let ended = world.records.ended.lock().unwrap();
    assert!(ended.contains(&QueryOutcome::Failed(ErrorClass::NotAllowed)));
    assert!(ended.contains(&QueryOutcome::Answered));
}

#[tokio::test]
async fn con_10_7_every_query_of_an_answer_has_its_receipt_and_its_role() {
    let world = World::new();
    let queries = vec![
        (PanelResultReceiptRole::Comparison, comparison(1)),
        (PanelResultReceiptRole::Values, value(1)),
        (PanelResultReceiptRole::Reference, value(3)),
    ];
    world.planner.tell("p_1", Asks::Queries(queries));
    // CON-9.3: the same query of two panels is sent once.
    let browser = answered(&world, &asks(&["p_1", "p_2"])).await;
    let answer = browser.answer(0);
    assert_eq!(roles(&answer), ["values", "comparison", "reference"]);
    assert_eq!(items(&answer, "rows"), items(&browser.answer(1), "rows"));
    assert_eq!(world.laboratory.count("requests", "query").await, 3);
    let [column] = items(&answer, "columns") else {
        panic!("one column");
    };
    assert_eq!(text(column, "name"), Some("amount_01"));
    assert_eq!(text(column, "label"), Some("Label of amount_01"));
    let first = &items(&answer, "receipts")[0];
    let written = text(first, "receipt").unwrap();
    assert_eq!(written.split('.').count(), 3);
}

#[tokio::test]
async fn con_9_14_case_21_a_filter_offers_its_members_and_says_which_have_data() {
    let world = World::new();
    let members = |contains| {
        (
            PanelResultReceiptRole::Members,
            values("stores.region", contains),
        )
    };
    world
        .planner
        .tell("f_region", Asks::Queries(vec![members("")]));
    let whole = answered(&world, &members_ask("{}")).await.answer(0);
    assert_eq!(text(&whole, "state"), Some("ready"));
    assert_eq!(text(&whole, "filter"), Some("f_region"));
    assert!(member(&whole, "panel").is_none());
    let offered = items(&whole, "members");
    assert!(offered.len() > 1);
    assert_eq!(text(&offered[0], "label"), text(&offered[0], "value"));
    assert!(member(&offered[0], "has_data").is_none());
    let more = member(&whole, "more").unwrap();
    assert_eq!(member(more, "remain"), Some(&Node::Boolean(false)));
    assert!(member(more, "after").is_none());
    // The second query, under the other filters, finds only the first of them.
    let first = text(&offered[0], "label").unwrap();
    let with_data = (
        PanelResultReceiptRole::HasData,
        values("stores.region", first),
    );
    let queries = vec![members(""), with_data];
    world.planner.tell("f_region", Asks::Queries(queries));
    let marked = answered(&world, &members_ask(r#"{"with_data":true}"#)).await;
    let marked = marked.answer(0);
    assert_eq!(roles(&marked), ["members", "has_data"]);
    let has_data = |place: usize| member(&items(&marked, "members")[place], "has_data");
    assert_eq!(has_data(0), Some(&Node::Boolean(true)));
    assert_eq!(has_data(1), Some(&Node::Boolean(false)));
}

#[tokio::test]
async fn con_10_10_con_10_11_what_ceyx_calculates_goes_beside_the_values() {
    let world = World::new();
    world
        .planner
        .tell("l_1", Asks::Calculated(months(5, ResultFormat::Json)));
    let answer = answered(&world, &asks(&["l_1"])).await.answer(0);
    assert_eq!(count(&answer, "rows"), 6);
    let [rank] = items(&answer, "calculated") else {
        panic!("one calculated column");
    };
    assert_eq!(text(rank, "kind"), Some("rank"));
    assert_eq!(count(rank, "values"), 6);
}

#[tokio::test]
async fn pri_15_nothing_an_answer_is_made_with_shows_a_token_or_a_ticket() {
    let world = World::new();
    let opening = world.opened(&ana()).await;
    let stored = world.sessions.opening_now(&ana().session, &opening.open);
    let written = format!("{:?}{:?}{:?}", opening, stored, ana());
    let ticket = stored.unwrap().ticket;
    assert!(!written.contains(ticket.expose()));
    assert!(!written.contains("eyJzdWIi"));
}
