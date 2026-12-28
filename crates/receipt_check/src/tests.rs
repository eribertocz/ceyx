//! What a verified receipt gives, and the code of each refusal.

use ceyx_accipiter_client::{CallFailure, CompactReceipt, RequestIdentifier};
use ceyx_contracts::error::{ErrorCode, Failure, RetryAfterSeconds};
use ceyx_contracts::generated::{Instant, PanelResultConfidence, PanelResultNoticesItem};

use crate::{ReceiptRefusal, VerifiedReceipt};

#[test]
fn con_10_7_a_verified_receipt_gives_what_the_answer_takes_from_it() {
    let verified = VerifiedReceipt {
        receipt: CompactReceipt("a.b.c".to_owned()),
        request_id: RequestIdentifier("r1".to_owned()),
        labels: vec![Some("Sales".to_owned()), None],
        data_as_of: Instant::parse("2026-12-01T00:00:00Z"),
        confidence: PanelResultConfidence::Verifiable,
        notices: vec![PanelResultNoticesItem::DataStale],
        from_cache: true,
    };
    assert_eq!(verified.receipt().0, "a.b.c");
    assert_eq!(verified.request_id().0, "r1");
    assert_eq!(verified.labels(), [Some("Sales".to_owned()), None]);
    assert_eq!(
        verified.data_as_of().map(Instant::as_str),
        Some("2026-12-01T00:00:00Z")
    );
    assert_eq!(verified.confidence(), PanelResultConfidence::Verifiable);
    assert_eq!(verified.notices(), [PanelResultNoticesItem::DataStale]);
    assert!(verified.from_cache());
}

#[test]
fn rct_2_5_rct_2_2_each_refusal_has_its_code() {
    let code = |refusal: &ReceiptRefusal| refusal.failure().map(|failure| failure.code_text());
    assert_eq!(code(&ReceiptRefusal::Invalid), Some("CYX_RCT_INVALID"));
    let retry_after = RetryAfterSeconds::at_least_one(30);
    let unavailable = ReceiptRefusal::KeysUnavailable { retry_after };
    assert_eq!(code(&unavailable), Some("CYX_RCT_KEYS_UNAVAILABLE"));
    assert_eq!(
        unavailable.failure().unwrap().retry_after_seconds(),
        Some(retry_after)
    );
    let timeout = CallFailure::Call(Failure::new(ErrorCode::ADM_CALL_TIMEOUT));
    assert_eq!(code(&ReceiptRefusal::NotRead(timeout)), None);
}
