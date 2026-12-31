//! The course of a call: its answers as they come, its cancelling and its limits (CON-9, CON-32).

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use ceyx_contracts::frames::FrameKind;
use ceyx_storage::sequence::SequenceName;

use super::planner::{one, value};
use super::sink::{Browser, code};
use super::world::{World, ana, ask, asks, berto, request, sales};
use crate::view::node::{integer, member, text};
use crate::{CallName, Reader, Viewing, ViewingFailure, check_request};

/// A fault that lasts longer than any test.
const NEVER: &str = r#"{"slow":3600000}"#;

/// The code of a refusal.
fn code_of(failure: ViewingFailure) -> &'static str {
    match failure {
        ViewingFailure::Ceyx(failure) => failure.code_text(),
        other => panic!("{other:?}"),
    }
}

/// Waits until nothing of a call is left, here and in Accipiter, once `left` queries were cancelled.
async fn nothing_is_left(world: &World, left: i64) {
    while world.laboratory.count("cancelled", "query").await != left
        || world.laboratory.running().await != 0
    {
        tokio::task::yield_now().await;
    }
    assert_eq!(world.viewing.sessions_in_course(), []);
    assert_eq!(world.viewing.registry.openings(), 0);
}

#[tokio::test]
async fn con_9_3_criterion_2_a_slow_panel_never_holds_the_others() {
    let world = World::new();
    world.planner.tell("p_2", one(value(2)));
    world
        .laboratory
        .fails(&[("query:p_kpi_02/value", 0, NEVER)])
        .await;
    let opening = world.opened(&ana()).await;
    // The slow one is asked first.
    let call = world.call("c", &opening.open, &asks(&["p_2", "p_1"])).await;
    let call = call.unwrap();
    let browser = Arc::new(Browser::default());
    let running = tokio::spawn({
        let browser = Arc::clone(&browser);
        async move { call.run(&*browser).await }
    });
    browser.has(FrameKind::Result, 1).await;
    assert_eq!(text(&browser.answer(1), "state"), Some("ready"));
    assert_eq!(browser.kinds(0), []);
    // CON-9.5: another server, and another call, answer the same and do nothing.
    let (name, other) = (CallName::new("c").unwrap(), CallName::new("other").unwrap());
    let elsewhere = world.another_server();
    let open = opening.open.as_str();
    elsewhere.cancel(&ana(), open, &name, "p_2").await.unwrap();
    let viewing = &world.viewing;
    viewing.cancel(&ana(), open, &other, "p_2").await.unwrap();
    world.laboratory.runs(1).await;
    // CON-32.2: a cancelled ask has no frame, and `end` does not count it.
    viewing.cancel(&ana(), open, &name, "p_2").await.unwrap();
    running.await.unwrap();
    assert_eq!(browser.end(), Some(1));
    assert_eq!(browser.kinds(0), [FrameKind::End]);
    nothing_is_left(&world, 1).await;
}

#[tokio::test]
async fn con_9_4_con_10_7_an_answer_says_what_was_asked_and_when() {
    let world = World::new();
    let opening = world.opened(&ana()).await;
    let asked = r#"{"ask":"a","part":"values","panel":"p_1","sequence":7}"#;
    let call = world.call("c", &opening.open, asked).await.unwrap();
    let browser = Browser::default();
    call.run(&browser).await;
    let answer = browser.answer(0);
    let texts = ["ask", "panel", "part", "state", "confidence"].map(|name| text(&answer, name));
    let expected = ["a", "p_1", "values", "ready", "verifiable"].map(Some);
    assert_eq!(texts, expected);
    assert_eq!(integer(&answer, "sequence"), Some(7));
    assert!(text(&answer, "data_as_of").is_some());
    assert!(member(&answer, "timing").is_some());
    // CON-10.5: nothing of the query travels.
    let members = ["query", "sql", "error", "partial", "fallback"];
    assert!(members.iter().all(|name| member(&answer, name).is_none()));
}

/// The ways a call ends before its answers.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Ends {
    /// The browser closes it.
    Closed,
    /// The session ends.
    Session,
    /// The opening is closed.
    Opening,
    /// 120 seconds pass.
    Time,
}

