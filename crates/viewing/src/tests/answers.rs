//! What an answer says: its states, its receipts and its errors (CON-10).

use std::sync::atomic::Ordering;

use ceyx_accipiter_client::ResultFormat;
use ceyx_contracts::document::{Identifier, Node};
use ceyx_contracts::error::ErrorClass;
use ceyx_contracts::generated::{Instant, PanelResultReceiptRole};

use super::planner::{Asks, comparison, months, one, unknown, value, values};
use super::sink::{Browser, code, count};
use super::world::{World, ana, asks};
use crate::QueryOutcome;
use crate::view::node::{integer, items, member, text};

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
async fn con_10_8_con_10_13_err_3_3_part_of_the_queries_failed_and_the_errors_keep_their_code() {
    let world = World::new();
    let two = |request| {
        Asks::Queries(vec![
            (PanelResultReceiptRole::Values, request),
            (PanelResultReceiptRole::Comparison, comparison(1)),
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
    assert!(member(upstream, "diagnostics").is_none(), "no name");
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
        (PanelResultReceiptRole::Values, value(1)),
        (PanelResultReceiptRole::Comparison, comparison(1)),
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
    assert_eq!(text(column, "name"), Some("amount_01_of_0"));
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
async fn con_10_19_each_other_query_of_a_card_is_a_part_with_its_columns_and_its_receipt() {
    let world = World::new();
    let queries = vec![
        (PanelResultReceiptRole::Values, value(1)),
        (PanelResultReceiptRole::Comparison, comparison(1)),
        // The same query as the value: one receipt for both.
        (PanelResultReceiptRole::Reference, value(1)),
        (PanelResultReceiptRole::Trend, months(5, ResultFormat::Json)),
    ];
    world.planner.tell("p_1", Asks::Queries(queries.clone()));
    world.planner.tell("l_1", Asks::Queries(queries));
    let browser = answered(&world, &asks(&["p_1", "l_1"])).await;
    let card = browser.answer(0);
    assert_eq!(text(&card, "state"), Some("ready"));
    assert_eq!(roles(&card), ["values", "comparison", "trend"]);
    let parts = items(&card, "parts").iter();
    let found: Vec<_> = parts
        .map(|part| {
            let receipt = integer(part, "receipt").unwrap();
            (text(part, "role").unwrap(), receipt, count(part, "rows"))
        })
        .collect();
    let expected = [("comparison", 1, 1), ("reference", 0, 1), ("trend", 2, 6)];
    assert_eq!(found, expected);
    // Every column of the answer has another name.
    let names = items(&card, "parts").iter().chain([&card]);
    let names = names.flat_map(|part| items(part, "columns"));
    let names: Vec<&str> = names.map(|column| text(column, "name").unwrap()).collect();
    let different: std::collections::BTreeSet<&str> = names.iter().copied().collect();
    assert_eq!(names.len(), different.len(), "{names:?}");
    // Only a card has parts.
    assert!(member(&browser.answer(1), "parts").is_none());
}

#[tokio::test]
async fn con_10_19_case_30_a_part_that_failed_is_only_in_partial_with_its_item() {
    let world = World::new();
    world.planner.tell("p_1", Asks::NotAsked);
    let queries = vec![
        (PanelResultReceiptRole::Values, value(1)),
        (PanelResultReceiptRole::Secondary, value(3)),
        (
            PanelResultReceiptRole::Secondary,
            values("stores.region", "no region has this"),
        ),
        (
            PanelResultReceiptRole::Secondary,
            unknown(ResultFormat::Json),
        ),
    ];
    world.planner.tell("p_2", Asks::Queries(queries));
    let browser = answered(&world, &asks(&["p_1", "p_2"])).await;
    let not_asked = browser.answer(0);
    assert_eq!(text(&not_asked, "state"), Some("partial"));
    let [failed] = items(&not_asked, "partial") else {
        panic!("{not_asked:?}");
    };
    assert_eq!(code(failed), "CYX_CHT_COMPARISON_NO_RANGE");
    let item = member(failed, "item").unwrap();
    assert_eq!(text(item, "place"), Some("comparisons"));
    let partial = browser.answer(1);
    assert_eq!(text(&partial, "state"), Some("partial"));
    let rows: Vec<usize> = items(&partial, "parts")
        .iter()
        .map(|part| count(part, "rows"))
        .collect();
    assert_eq!(rows, [1, 0]);
    assert_eq!(count(&partial, "receipts"), 3);
    let [failed] = items(&partial, "partial") else {
        panic!("{partial:?}");
    };
    assert_eq!(text(failed, "role"), Some("secondary"));
    assert!(member(failed, "item").is_some());
}

#[tokio::test]
async fn con_10_19_a_part_with_a_row_more_than_it_may_have_was_cut_and_failed() {
    let world = World::new();
    let queries = |trend| {
        vec![
            (PanelResultReceiptRole::Values, value(1)),
            (PanelResultReceiptRole::Trend, trend),
        ]
    };
    let trend = || months(5, ResultFormat::Json);
    world.planner.tell("p_1", Asks::AtMost(6, queries(trend())));
    world.planner.tell("p_2", Asks::AtMost(5, queries(trend())));
    let only = vec![(PanelResultReceiptRole::Values, trend())];
    world.planner.tell("p_3", Asks::AtMost(5, only));
    let browser = answered(&world, &asks(&["p_1", "p_2", "p_3"])).await;
    assert_eq!(text(&browser.answer(0), "state"), Some("ready"));
    let cut = browser.answer(1);
    assert_eq!(text(&cut, "state"), Some("partial"));
    assert!(member(&cut, "parts").is_none());
    assert_eq!(roles(&cut), ["values"]);
    let [failed] = items(&cut, "partial") else {
        panic!("{cut:?}");
    };
    assert_eq!(text(failed, "role"), Some("trend"));
    assert_eq!(code(failed), "CYX_ADM_CALL_TOO_LARGE");
    // A value that was cut is never shown as if it were whole.
    assert_eq!(code(&browser.answer(2)), "CYX_ADM_CALL_TOO_LARGE");
}

#[tokio::test]
async fn kpi_1_2_criterion_11_nothing_is_calculated_while_the_period_is_in_progress() {
    let world = World::new();
    let first = answered(&world, &asks(&["p_9"])).await.answer(0);
    let data = text(&first, "data_as_of").unwrap().to_owned();
    let instant = |text: &str| Some(Instant::parse(text).unwrap());
    world.planner.tell("p_1", Asks::Compared(None));
    world.planner.tell("p_2", Asks::Compared(instant(&data)));
    let later = Asks::Compared(instant("2099-01-01T00:00:00Z"));
    world.planner.tell("p_3", later);
    let browser = answered(&world, &asks(&["p_1", "p_2", "p_3"])).await;
    for (ask, calculated) in [(0, 1), (1, 1), (2, 0)] {
        let answer = browser.answer(ask);
        assert_eq!(text(&answer, "state"), Some("ready"));
        assert_eq!(count(&answer, "parts"), 1);
        assert_eq!(count(&answer, "calculated"), calculated, "{ask}");
    }
    let answer = browser.answer(0);
    let difference = &items(&answer, "calculated")[0];
    assert_eq!(text(difference, "kind"), Some("difference"));
    let of = items(difference, "of");
    let expected = ["amount_01_of_0", "amount_01_of_1"].map(|name| Node::Text(name.to_owned()));
    assert_eq!(of, expected);
    // Without the part it is compared with there is nothing to calculate, and the rest stays.
    let refusal = r#"{"refusal":{"code":"ACC_JOB_PERMISSIONS_CHANGED"}}"#;
    let failure = ("query:p_kpi_01/comparison", 0, refusal);
    world.laboratory.fails(&[failure]).await;
    let answer = answered(&world, &asks(&["p_1"])).await.answer(0);
    assert_eq!(text(&answer, "state"), Some("partial"));
    assert!(member(&answer, "calculated").is_none());
}

#[tokio::test]
async fn eng_3_10_nothing_an_answer_is_made_with_shows_a_token_or_a_ticket() {
    let world = World::new();
    let opening = world.opened(&ana()).await;
    let stored = world.sessions.opening_now(&ana().session, &opening.open);
    let written = format!("{:?}{:?}{:?}", opening, stored, ana());
    let ticket = stored.unwrap().ticket;
    assert!(!written.contains(ticket.expose()));
    assert!(!written.contains("eyJzdWIi"));
}
