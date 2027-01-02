//! What a caller holds and what a failure keeps, and the tests of the client: against the test
//! implementation of Accipiter (PRF-2.12) and against answers written here.

mod answers;
mod brake;
mod closing;
mod documents;
mod errors;
mod laboratory;
mod limits;
mod pki;
mod retries;
mod scripted;
mod support;

use std::num::NonZeroU32;

use ceyx_contracts::document::AccipiterValue;
use ceyx_contracts::error::{ErrorClass, ErrorCode, Failure};
use ceyx_contracts::generated::{ErrorUpstream, ErrorUpstreamClass, ErrorUpstreamDiagnosticsItem};

use crate::{
    AccessToken, BrakeShare, ByteFuture, CallFailure, Caller, CompactReceipt, JsonResult,
    NeighborError, RequestIdentifier, ResultBytes, ResultStream, SessionTicket, TokenStanding,
};

/// The bytes of an answer that already ended.
struct Ended;

impl ResultBytes for Ended {
    fn next(&mut self) -> ByteFuture<'_> {
        Box::pin(std::future::ready(Ok(None)))
    }
}

#[test]
fn con_10_3_a_stream_shows_only_its_identifier_when_printed() {
    let stream = ResultStream {
        request_id: RequestIdentifier("r1".to_owned()),
        bytes: Box::new(Ended),
    };
    let expected = "ResultStream { request_id: RequestIdentifier(\"r1\"), .. }";
    assert_eq!(format!("{stream:?}"), expected);
}

#[test]
fn con_13_2_a_token_a_ticket_and_a_result_show_nothing_when_printed() {
    let caller = Caller {
        token: AccessToken::new("MARKED".to_owned()),
        standing: TokenStanding::NotYetAccepted,
        brake: BrakeShare(NonZeroU32::MIN),
    };
    assert_eq!(caller.token.expose(), "MARKED");
    let ticket = SessionTicket::new("MARKED".to_owned());
    assert_eq!(ticket.expose(), "MARKED");
    let result = JsonResult {
        request_id: RequestIdentifier("r1".to_owned()),
        receipt: CompactReceipt("a.b.c".to_owned()),
        columns: Vec::new(),
        rows: vec![vec![AccipiterValue::Text("MARKED".to_owned())]],
    };
    let printed = format!("{caller:?} {ticket:?} {result:?}");
    assert!(!printed.contains("MARKED"), "{printed}");
    assert!(printed.contains("rows: 1"), "{printed}");
}

#[test]
fn con_13_5_an_error_of_accipiter_is_kept_whole_beside_the_class_of_ceyx() {
    let upstream = ErrorUpstream {
        class: ErrorUpstreamClass::Conflict,
        code: "ACC_JOB_NOT_READY".to_owned(),
        diagnostics: Some(vec![ErrorUpstreamDiagnosticsItem {
            code: "ACC_ANY".to_owned(),
            location: None,
            message: "Any.".to_owned(),
        }]),
        location: Some("/query".to_owned()),
        request_id: "r1".to_owned(),
    };
    let failure = CallFailure::Neighbor(Box::new(NeighborError {
        class: ErrorClass::Internal,
        upstream: upstream.clone(),
        message: "Any.".to_owned(),
        retry_after: None,
        defective_query: false,
    }));
    assert_eq!(failure.class(), ErrorClass::Internal);
    let CallFailure::Neighbor(kept) = failure else {
        panic!("an error of Accipiter");
    };
    assert_eq!(kept.upstream, upstream);
    let of_ceyx = CallFailure::Call(Failure::new(ErrorCode::ADM_CALL_TIMEOUT));
    assert_eq!(of_ceyx.class(), ErrorClass::Timeout);
}
