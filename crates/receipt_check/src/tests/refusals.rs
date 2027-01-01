//! The code of each refusal (RCT-2.5).

use ceyx_accipiter_client::CallFailure;
use ceyx_arrow::StreamRefusal;
use ceyx_contracts::error::{ErrorCode, Failure, RetryAfterSeconds};

use crate::ReceiptRefusal;

#[test]
fn rct_2_5_rct_2_2_prf_3_2_each_refusal_has_its_code() {
    let code = |refusal: &ReceiptRefusal| refusal.failure().map(|failure| failure.code_text());
    assert_eq!(code(&ReceiptRefusal::Invalid), Some("CYX_RCT_INVALID"));
    let retry_after = RetryAfterSeconds::at_least_one(30);
    let unavailable = ReceiptRefusal::KeysUnavailable { retry_after };
    assert_eq!(code(&unavailable), Some("CYX_RCT_KEYS_UNAVAILABLE"));
    assert_eq!(
        unavailable.failure().unwrap().retry_after_seconds(),
        Some(retry_after)
    );
    let too_large = ReceiptRefusal::TooLarge;
    assert_eq!(code(&too_large), Some("CYX_ADM_CALL_TOO_LARGE"));
    let timeout = CallFailure::Call(Failure::new(ErrorCode::ADM_CALL_TIMEOUT));
    assert_eq!(code(&ReceiptRefusal::NotRead(timeout)), None);
}

#[test]
fn rct_2_5_every_stream_that_is_no_result_is_an_invalid_one() {
    for refusal in [
        StreamRefusal::NotArrow,
        StreamRefusal::ColumnType,
        StreamRefusal::EndMissing,
    ] {
        assert_eq!(ReceiptRefusal::from(refusal), ReceiptRefusal::Invalid);
    }
    let too_large = ReceiptRefusal::from(StreamRefusal::MessageTooLarge);
    assert_eq!(too_large, ReceiptRefusal::TooLarge);
}
