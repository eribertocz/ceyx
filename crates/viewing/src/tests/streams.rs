//! The answers that travel as a stream (CON-10.2, CON-10.16, CON-10.17, CON-32.3).

use std::sync::Arc;
use std::sync::atomic::Ordering;

use ceyx_accipiter_client::ResultFormat;
use ceyx_contracts::document::Node;
use ceyx_contracts::frames::FrameKind;
use ceyx_contracts::generated::PanelResultReceiptRole;

use super::planner::{Asks, comparison, months, one, value};
use super::sink::{Browser, code, count};
use super::world::{World, ana, ask, asks};
use crate::QueryOutcome;
use crate::call::keeping::{Keeping, KeptBytes};
use crate::view::node::{items, member, text};

/// The frames of an answer that travelled as a stream of one part.
const WHOLE: [FrameKind; 3] = [FrameKind::Head, FrameKind::Rows, FrameKind::Tail];

/// A world whose panels `l_1` to `l_8` ask a stream each.
fn world() -> World {
    let world = World::new();
    for line in 1..=8 {
        let request = months(5 + (line - 1) % 4, ResultFormat::Arrow);
        world.planner.tell(&format!("l_{line}"), one(request));
    }
    world
}

/// The kinds of the frames of `ask`, each once.
fn kinds(browser: &Browser, ask: u32) -> Vec<FrameKind> {
    let mut kinds = browser.kinds(ask);
    kinds.retain(|kind| *kind != FrameKind::End);
    kinds.dedup();
    kinds
}

#[tokio::test]
async fn con_10_2_con_10_16_con_10_17_a_stream_is_its_head_its_rows_and_its_verdict() {
    let world = world();
    let opening = world.opened(&ana()).await;
    let call = world.call("c", &opening.open, &asks(&["l_1"])).await;
    let browser = Browser::default();
    call.unwrap().run(&browser).await;
    assert_eq!(kinds(&browser, 0), WHOLE);
    let head = browser.document(FrameKind::Head, 0).unwrap();
    assert_eq!(text(&head, "panel"), Some("l_1"));
    assert_eq!(count(&head, "columns"), 2);
    assert!(member(&head, "state").is_none());
    let tail = browser.document(FrameKind::Tail, 0).unwrap();
    assert_eq!(text(&tail, "verdict"), Some("verified"));
    assert_eq!(text(&tail, "state"), Some("ready"));
    assert_eq!(count(&tail, "receipts"), 1);
    // The bytes are those of an Arrow stream, whole.
    let rows = browser.rows(0);
    assert_eq!(rows[..4], [0xff; 4]);
    assert_eq!(rows[rows.len() - 8..], [0xff, 0xff, 0xff, 0xff, 0, 0, 0, 0]);
    // RCT-2.7: the receipt is read once, after the end.
    assert_eq!(world.laboratory.count("requests", "getReceipt").await, 1);
}

