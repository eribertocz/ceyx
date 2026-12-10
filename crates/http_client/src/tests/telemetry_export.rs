//! The OTLP calls of telemetry through this door (ADM-6.8, PRF-4.14).

use std::time::Duration;

use ceyx_telemetry::{OtlpSendFailure, OtlpSender};

use super::neighbor::{Behavior, Neighbor, client};

#[tokio::test]
async fn adm_6_8_an_otlp_call_is_a_post_with_only_the_protobuf_content_type() {
    let mut neighbor = Neighbor::start(Behavior::Answer(
        b"HTTP/1.1 202 Accepted\r\ncontent-length: 2\r\n\r\nok",
    ))
    .await;
    let (_clock, client) = client();
    let address = format!("{}/v1/logs", neighbor.base);
    let status = OtlpSender::send(&*client, address, b"\x0a\x03abc".to_vec()).await;
    assert_eq!(status, Ok(202));
    let request = neighbor.next_request().await;
    let lowercase = request.to_lowercase();
    assert!(
        request.starts_with("POST /v1/logs HTTP/1.1\r\n"),
        "{request}"
    );
    assert!(
        lowercase.contains("\r\ncontent-type: application/x-protobuf\r\n"),
        "{request}"
    );
    assert!(request.ends_with("\r\n\r\n\n\u{3}abc"), "{request}");
    let header_names: Vec<&str> = lowercase
        .split("\r\n\r\n")
        .next()
        .expect("head")
        .lines()
        .skip(1)
        .filter_map(|line| line.split(':').next())
        .collect();
    assert_eq!(header_names.len(), 3, "{request}");
    for name in header_names {
        assert!(
            matches!(name, "content-type" | "host" | "content-length"),
            "{request}"
        );
    }
}

#[tokio::test]
async fn adm_6_8_any_status_is_returned() {
    let neighbor = Neighbor::start(Behavior::Answer(
        b"HTTP/1.1 500 Internal Server Error\r\ncontent-length: 0\r\n\r\n",
    ))
    .await;
    let (_clock, client) = client();
    let status =
        OtlpSender::send(&*client, format!("{}/v1/traces", neighbor.base), Vec::new()).await;
    assert_eq!(status, Ok(500));
}

#[tokio::test]
async fn adm_6_8_an_address_that_cannot_be_built_is_a_failure() {
    let (_clock, client) = client();
    let outcome = OtlpSender::send(&*client, "not an address".to_owned(), Vec::new()).await;
    assert_eq!(outcome, Err(OtlpSendFailure));
}

#[tokio::test]
async fn prf_4_14_an_otlp_call_without_answer_ends_at_five_seconds() {
    let mut neighbor = Neighbor::start(Behavior::Silence).await;
    let (clock, client) = client();
    let call = tokio::spawn(OtlpSender::send(
        &*client,
        format!("{}/v1/logs", neighbor.base),
        Vec::new(),
    ));
    neighbor.next_request().await;
    clock.advance(Duration::from_millis(4_999));
    super::neighbor::yield_a_few_times().await;
    assert!(!call.is_finished());
    clock.advance(Duration::from_millis(1));
    assert_eq!(call.await.expect("task"), Err(OtlpSendFailure));
}