#[tokio::test]
async fn con_9_5_prf_4_11_con_14_6_a_call_that_ends_cancels_its_queries_and_leaves_nothing() {
    for ends in [Ends::Closed, Ends::Session, Ends::Opening, Ends::Time] {
        let world = World::new();
        world.planner.apart.store(true, Ordering::SeqCst);
        world.laboratory.fails(&[("query", 0, NEVER)]).await;
        let opening = world.opened(&ana()).await;
        let panels: Vec<String> = (1..=10).map(|panel| format!("p_{panel}")).collect();
        let panels: Vec<&str> = panels.iter().map(String::as_str).collect();
        let before = tasks();
        let call = world.call("c", &opening.open, &asks(&panels)).await;
        let call = call.unwrap();
        let browser = Arc::new(Browser::default());
        let running = tokio::spawn({
            let browser = Arc::clone(&browser);
            async move { call.run(&*browser).await }
        });
        // 7 of the 8 requests at once of the person (PRF-6.15); 3 wait in the queue.
        world.laboratory.runs(7).await;
        match ends {
            Ends::Closed => running.abort(),
            Ends::Session => world.viewing.session_ended(&ana().session),
            Ends::Opening => world.viewing.close(&ana(), &opening.open).await.unwrap(),
            Ends::Time => world.clock.advance(Duration::from_mins(2)),
        }
        let _ = running.await;
        nothing_is_left(&world, 7).await;
        while tasks() > before {
            tokio::task::yield_now().await;
        }
        if ends == Ends::Time {
            assert_eq!(browser.end(), Some(10));
            for ask in 0..10 {
                assert_eq!(code(&browser.answer(ask)), "CYX_ADM_CALL_TIMEOUT");
            }
        } else {
            assert_eq!(browser.order(), [], "{ends:?}");
        }
        assert_eq!(world.laboratory.count("requests", "query").await, 7);
    }
}

/// How many tasks this runtime has.
fn tasks() -> usize {
    tokio::runtime::Handle::current()
        .metrics()
        .num_alive_tasks()
}

#[tokio::test]
async fn con_9_13_prf_6_15_case_17_fifty_queries_never_pass_the_limit_of_the_person() {
    let panels: Vec<String> = (1..=50).map(|panel| format!("p_{panel}")).collect();
    let panels: Vec<&str> = panels.iter().map(String::as_str).collect();
    // While none ends, as many as the limit are sent.
    let world = World::new();
    world.planner.apart.store(true, Ordering::SeqCst);
    world.laboratory.fails(&[("query", 0, NEVER)]).await;
    let opening = world.opened(&ana()).await;
    let call = world.call("c", &opening.open, &asks(&panels)).await;
    let (call, browser) = (call.unwrap(), Browser::default());
    tokio::select! {
        () = call.run(&browser) => panic!("a query ended"),
        () = world.laboratory.runs(7) => {}
    }
    // And each one that ends leaves its place to the next.
    let world = World::new();
    world.planner.apart.store(true, Ordering::SeqCst);
    let opening = world.opened(&ana()).await;
    let call = world.call("c", &opening.open, &asks(&panels)).await;
    let browser = Browser::default();
    call.unwrap().run(&browser).await;
    assert_eq!(browser.end(), Some(50));
    assert!(browser.states().values().all(|state| state == "ready"));
    assert!(world.laboratory.most_at_once().await <= 7);
    assert_eq!(world.laboratory.count("over_limit", "ana").await, 0);
}