#[tokio::test]
async fn con_10_17_rct_2_5_a_stream_that_fails_after_its_head_says_failed_and_no_receipt() {
    let refused = r#"{"refusal":{"code":"ACC_RCP_NOT_FOUND"}}"#;
    let faults = [
        ("query", r#""wrong_signature""#, "CYX_RCT_INVALID"),
        ("query", r#""changed_value""#, "CYX_RCT_INVALID"),
        ("getReceipt", refused, "CYX_RCT_INVALID"),
    ];
    for (operation, fault, expected) in faults {
        let world = world();
        world.laboratory.fails(&[(operation, 1, fault)]).await;
        let opening = world.opened(&ana()).await;
        let call = world.call("c", &opening.open, &asks(&["l_1"])).await;
        let browser = Browser::default();
        call.unwrap().run(&browser).await;
        assert_eq!(kinds(&browser, 0), WHOLE);
        let tail = browser.document(FrameKind::Tail, 0).unwrap();
        assert_eq!(text(&tail, "verdict"), Some("failed"));
        assert_eq!(code(&tail), expected);
        assert!(member(&tail, "receipts").is_none());
        assert_eq!(browser.end(), Some(1));
        assert_eq!(world.records.refused.lock().unwrap().len(), 1);
    }
}

#[tokio::test]
async fn adm_6_11_rct_2_5_a_stream_refused_in_the_middle_is_counted_as_one_that_was_answered() {
    let mut world = world();
    world.refuse_streams();
    let opening = world.opened(&ana()).await;
    let call = world.call("c", &opening.open, &asks(&["l_1"])).await;
    let browser = Browser::default();
    call.unwrap().run(&browser).await;
    assert_eq!(code(&browser.answer(0)), "CYX_RCT_INVALID");
    assert!(browser.rows(0).is_empty());
    let ended = world.records.ended.lock().unwrap().clone();
    assert_eq!(ended, [QueryOutcome::Answered]);
    assert_eq!(world.records.refused.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn con_10_17_a_stream_cut_in_the_middle_is_never_verified() {
    let world = world();
    world.laboratory.fails(&[("query", 0, r#""cut""#)]).await;
    let opening = world.opened(&ana()).await;
    let call = world.call("c", &opening.open, &asks(&["l_1"])).await;
    let browser = Browser::default();
    call.unwrap().run(&browser).await;
    assert_eq!(
        browser.states()[&0],
        if browser.kinds(0).contains(&FrameKind::Tail) {
            "failed"
        } else {
            "error"
        }
    );
    assert_eq!(browser.end(), Some(1));
}

#[tokio::test]
async fn con_32_3_prf_3_15_case_18_at_most_four_streams_of_an_opening_are_open_at_once() {
    let world = Arc::new(world());
    world.planner.apart.store(true, Ordering::SeqCst);
    let opening = world.opened(&ana()).await;
    // The first four never end by themselves.
    world
        .laboratory
        .fails(&[("getReceipt", 4, r#"{"slow":3600000}"#)])
        .await;
    let six = asks(&["l_1", "l_2", "l_3", "l_4", "l_5", "l_6"]);
    let call = world.call("c", &opening.open, &six).await.unwrap();
    let browser = Arc::new(Browser::default());
    let running = tokio::spawn({
        let browser = Arc::clone(&browser);
        async move { call.run(&*browser).await }
    });
    let heads = || {
        let order = browser.order().into_iter();
        let heads = order.filter(|(kind, _)| *kind == FrameKind::Head);
        heads.map(|(_, ask)| ask).collect::<Vec<_>>()
    };
    while heads().len() < 4 {
        tokio::task::yield_now().await;
    }
    while world.laboratory.count("requests", "getReceipt").await < 4 {
        tokio::task::yield_now().await;
    }
    assert_eq!(world.laboratory.count("requests", "query").await, 4);
    // HTTP case 41: a cancelled stream gives back its place, and another opens.
    let name = crate::CallName::new("c").unwrap();
    let open = opening.open.as_str();
    let mut open_asks = heads();
    for left in [1, 2] {
        let cancelled = format!("l_{}", open_asks.remove(0) + 1);
        crate::Viewing::cancel(&world.viewing, &ana(), open, &name, &cancelled)
            .await
            .unwrap();
        while heads().len() < 4 + left {
            tokio::task::yield_now().await;
        }
    }
    for ask in open_asks {
        let cancelled = format!("l_{}", ask + 1);
        crate::Viewing::cancel(&world.viewing, &ana(), open, &name, &cancelled)
            .await
            .unwrap();
    }
    running.await.unwrap();
    // CON-9.5: the two that took their places are answered, and `end` counts no cancelled one.
    assert_eq!(browser.end(), Some(2));
    assert_eq!(browser.states().len(), 2);
}

#[tokio::test]
async fn con_32_3_one_stream_that_six_panels_need_reaches_them_all() {
    let world = world();
    for panel in 1..=6 {
        let request = months(5, ResultFormat::Arrow);
        world.planner.tell(&format!("l_{panel}"), one(request));
    }
    let opening = world.opened(&ana()).await;
    let six = asks(&["l_1", "l_2", "l_3", "l_4", "l_5", "l_6"]);
    let call = world.call("c", &opening.open, &six).await.unwrap();
    let browser = Browser::default();
    call.run(&browser).await;
    assert_eq!(browser.end(), Some(6));
    assert!(browser.states().values().all(|state| state == "ready"));
    assert!((1..6).all(|ask| browser.rows(ask) == browser.rows(0)));
    // Asked twice: four open at once, and the other two after them.
    assert_eq!(world.laboratory.count("requests", "query").await, 2);
}

#[tokio::test]
async fn con_32_1_case_15_a_fast_document_comes_before_a_slow_stream_asked_first() {
    let world = world();
    world.planner.tell("p_1", one(value(1)));
    // The stream never comes: whoever asked it leaves it once the document is there.
    let never = ("query:p_line_05/marks", 0, r#"{"slow":3600000}"#);
    world.laboratory.fails(&[never]).await;
    let opening = world.opened(&ana()).await;
    let call = world.call("c", &opening.open, &asks(&["l_1", "p_1"])).await;
    let (call, browser) = (call.unwrap(), Browser::default());
    let leaves = async {
        while browser.order().is_empty() {
            tokio::task::yield_now().await;
        }
        assert_eq!(browser.order(), [(FrameKind::Result, 1)]);
        let name = crate::CallName::new("c").unwrap();
        let open = opening.open.as_str();
        crate::Viewing::cancel(&world.viewing, &ana(), open, &name, "l_1")
            .await
            .unwrap();
    };
    tokio::join!(call.run(&browser), leaves);
    assert_eq!(browser.end(), Some(1));
}

#[tokio::test]
async fn con_10_2_a_result_too_large_for_json_is_asked_once_more_as_a_stream() {
    let world = world();
    world
        .planner
        .tell("l_1", one(months(5, ResultFormat::Json)));
    let refusal = r#"{"refusal":{"code":"ACC_REC_RESULT_FORMAT_TOO_LARGE"}}"#;
    world.laboratory.fails(&[("query", 1, refusal)]).await;
    let opening = world.opened(&ana()).await;
    let call = world.call("c", &opening.open, &asks(&["l_1"])).await;
    let browser = Browser::default();
    call.unwrap().run(&browser).await;
    assert_eq!(kinds(&browser, 0), WHOLE);
    assert_eq!(browser.states()[&0], "ready");
    assert_eq!(world.records.defective.load(Ordering::SeqCst), 1);
    world.laboratory.fails(&[("query", 2, refusal)]).await;
    let call = world.call("d", &opening.open, &asks(&["l_1"])).await;
    let browser = Browser::default();
    call.unwrap().run(&browser).await;
    assert_eq!(code(&browser.answer(0)), "CYX_INTERNAL");
}

#[tokio::test]
async fn prf_3_4_the_queries_of_a_call_share_the_bytes_of_the_rows_they_keep() {
    let world = world();
    let opening = world.opened(&ana()).await;
    let call = world.call("c", &opening.open, &asks(&["l_1"])).await;
    let browser = Browser::default();
    call.unwrap().run(&browser).await;
    let rows = browser.rows(0);
    // Room for one result and a half.
    let left = Arc::new(KeptBytes::new(rows.len() * 3 / 2));
    let keep = || {
        let mut keeping = Keeping::new(&left);
        for part in rows.chunks(100) {
            keeping.take(part);
        }
        keeping.kept()
    };
    let first = keep().unwrap();
    assert_eq!(first.rows.len(), 6);
    assert!(keep().is_none());
    assert_eq!(first.columns.len(), 2);
    // What is no longer held gives its bytes back, and so did the one that did not fit.
    drop(first);
    assert!(keep().is_some());
}

#[tokio::test]
async fn con_10_11_a_stream_says_in_its_tail_what_was_calculated_and_what_failed() {
    let world = world();
    let request = months(5, ResultFormat::Arrow);
    world.planner.tell("l_1", Asks::Calculated(request.clone()));
    let queries = vec![
        (PanelResultReceiptRole::Values, request),
        (PanelResultReceiptRole::Comparison, comparison(1)),
    ];
    world.planner.tell("l_2", Asks::Queries(queries));
    let refusal = r#"{"refusal":{"code":"ACC_JOB_PERMISSIONS_CHANGED"}}"#;
    let failure = ("query:p_kpi_01/comparison", 0, refusal);
    world.laboratory.fails(&[failure]).await;
    let opening = world.opened(&ana()).await;
    let asked = [ask("l_1", "l_1"), ask("l_2", "l_2")].join(",");
    let call = world.call("c", &opening.open, &asked).await.unwrap();
    let browser = Browser::default();
    call.run(&browser).await;
    let tail = browser.document(FrameKind::Tail, 0).unwrap();
    let [rank] = items(&tail, "calculated") else {
        panic!("{tail:?}");
    };
    assert_eq!(count(rank, "values"), 6);
    let tail = browser.document(FrameKind::Tail, 1).unwrap();
    assert_eq!(text(&tail, "verdict"), Some("verified"));
    assert_eq!(text(&tail, "state"), Some("partial"));
    assert_eq!(count(&tail, "partial"), 1);
    assert!(matches!(member(&tail, "timing"), Some(Node::Object(_))));
}
