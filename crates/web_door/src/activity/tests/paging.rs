//! Paging the log by cursor (CON-31.1, CON-31.2, CON-31.3; test cases 12 and 13 of
//! `contracts/http.md`, 21 of `contracts/activity.md`).

use std::time::Duration;

use ceyx_activity_log::read::{Filters, read_page};
use ceyx_activity_log::record::RecordedAct;
use ceyx_clock_and_randomness::WallTime;
use ceyx_contracts::error::ErrorCode;

use super::super::handler::sized;
use super::{Log, body_of, failed, person, reader, reply_of};

/// The cursor `after` of the page `body`, when it has one.
fn after_of(body: &str) -> Option<String> {
    let start = body.find("\"after\":\"")? + "\"after\":\"".len();
    let end = start + body[start..].find('"')?;
    Some(body[start..end].to_owned())
}

/// The `record_id`s of the page `body`, in order.
fn records_of(body: &str) -> Vec<String> {
    body.match_indices("\"record_id\":\"")
        .map(|(index, found)| body[index + found.len()..index + found.len() + 36].to_owned())
        .collect()
}

#[tokio::test]
async fn con_31_3_test_case_12_pages_by_key_repeat_no_record_and_hide_none() {
    let log = Log::new();
    for number in 1..=3 {
        log.record(RecordedAct::SignIn, number).await;
    }
    let handler = log.handler(Ok(reader(9, true)), log.now());
    let first = body_of(&reply_of(&handler, "/api/v1/activity?act=sign_in&limit=2").await);
    let after = after_of(&first).unwrap();
    assert!(after.len() <= 512);
    assert_eq!(records_of(&first).len(), 2);

    log.record(RecordedAct::SignIn, 4).await;
    let next = format!("/api/v1/activity?act=sign_in&limit=2&after={after}");
    let second = body_of(&reply_of(&handler, &next).await);
    assert_eq!(records_of(&second).len(), 1);
    assert!(second.contains("person-1"));
    assert!(after_of(&second).is_none());
    let mut every = records_of(&first);
    every.extend(records_of(&second));
    every.dedup();
    assert_eq!(every.len(), 3);
}

#[tokio::test]
async fn con_31_1_test_case_13_a_cursor_with_other_parameters_or_altered_is_invalid() {
    let log = Log::new();
    for number in 1..=3 {
        log.record(RecordedAct::SignIn, number).await;
    }
    let handler = log.handler(Ok(reader(9, true)), log.now());
    let first = body_of(&reply_of(&handler, "/api/v1/activity?act=sign_in&limit=1").await);
    let after = after_of(&first).unwrap();
    for target in [
        format!("/api/v1/activity?act=sign_out&limit=1&after={after}"),
        format!("/api/v1/activity?act=sign_in&limit=2&after={after}"),
        format!("/api/v1/activity?limit=1&after={after}"),
        format!("/api/v1/activity?act=sign_in&limit=1&after={after}0"),
    ] {
        assert_eq!(
            reply_of(&handler, &target).await,
            failed(ErrorCode::HTTP_CURSOR_INVALID),
            "{target}"
        );
    }
}

#[tokio::test]
async fn con_31_2_a_cursor_of_one_person_is_invalid_for_another() {
    let log = Log::new();
    log.record(RecordedAct::SignIn, 1).await;
    log.record(RecordedAct::SignOut, 1).await;
    log.record(RecordedAct::SignIn, 2).await;
    log.record(RecordedAct::SignOut, 2).await;
    let first = log.handler(Ok(reader(1, false)), log.now());
    let body = body_of(&reply_of(&first, "/api/v1/activity?limit=1").await);
    let after = after_of(&body).unwrap();
    let second = log.handler(Ok(reader(2, false)), log.now());
    assert_eq!(
        reply_of(&second, &format!("/api/v1/activity?limit=1&after={after}")).await,
        failed(ErrorCode::HTTP_CURSOR_INVALID)
    );
}

#[tokio::test]
async fn con_31_2_a_cursor_older_than_24_hours_is_invalid() {
    let log = Log::new();
    log.record(RecordedAct::SignIn, 1).await;
    log.record(RecordedAct::SignIn, 2).await;
    let made = log.now();
    let handler = log.handler(Ok(reader(9, true)), made);
    let body = body_of(&reply_of(&handler, "/api/v1/activity?act=sign_in&limit=1").await);
    let after = after_of(&body).unwrap();
    let later = WallTime::from_unix_nanoseconds(
        made.unix_nanoseconds() + Duration::from_hours(25).as_nanos().cast_signed(),
    );
    let late = log.handler(Ok(reader(9, true)), later);
    assert_eq!(
        reply_of(
            &late,
            &format!("/api/v1/activity?act=sign_in&limit=1&after={after}")
        )
        .await,
        failed(ErrorCode::HTTP_CURSOR_INVALID)
    );
}

#[tokio::test]
async fn con_15_15_test_case_21_from_is_included_and_to_excluded() {
    let log = Log::new();
    for number in 1..=3 {
        log.record(RecordedAct::SignIn, number).await;
    }
    let handler = log.handler(Ok(reader(9, true)), log.now());
    let target = "/api/v1/activity?act=sign_in&from=2026-06-30T05:00:02Z&to=2026-06-30T05:00:03Z";
    let body = body_of(&reply_of(&handler, target).await);
    assert_eq!(records_of(&body).len(), 1, "{body}");
    assert!(body.contains("person-2"), "{body}");
}

#[tokio::test]
async fn con_64_6_a_page_of_the_log_ends_before_the_record_that_would_pass_16_mib() {
    let log = Log::new();
    for number in 1..=4 {
        log.record(RecordedAct::SignIn, number).await;
    }
    let whole = read_page(log.store, &Filters::default(), 3).await.unwrap();
    assert_eq!(sized(whole.clone()), whole, "3 small records fit");
    let mut wide = whole.clone();
    for record in &mut wide.records {
        let mut person = person(1);
        person.subject = "p".repeat(6 * 1_024 * 1_024);
        record.actor.person = Some(person);
    }
    let cut = sized(wide);
    assert_eq!(cut.records.len(), 2);
    let next = cut.next.unwrap();
    assert_eq!(next.record_id, whole.records[1].record_id);
    assert_eq!(next.at, whole.records[1].at);
}
