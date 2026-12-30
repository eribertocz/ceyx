//! The metrics of 0.5.0: their names, types, labels, closed label values and buckets (PRF-6.14,
//! ADM-6.4, ADM-6.11, ADM-6.14).

use ceyx_contracts::error::ErrorClass;

use super::metrics_of_0_3_0::{GAUGE, HISTOGRAM, SUM, label, label_key, metric_start};
use super::{Harness, count, holds};
use crate::{Metrics, Outcome, RefusedClass, RetryDecision};

/// Each metric of 0.5.0 and the key byte of its type (ADM-6.11).
const METRICS_OF_0_5_0: [(&str, u8); 8] = [
    ("ceyx_requests_refused_total", SUM),
    ("ceyx_event_streams_open", GAUGE),
    ("ceyx_person_queue_length", HISTOGRAM),
    ("ceyx_accipiter_queries_total", SUM),
    ("ceyx_accipiter_query_duration_seconds", HISTOGRAM),
    ("ceyx_accipiter_retries_total", SUM),
    ("ceyx_accipiter_queries_defective_total", SUM),
    ("ceyx_receipts_refused_total", SUM),
];

/// Calls every method of 0.5.0 on `metrics`.
fn call_every_method(metrics: &Metrics) {
    for order in 1..=6 {
        metrics.request_refused(RefusedClass::new(order).unwrap());
    }
    metrics.event_streams_open(3);
    metrics.person_queue_length(5);
    metrics.accipiter_query_done(Outcome::Ok, 0.2);
    metrics.accipiter_query_done(Outcome::Error(ErrorClass::Unavailable), 1.5);
    metrics.accipiter_retries(RetryDecision::Made, 2);
    metrics.accipiter_retries(RetryDecision::Refused, 1);
    metrics.accipiter_query_defective();
    metrics.receipt_refused();
}

/// The body of the one metrics call made after `record` and 60 s.
async fn body_after(record: impl FnOnce(&Metrics)) -> Vec<u8> {
    let harness = Harness::metrics(&[]);
    record(&harness.export.metrics());
    harness.advance(60).await;
    let bodies = harness.metrics_bodies();
    assert_eq!(bodies.len(), 1);
    bodies[0].clone()
}

#[tokio::test]
async fn prf_6_14_adm_6_11_every_metric_of_0_5_0_has_its_name_and_type() {
    let body = body_after(call_every_method).await;
    for (name, kind) in METRICS_OF_0_5_0 {
        assert!(holds(&body, &metric_start(name, kind)), "{name}");
    }
}

#[tokio::test]
async fn prf_6_14_adm_6_11_the_labels_of_0_5_0_and_their_closed_values() {
    let body = body_after(call_every_method).await;
    for class in ["1", "2", "3", "4", "5", "6"] {
        assert_eq!(count(&body, &label("class", class)), 1, "{class}");
    }
    for decision in [RetryDecision::Made, RetryDecision::Refused] {
        assert_eq!(count(&body, &label("decision", decision.name())), 1);
    }
    assert_eq!(count(&body, &label("outcome", "ok")), 1);
    assert_eq!(count(&body, &label("outcome", "unavailable")), 1);
    for key in ["door", "route", "work", "operation"] {
        assert!(!holds(&body, &label_key(key)), "{key}");
    }
}

#[test]
fn prf_6_14_the_class_refused_is_the_order_number_of_the_rule() {
    assert_eq!(RefusedClass::new(0), None);
    assert_eq!(RefusedClass::new(7), None);
    assert!((1..=6).all(|order| RefusedClass::new(order).is_some()));
}

#[tokio::test]
async fn adm_6_14_the_buckets_of_the_length_of_a_queue() {
    let body = body_after(|metrics| metrics.person_queue_length(5)).await;
    let bounds: Vec<u8> = [0.0_f64, 1.0, 2.0, 4.0, 8.0, 16.0, 32.0, 64.0]
        .iter()
        .flat_map(|bound| bound.to_le_bytes())
        .collect();
    // The field `explicit_bounds` (7) of the point, 64 bytes long.
    assert!(holds(&body, &[&[0x3a, 0x40], bounds.as_slice()].concat()));
}

#[tokio::test]
async fn adm_6_11_the_counters_of_0_5_0_without_a_label_are_sent_from_the_start() {
    let body = body_after(|metrics| metrics.accipiter_retries(RetryDecision::Made, 0)).await;
    for (name, _) in METRICS_OF_0_5_0 {
        let from_the_start = [
            "ceyx_accipiter_queries_defective_total",
            "ceyx_receipts_refused_total",
        ];
        assert_eq!(
            holds(&body, name.as_bytes()),
            from_the_start.contains(&name),
            "{name}"
        );
    }
}

#[test]
fn prf_6_14_a_disabled_handle_records_the_metrics_of_0_5_0_as_nothing() {
    call_every_method(&Metrics::disabled());
}
