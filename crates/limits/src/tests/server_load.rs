//! The maximums of a server and the order it refuses work in (PRF-6.1 to PRF-6.13, ADM-5.4).

use std::sync::{Arc, Mutex};

use ceyx_contracts::error::{ErrorClass, Failure, RetryAfterSeconds};

use crate::{HeldPlace, Maximums, REFUSAL_ORDER, RefusalShares, ServerLoad, WorkClass};

/// The classes refused, in the order they were.
type Refused = Arc<Mutex<Vec<WorkClass>>>;

/// A load of `maximums`, and the classes it refuses.
fn load_of(maximums: Maximums) -> (Arc<ServerLoad>, Refused) {
    let refused = Refused::default();
    let told = Arc::clone(&refused);
    let load = ServerLoad::new(maximums, move |class| told.lock().unwrap().push(class));
    (Arc::new(load), refused)
}

/// The maximums by default with room for `requests` and `event_streams`.
fn maximums(requests: u32, event_streams: u32) -> Maximums {
    Maximums {
        requests,
        event_streams,
        ..Maximums::default()
    }
}

/// `count` requests of no class in progress on `load`.
fn requests(load: &Arc<ServerLoad>, count: u32) -> Vec<HeldPlace> {
    (0..count)
        .map(|_| load.start_request(None).unwrap())
        .collect()
}

/// Fails when `failure` is not `CYX_ADM_OVERLOADED` with the wait `seconds`.
fn assert_overloaded(failure: &Failure, seconds: u32) {
    assert_eq!(failure.code_text(), "CYX_ADM_OVERLOADED");
    assert_eq!(failure.class(), ErrorClass::Unavailable);
    assert_eq!(failure.retry_after_seconds().unwrap().get(), seconds);
}

#[test]
fn prf_6_2_prf_6_4_test_case_27_request_2001_is_refused_at_once_with_a_wait_of_1_second() {
    let (load, refused) = load_of(Maximums::default());
    let mut held = requests(&load, 2_000);
    assert_overloaded(&load.start_request(None).unwrap_err(), 1);
    assert_eq!(load.requests_in_progress(), 2_000);
    held.pop();
    held.push(load.start_request(None).unwrap());
    assert!(refused.lock().unwrap().is_empty(), "it is of no class");
    drop(held);
    assert_eq!(load.requests_in_progress(), 0);
}

#[test]
fn prf_6_1_prf_6_3_event_stream_10001_is_refused_and_requests_go_on() {
    let (load, refused) = load_of(Maximums::default());
    let mut streams: Vec<_> = (0..10_000)
        .map(|_| load.open_event_stream().unwrap())
        .collect();
    assert_overloaded(&load.open_event_stream().unwrap_err(), 1);
    assert!(load.start_request(Some(WorkClass::Panels)).is_ok());
    streams.pop();
    assert_eq!(load.event_streams_open(), 9_999);
    assert!(load.open_event_stream().is_ok());
    assert!(refused.lock().unwrap().is_empty());
}

#[test]
fn prf_6_4_the_wait_is_that_of_the_configuration() {
    let (load, _) = load_of(Maximums {
        requests: 1,
        retry_after: RetryAfterSeconds::new(7).unwrap(),
        ..Maximums::default()
    });
    let _held = requests(&load, 1);
    assert_overloaded(&load.start_request(None).unwrap_err(), 7);
}

#[test]
fn prf_6_5_the_order_of_refusal_is_the_table_of_the_rule() {
    let expected = [
        (WorkClass::ReadAhead, 70),
        (WorkClass::WhatChanged, 75),
        (WorkClass::MemberSearch, 80),
        (WorkClass::Exports, 85),
        (WorkClass::PublicLinks, 90),
        (WorkClass::Panels, 100),
    ];
    assert_eq!(REFUSAL_ORDER, expected);
    for (order, (class, _)) in (1..).zip(REFUSAL_ORDER) {
        assert_eq!(class.order(), order);
    }
}

#[test]
fn prf_6_5_prf_6_8_prf_6_11_each_class_is_refused_from_its_share_and_not_before() {
    let (load, refused) = load_of(maximums(1_000, 100));
    for (class, percent) in REFUSAL_ORDER {
        let before = requests(&load, percent * 10 - 1);
        let last = load.start_request(Some(class)).unwrap();
        assert_overloaded(&load.start_request(Some(class)).unwrap_err(), 1);
        assert_eq!(std::mem::take(&mut *refused.lock().unwrap()), [class]);
        drop((before, last));
    }
}

#[test]
fn prf_6_5_prf_6_8_the_work_a_request_in_progress_asks_for_is_judged_by_the_other_requests() {
    let (load, refused) = load_of(maximums(100, 100));
    for (class, percent) in REFUSAL_ORDER {
        let mut held = requests(&load, percent);
        assert_eq!(load.admit(class), Ok(()), "{class:?}");
        if class != WorkClass::Panels {
            held.push(load.start_request(None).unwrap());
            assert_overloaded(&load.admit(class).unwrap_err(), 1);
            assert_eq!(refused.lock().unwrap().pop(), Some(class));
        }
    }
    assert!(refused.lock().unwrap().is_empty());
}

#[test]
fn prf_6_5_test_case_28_at_86_percent_a_new_export_is_refused_and_a_panel_request_served() {
    let (load, _) = load_of(Maximums::default());
    let _held = requests(&load, 1_720);
    assert_overloaded(
        &load.start_request(Some(WorkClass::Exports)).unwrap_err(),
        1,
    );
    assert!(load.start_request(Some(WorkClass::Panels)).is_ok());
}

#[test]
fn prf_6_5_the_shares_of_the_configuration_take_the_place_of_the_defaults() {
    let (load, _) = load_of(Maximums {
        shares: RefusalShares::new([50, 55, 60, 65, 70, 100]),
        ..maximums(100, 100)
    });
    let _held = requests(&load, 60);
    let member_search = Some(WorkClass::MemberSearch);
    assert_overloaded(&load.start_request(member_search).unwrap_err(), 1);
    assert!(load.start_request(Some(WorkClass::Exports)).is_ok());
}

#[test]
fn prf_6_13_test_case_30_crowded_from_95_percent_and_not_again_until_below_90() {
    let (load, _) = load_of(Maximums::default());
    let mut held = requests(&load, 1_899);
    assert!(!load.is_crowded());
    held.push(load.start_request(None).unwrap());
    assert!(load.is_crowded(), "1 900 of 2 000");
    held.truncate(1_800);
    assert!(load.is_crowded(), "90 % is not below 90 %");
    held.pop();
    assert!(!load.is_crowded());
    held.extend(requests(&load, 95));
    assert!(!load.is_crowded(), "1 894 of 2 000, once ready again");
}

#[test]
fn prf_6_13_event_streams_crowd_a_server_as_requests_do() {
    let (load, _) = load_of(maximums(100, 100));
    let mut streams: Vec<_> = (0..95).map(|_| load.open_event_stream().unwrap()).collect();
    assert!(load.is_crowded());
    drop(requests(&load, 95));
    assert!(load.is_crowded(), "its streams still crowd it");
    streams.truncate(89);
    assert!(!load.is_crowded());
}

#[test]
fn prf_6_1_a_load_and_its_places_show_the_counts_when_printed() {
    let (load, _) = load_of(maximums(100, 100));
    let place = load.start_request(None).unwrap();
    let shown = format!("{place:?}");
    assert!(shown.contains("requests: 1, event_streams: 0"), "{shown}");
}
