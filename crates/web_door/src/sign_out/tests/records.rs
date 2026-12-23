//! A sign-out whose record cannot be written: the session stays ended, and the answer is
//! `CYX_ACT_UNAVAILABLE` (CON-15.4, test case 34 of `contracts/activity.md`).

use std::sync::atomic::AtomicUsize;
use std::sync::{Arc, Mutex};

use ceyx_contracts::error::{Failure, RetryAfterErrorCode, RetryAfterSeconds};
use ceyx_http_server::{CookieName, Reply, SetCookie};
use ceyx_sign_in::sign_out::{BackChannelOutcome, SignOutSettings, SignedOut};

use super::super::{BackChannelHandler, SignOutHandler};
use super::{BackChannelFakes, FORM, SignOutFakes, person, posted, reply_of, request};

/// The answer `CYX_ACT_UNAVAILABLE`, to try again after 5 seconds.
fn unavailable() -> Failure {
    Failure::retry_after(
        RetryAfterErrorCode::ACT_UNAVAILABLE,
        RetryAfterSeconds::new(5).unwrap(),
    )
}

#[test]
fn con_15_4_test_case_34_a_sign_out_whose_record_cannot_be_written_answers_unavailable() {
    let fakes = Arc::new(SignOutFakes {
        signed_out: Ok(SignedOut::Ended {
            sid: None,
            person: person(),
        }),
        provider: None,
        recorded: Mutex::new(Vec::new()),
        asked: Mutex::new(Vec::new()),
        failing: true,
    });
    let settings = SignOutSettings {
        issuer: super::ISSUER.to_owned(),
        client_id: "ceyx-web".to_owned(),
        public_address: "https://ceyx.example.com".to_owned(),
        accepts_logout_hint: true,
    };
    let handler = SignOutHandler::new(fakes.clone(), vec![settings]);
    let reply = reply_of(&handler, request("/signout", &[], Vec::new()));
    let ended = Reply::failure(unavailable()).with_cookie(SetCookie::Clear(CookieName::Session));
    assert_eq!(reply, ended);
    assert_eq!(fakes.recorded.lock().unwrap().len(), 1);
}

#[test]
fn con_15_4_test_case_34_a_back_channel_sign_out_whose_record_cannot_be_written_answers_unavailable()
 {
    let fakes = Arc::new(BackChannelFakes {
        answer: Ok(BackChannelOutcome::Ended {
            sessions: 2,
            person: Some(person()),
        }),
        received: Mutex::new(Vec::new()),
        recorded: Mutex::new(Vec::new()),
        failing: true,
        refusals: AtomicUsize::new(0),
    });
    let handler = BackChannelHandler::new(fakes.clone());
    let reply = posted(&handler, &[("Content-Type", FORM)], b"logout_token=a.b.c");
    assert_eq!(reply, Reply::back_channel_failure(unavailable()));
    assert_eq!(fakes.recorded.lock().unwrap().len(), 1);
}