#[tokio::test]
async fn con_9_13_case_18_a_query_rejected_for_a_limit_waits_and_shows_no_error() {
    let world = World::new();
    let opening = world.opened(&ana()).await;
    for code in ["ACC_LIM_RATE", "ACC_LIM_CONCURRENCY"] {
        let refusal = format!(r#"{{"refusal":{{"code":"{code}","retry_after_seconds":2}}}}"#);
        world.laboratory.fails(&[("query", 1, &refusal)]).await;
        let asked = world.laboratory.count("requests", "query").await;
        let call = world.call(code, &opening.open, &asks(&["p_1"])).await;
        let (call, browser) = (call.unwrap(), Browser::default());
        let waits = async {
            while world.records.ended.lock().unwrap().len().is_multiple_of(2) {
                tokio::task::yield_now().await;
            }
            assert_eq!(world.laboratory.count("requests", "query").await, asked + 1);
            world.passes(Duration::from_secs(2)).await;
        };
        tokio::join!(call.run(&browser), waits);
        assert_eq!(text(&browser.answer(0), "state"), Some("ready"), "{code}");
    }
}

#[tokio::test]
async fn con_32_2_case_17_a_call_silent_for_15_seconds_writes_a_beat() {
    let world = World::new();
    world.laboratory.fails(&[("query", 0, NEVER)]).await;
    let opening = world.opened(&ana()).await;
    let call = world.call("c", &opening.open, &asks(&["p_1"])).await;
    let (call, browser) = (call.unwrap(), Browser::default());
    let watched = async {
        world.laboratory.runs(1).await;
        world.passes(Duration::from_secs(14)).await;
        assert_eq!(browser.order(), []);
        world.passes(Duration::from_secs(1)).await;
        browser.has(FrameKind::Beat, 0).await;
        world.passes(Duration::from_secs(15)).await;
        while browser.order().len() < 2 {
            tokio::task::yield_now().await;
        }
        world.viewing.session_ended(&ana().session);
    };
    tokio::join!(call.run(&browser), watched);
    assert_eq!(browser.order(), [(FrameKind::Beat, 0); 2]);
}

#[tokio::test]
async fn con_9_13_case_28_the_ask_after_500_waiting_queries_is_told_the_queue_is_full() {
    let world = World::new();
    world.planner.apart.store(true, Ordering::SeqCst);
    world.laboratory.fails(&[("query", 0, NEVER)]).await;
    let (first, second) = (world.opened(&ana()).await, world.opened(&ana()).await);
    let many: Vec<String> = (0..120).map(|it| ask(&format!("a{it}"), "p_1")).collect();
    let many = many.join(",");
    let mut running = tokio::task::JoinSet::new();
    let browser = Arc::new(Browser::default());
    for (name, open) in [("1", &first), ("2", &first), ("3", &first), ("4", &first)] {
        let call = world.call(name, &open.open, &many).await.unwrap();
        running.spawn(async move { call.run(&Browser::default()).await });
    }
    world.laboratory.runs(7).await;
    // 480 less the 7 sent wait: 27 places are left.
    let call = world.call("5", &second.open, &many).await.unwrap();
    let told = Arc::clone(&browser);
    running.spawn(async move { call.run(&*told).await });
    browser.has(FrameKind::Result, 119).await;
    while browser.order().len() < 93 {
        tokio::task::yield_now().await;
    }
    assert_eq!(browser.order().len(), 93);
    let answer = browser.answer(119);
    assert_eq!(code(&answer), "CYX_VIEW_QUEUE_FULL");
    let error = member(&answer, "error").unwrap();
    assert!((1..=60).contains(&integer(error, "retry_after_seconds").unwrap()));
}

#[tokio::test]
async fn adm_5_1_adm_5_3_case_17_the_calls_at_once_of_a_person_are_counted_on_each_server() {
    let mut world = World::new();
    world.most_calls(2);
    let (first, second) = (world.opened(&ana()).await, world.opened(&ana()).await);
    let ask = asks(&["p_1"]);
    let one = world.call("1", &first.open, &ask).await.unwrap();
    let _two = world.call("2", &second.open, &ask).await.unwrap();
    // Another session of the same person counts with them, and another person does not.
    let elsewhere = Reader {
        session: SequenceName::new("session/ana-at-home").unwrap(),
        ..ana()
    };
    let at_home = world.opened(&elsewhere).await;
    for (reader, open) in [(&ana(), &first), (&elsewhere, &at_home)] {
        let asked = request(&open.open, "computer", &ask, "");
        let name = CallName::new("3").unwrap();
        let third = world.viewing.call(reader, name, asked).await;
        let refused = third.err().unwrap().document(&ana().request_id);
        assert_eq!(refused.code, "CYX_ADM_TOO_MANY_REQUESTS");
        assert!(refused.retry_after_seconds.is_some());
    }
    let other = world.opened(&berto()).await;
    let asked = request(&other.open, "computer", &ask, "");
    let name = CallName::new("1").unwrap();
    assert!(world.viewing.call(&berto(), name, asked).await.is_ok());
    // It is not divided: another server counts its own.
    let asked = request(&first.open, "computer", &ask, "");
    let name = CallName::new("3").unwrap();
    let server = world.another_server();
    assert!(server.call(&ana(), name, asked).await.is_ok());
    drop(one);
    assert!(world.call("3", &first.open, &ask).await.is_ok());
}

#[tokio::test]
async fn con_9_16_a_fifth_call_of_an_opening_is_refused_until_one_ends() {
    let world = World::new();
    let opening = world.opened(&ana()).await;
    let open = opening.open.as_str();
    let mut calls = Vec::new();
    for name in ["1", "2", "3", "4"] {
        calls.push(world.call(name, open, &asks(&["p_1"])).await.unwrap());
    }
    let fifth = world.call("5", open, &asks(&["p_1"])).await;
    assert_eq!(code_of(fifth.err().unwrap()), "CYX_VIEW_TOO_MANY_ASKS");
    calls.pop();
    assert!(world.call("5", open, &asks(&["p_1"])).await.is_ok());
}

#[test]
fn con_9_16_case_40_too_many_asks_and_a_repeated_one_are_refused_whole() {
    let refused = |asks: &str| {
        let refused = check_request(&request("o", "computer", asks, "")).unwrap_err();
        let finding = refused.findings().as_slice()[0].clone();
        let place = finding.place().as_str().to_owned();
        (finding.code().as_str(), place, finding.accepted().to_vec())
    };
    let names: Vec<String> = (0..121).map(|it| ask(&format!("a{it}"), "p_1")).collect();
    let most = vec![ceyx_contracts::document::AcceptedValue::Integer(120)];
    assert_eq!(
        refused(&names.join(",")),
        ("CYX_VIEW_TOO_MANY_ASKS", "/asks".to_owned(), most)
    );
    assert!(check_request(&request("o", "computer", &names[1..].join(","), "")).is_ok());
    assert_eq!(
        refused(&asks(&["p_1", "p_2", "p_1"])),
        (
            "CYX_VIEW_ASK_REPEATED",
            "/asks/2/ask".to_owned(),
            Vec::new()
        )
    );
}

#[tokio::test]
async fn con_9_10_case_15_the_opening_of_another_and_a_random_one_answer_the_same() {
    let world = World::new();
    let opening = world.opened(&ana()).await;
    let mut codes = Vec::new();
    for open in [opening.open.as_str(), "AAAAAAAAAAAAAAAAAAAAAA"] {
        let name = CallName::new("c").unwrap();
        let asked = request(open, "computer", &asks(&["p_1"]), "");
        let berto = berto();
        let call = world.viewing.call(&berto, name.clone(), asked).await;
        codes.push(code_of(call.err().unwrap()));
        codes.push(code_of(
            world.viewing.close(&berto, open).await.unwrap_err(),
        ));
        let cancelled = world.viewing.cancel(&berto, open, &name, "p_1").await;
        codes.push(code_of(cancelled.unwrap_err()));
    }
    assert_eq!(codes, ["CYX_VIEW_OPEN_NOT_FOUND"; 6]);
}

#[tokio::test]
async fn con_9_6_case_19_a_hidden_panel_and_one_that_does_not_exist_answer_the_same() {
    let world = World::new();
    let opening = world.opened(&ana()).await;
    let asked = request(
        &opening.open,
        "phone",
        &asks(&["p_hidden", "p_none", "p_1"]),
        "",
    );
    let name = CallName::new("c").unwrap();
    let call = world.viewing.call(&ana(), name, asked).await.unwrap();
    let browser = Browser::default();
    call.run(&browser).await;
    for refused in [0, 1] {
        assert_eq!(code(&browser.answer(refused)), "CYX_VIEW_PANEL_NOT_FOUND");
    }
    assert_eq!(text(&browser.answer(2), "state"), Some("ready"));
    // Nothing is asked for a panel that is refused.
    assert_eq!(world.laboratory.count("requests", "query").await, 1);
    let call = world.call("d", &opening.open, &asks(&["p_hidden"])).await;
    let browser = Browser::default();
    call.unwrap().run(&browser).await;
    assert_eq!(text(&browser.answer(0), "state"), Some("ready"));
}

#[tokio::test]
async fn prf_6_5_a_loaded_server_refuses_what_is_ahead_first_and_searches_after() {
    let world = World::new();
    let opening = world.opened(&ana()).await;
    let asked = [
        r#"{"ask":"a","part":"values","panel":"p_1","sequence":1,"prefetch":true}"#,
        r#"{"ask":"s","part":"members","filter":"f_region","sequence":1,"params":{"search":"n"}}"#,
        r#"{"ask":"v","part":"values","panel":"p_1","sequence":1}"#,
    ];
    // The request that asks is one of those in progress: 70 and 80 of each 100 are the others.
    for (requests, refused) in [(7, 0), (8, 1), (9, 2)] {
        let places: Vec<_> = (0..requests)
            .map(|_| world.load.start_request(None).unwrap())
            .collect();
        let call = world.call("c", &opening.open, &asked.join(",")).await;
        let browser = Browser::default();
        call.unwrap().run(&browser).await;
        let states = browser.states();
        let failed = states.values().filter(|state| *state == "error").count();
        assert_eq!(failed, refused, "{requests}: {states:?}");
        assert_eq!(states[&2], "ready");
        drop(places);
    }
}

#[tokio::test]
async fn con_9_8_what_changed_and_stored_states_wait_for_their_version() {
    let world = World::new();
    let opening = world.opened(&ana()).await;
    let more = r#","compare_to":{"previous_visit":true}"#;
    let asked = request(&opening.open, "computer", &asks(&["p_1"]), more);
    let name = CallName::new("c").unwrap();
    let call = world.viewing.call(&ana(), name.clone(), asked).await;
    let browser = Browser::default();
    call.unwrap().run(&browser).await;
    let answer = browser.answer(0);
    assert_eq!(code(&answer), "CYX_NOT_YET_AVAILABLE");
    let error = member(&answer, "error").unwrap();
    assert_eq!(text(error, "available_in"), Some("0.8.0"));
    let mut asked = request(&opening.open, "computer", &asks(&["p_1"]), "");
    asked.view.state = None;
    asked.view.stored = Some("s".to_owned());
    let call = world.viewing.call(&ana(), name, asked).await;
    assert_eq!(code_of(call.err().unwrap()), "CYX_VIEW_STORED_NOT_FOUND");
    let mut other = sales();
    other.dashboard = ceyx_contracts::document::Identifier::parse("d_other").unwrap();
    let opened = world.viewing.open(&ana(), other).await;
    assert_eq!(code_of(opened.unwrap_err()), "CYX_LIB_NOT_FOUND");
}

#[tokio::test]
async fn con_32_6_a_browser_that_takes_no_more_does_not_hold_the_call_for_ever() {
    let world = World::new();
    let opening = world.opened(&ana()).await;
    let call = world.call("c", &opening.open, &asks(&["p_1"])).await;
    let (call, browser) = (call.unwrap(), Browser::default());
    browser.is_slow.store(true, Ordering::SeqCst);
    let time = async {
        while world.records.ended.lock().unwrap().is_empty() {
            tokio::task::yield_now().await;
        }
        world.passes(Duration::from_secs(130)).await;
    };
    tokio::join!(call.run(&browser), time);
    assert_eq!(browser.order(), []);
    let call = world.call("d", &opening.open, &asks(&["p_1"])).await;
    browser.is_slow.store(false, Ordering::SeqCst);
    browser.is_closed.store(true, Ordering::SeqCst);
    call.unwrap().run(&browser).await;
    assert_eq!(world.viewing.sessions_in_course(), []);
}
