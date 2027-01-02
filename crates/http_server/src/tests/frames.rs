//! The framed answers of a panel call (CON-32.1), and the error of a neighbor as the answer of a route
//! (CON-13.5).

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use ceyx_contracts::document::{
    DocumentLimits, MaxDepth, MaxDocumentBytes, Node, read_json_object,
};
use ceyx_contracts::error::ErrorClass;
use ceyx_contracts::frames::CallFrames;
use ceyx_contracts::generated::{
    ErrorClass as DocumentClass, ErrorContract, ErrorDocument, ErrorSource, Uuid,
};
use ceyx_telemetry::Outcome;

use super::replies::{finished, values_of};
use crate::{Delivery, Frames, Reply, ReplyBody, Status};

#[test]
fn con_32_1_a_panel_call_answers_frames_never_compressed_nor_stored() {
    let frames = Frames::new(|_sender| std::future::pending());
    let answer = finished(Reply::new(Status::Ok, ReplyBody::Frames(frames)));
    assert_eq!(answer.status, 200);
    assert!(answer.stream.is_some() && answer.work.is_some());
    let media_type = values_of(&answer, "Content-Type");
    assert_eq!(media_type, ["application/vnd.ceyx.frames"]);
    assert_eq!(values_of(&answer, "Cache-Control"), ["no-store"]);
    assert!(values_of(&answer, "Content-Encoding").is_empty());
    assert!(values_of(&answer, "Content-Disposition").is_empty());
}

#[tokio::test]
async fn con_10_2_con_9_5_frames_wait_for_the_browser_and_stop_when_it_leaves() {
    let sent = Arc::new(AtomicUsize::new(0));
    let count = Arc::clone(&sent);
    let frames = Frames::new(|sender| async move {
        let calls = CallFrames::new(1).unwrap();
        while sender.send(calls.beat().unwrap()).await == Delivery::Queued {
            count.fetch_add(1, Ordering::SeqCst);
        }
    });
    let (mut stream, work) = frames.into_course();
    let work = tokio::spawn(work.run());
    for _ in 0..50 {
        tokio::task::yield_now().await;
    }
    assert_eq!(sent.load(Ordering::SeqCst), 2);
    // A beat: its kind, no ask, no payload.
    let beat = stream.next().await.unwrap();
    assert_eq!(beat, [5, 0, 0, 0, 0, 0, 0, 0, 0]);
    drop(stream);
    work.await.unwrap();
}

#[test]
fn con_13_5_con_30_1_the_error_of_a_neighbor_keeps_its_code_and_has_the_status_of_its_class() {
    let request_id = Uuid::parse("0193b0a0-0000-7000-8000-000000000001").unwrap();
    let document = ErrorDocument {
        accepted: None,
        available_in: None,
        class: DocumentClass::NotAllowed,
        code: "ACC_AUT_SCOPE_MISSING".to_owned(),
        contract: ErrorContract::CeyxError,
        contract_version: "1.0.0".to_owned(),
        findings: None,
        findings_omitted: None,
        limit: None,
        location: None,
        message: "The token lacks a scope.".to_owned(),
        request_id,
        retried: None,
        retry_after_seconds: Some(7.into()),
        source: ErrorSource::Accipiter,
        upstream: None,
    };
    let reply = Reply::error_document(document);
    assert_eq!(reply.outcome(), Outcome::Error(ErrorClass::NotAllowed));
    let answer = finished(reply);
    assert_eq!(answer.status, 403);
    assert_eq!(values_of(&answer, "Retry-After"), ["7"]);
    let media_type = values_of(&answer, "Content-Type");
    assert_eq!(media_type, ["application/problem+json"]);
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(4_096).unwrap(),
        depth: MaxDepth::new(8).unwrap(),
    };
    let Node::Object(members) = read_json_object(&answer.body, limits).unwrap() else {
        panic!("an object");
    };
    let text = |name: &str| members.iter().find(|(found, _)| found == name).cloned();
    let expected = [
        ("code", "ACC_AUT_SCOPE_MISSING"),
        ("source", "accipiter"),
        ("title", "The token lacks a scope."),
        ("type", "urn:ceyx:error:acc_aut_scope_missing"),
    ];
    for (name, value) in expected {
        let value = Node::Text(value.to_owned());
        assert_eq!(text(name), Some((name.to_owned(), value)));
    }
    assert_eq!(text("status").unwrap().1, Node::Integer(403.into()));
}

#[tokio::test]
async fn prf_6_2_the_place_of_a_panel_call_is_held_until_its_frames_end_or_the_browser_leaves() {
    for is_left in [false, true] {
        let place = Arc::new(());
        let frames = Frames::new(|sender| async move {
            let calls = CallFrames::new(1).unwrap();
            sender.send(calls.beat().unwrap()).await;
        });
        let reply = Reply::new(Status::Ok, ReplyBody::Frames(frames)).holding(Arc::clone(&place));
        let mut answer = finished(reply);
        assert_eq!(Arc::strong_count(&place), 2);
        let mut stream = answer.stream.take().unwrap();
        if !is_left {
            answer.work.take().unwrap().run().await;
            assert!(stream.next().await.is_some());
            assert!(stream.next().await.is_none());
        }
        drop(stream);
        assert_eq!(Arc::strong_count(&place), 1, "left: {is_left}");
    }
}
