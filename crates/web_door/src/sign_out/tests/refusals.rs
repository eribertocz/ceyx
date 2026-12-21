//! The refused back-channel logout requests, counted without a session and never recorded
//! (CON-15.9).

use std::sync::atomic::Ordering;

use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_sign_in::sign_out::BackChannelOutcome;

use super::{FORM, back_channel, posted};

#[test]
fn con_15_9_every_refused_back_channel_logout_request_is_counted_and_never_recorded() {
    let (handler, fakes) = back_channel(Err(Failure::new(ErrorCode::SIGN_TOKEN_INVALID)));
    let _ = posted(&handler, &[("Content-Type", FORM)], b"logout_token=a.b.c");
    let _ = posted(&handler, &[("Content-Type", FORM)], b"other=a.b.c");
    assert_eq!(fakes.refusals.load(Ordering::SeqCst), 2);
    assert!(fakes.recorded.lock().unwrap().is_empty());

    let (handler, fakes) = back_channel(Ok(BackChannelOutcome::AlreadySeen));
    let _ = posted(&handler, &[("Content-Type", FORM)], b"logout_token=a.b.c");
    assert_eq!(fakes.refusals.load(Ordering::SeqCst), 0);
    let (handler, fakes) = back_channel(Err(Failure::internal()));
    let _ = posted(&handler, &[("Content-Type", FORM)], b"logout_token=a.b.c");
    assert_eq!(fakes.refusals.load(Ordering::SeqCst), 0);
}
