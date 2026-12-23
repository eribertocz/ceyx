//! The issuer entry an attempt keeps, which alone says which issuer an answer is of (REL-5.4,
//! REL-5.5): an answer that arrived at the return address of another is refused before any call.

use ceyx_contracts::document::Node;
use ceyx_contracts::error::Failure;
use ceyx_http_server::{CookieValue, SetCookie};
use ceyx_storage::session::{AttemptState, SealedSteps};

use super::{FIRST_ENTRY, ISSUER, Setup, TOKEN, entry, parameter, query_of};
use crate::attempt::encoding::from_base64url;
use crate::attempt::record::AttemptRecord;
use crate::attempt::values::AttemptValues;
use crate::attempt::{
    ArrivedAt, AttemptRefusal, FinishFailure, KeptPlace, ProviderAnswer, ReturnAddress, SecretText,
    StartedAttempt,
};

/// The `id` of the second issuer entry.
const SECOND_ENTRY: &str = "partner";

/// The answer to `started`, with `iss`, and the cookie of its browser.
fn answer_to(started: &StartedAttempt, iss: Option<&str>) -> (ProviderAnswer, CookieValue) {
    let query = query_of(started.address.as_str());
    let SetCookie::Set(_, cookie) = &started.cookie else {
        panic!("no cookie");
    };
    let answer = ProviderAnswer {
        state: parameter(&query, "state").map(|state| SecretText::new(state.to_owned())),
        code: Some(SecretText::new("code-1".to_owned())),
        iss: iss.map(str::to_owned),
        error: None,
    };
    (answer, cookie.clone())
}

/// What `setup` makes of `answer` in the browser of `cookie`, when it arrives at the return address
/// of the entry `arrived` of `issuer`: the refusal, or `None` when it is accepted.
async fn arrived_at(
    setup: &Setup,
    arrived: (&str, &str, bool),
    (answer, cookie): (ProviderAnswer, CookieValue),
) -> Option<AttemptRefusal> {
    let (id, issuer, is_only_entry) = arrived;
    let id = entry(id);
    let arrived_at = ArrivedAt {
        steps: setup.attempts().steps,
        limits: &setup.limits,
        entry: &id,
        issuer,
        is_only_entry,
    };
    match arrived_at.accept(answer, Some(&cookie)).await {
        Ok(accepted) => {
            assert_eq!(format!("{accepted:?}"), "AcceptedAnswer(..)");
            None
        }
        Err(FinishFailure::Refused(reason)) => Some(reason),
        Err(failure) => panic!("{failure:?}"),
    }
}

#[tokio::test]
async fn rel_5_5_test_case_25_an_answer_at_the_return_address_of_another_entry_is_refused_once_and_for_all()
 {
    let setup = Setup::new("");
    setup.provider.answer(TOKEN, 200, "{}");
    let started = setup.start("/").await;
    for (arrived, refusal) in [
        (SECOND_ENTRY, AttemptRefusal::ReturnAddressDifferent),
        (FIRST_ENTRY, AttemptRefusal::StateUsed),
    ] {
        let arrived = (arrived, ISSUER, false);
        let refused = arrived_at(&setup, arrived, answer_to(&started, None)).await;
        assert_eq!(refused, Some(refusal), "{arrived:?}");
    }
    assert!(setup.provider.requests().is_empty(), "no provider is asked");
}

#[tokio::test]
async fn rel_5_5_sgn_3_4_an_iss_of_another_entry_is_refused_before_any_call() {
    let setup = Setup::new("");
    let first = (FIRST_ENTRY, ISSUER, false);
    let started = setup.start("/").await;
    let other = answer_to(&started, Some("https://partner.example.test"));
    assert_eq!(
        arrived_at(&setup, first, other).await,
        Some(AttemptRefusal::IssuerDifferent)
    );
    for iss in [None, Some(ISSUER)] {
        let started = setup.start("/").await;
        let own = answer_to(&started, iss);
        assert_eq!(arrived_at(&setup, first, own).await, None);
    }
    assert!(setup.provider.requests().is_empty());
}

#[tokio::test]
async fn rel_5_4_an_attempt_of_0_3_0_is_of_the_only_entry_and_of_none_of_several() {
    for (is_only_entry, refusal) in [
        (true, None),
        (false, Some(AttemptRefusal::ReturnAddressDifferent)),
    ] {
        let setup = Setup::new("");
        let steps: SealedSteps<'_> = setup.attempts().steps;
        let cookie = CookieValue::new(&setup.randomness).unwrap();
        let values = AttemptValues::new(&setup.randomness).unwrap();
        let record = AttemptRecord {
            entry: None,
            nonce: values.nonce.clone(),
            verifier: values.verifier.clone(),
            cookie_digest: ceyx_crypto::sha256(cookie.bits()),
            place: KeptPlace::start(),
            expires: (steps.clock.wall_time() + setup.settings.life).unwrap(),
        };
        let step = record.step().unwrap();
        let ceyx_storage::sequence::StepHolding::State(body) = &step.holding else {
            panic!("a state");
        };
        let Node::Object(fields) = &body.as_read else {
            panic!("an object");
        };
        assert!(fields.iter().all(|(name, _)| name != "issuer"), "as 0.3.0");
        let state = values.state.expose().as_bytes().to_vec();
        let sequence = AttemptState::from_bytes(state).sequence().unwrap();
        steps.write(&sequence, None, step).await.unwrap().unwrap();
        let answer = ProviderAnswer {
            state: Some(values.state.clone()),
            ..ProviderAnswer::default()
        };
        let arrived = (FIRST_ENTRY, ISSUER, is_only_entry);
        assert_eq!(arrived_at(&setup, arrived, (answer, cookie)).await, refusal);
    }
}

#[tokio::test]
async fn rel_5_5_sgn_1_2_a_defect_of_the_server_accepts_no_answer() {
    let setup = Setup::new("");
    let started = setup.start("/").await;
    std::thread::scope(|scope| {
        let broken = scope.spawn(|| {
            let _limits = setup.limits.lock().unwrap();
            panic!("the lock breaks");
        });
        assert!(broken.join().is_err());
    });
    let (answer, cookie) = answer_to(&started, None);
    let failure = setup.attempts().finish(&answer, Some(&cookie)).await;
    assert_eq!(
        failure.unwrap_err(),
        FinishFailure::Failed(Failure::internal())
    );
}

#[test]
fn rel_5_5_the_return_address_of_every_entry_but_the_first_ends_with_its_id() {
    for server in ["https://ceyx.example.test", "https://ceyx.example.test/"] {
        assert_eq!(
            ReturnAddress::of_entry(server, &entry(SECOND_ENTRY)).as_str(),
            "https://ceyx.example.test/signin/return/partner"
        );
    }
}

#[test]
fn rel_5_6_a_payload_is_read_from_the_one_unpadded_base64url_that_writes_it() {
    for (text, bytes) in [
        ("", &b""[..]),
        ("Zg", b"f"),
        ("Zm8", b"fo"),
        ("Zm9v", b"foo"),
        ("Zm9vYg", b"foob"),
        ("-_8", &[0xfb, 0xff]),
    ] {
        assert_eq!(from_base64url(text).as_deref(), Some(bytes), "{text}");
    }
    for text in ["Z", "Zh", "Zg==", "Zm9vY", "+/8", "Zm 9v"] {
        assert_eq!(from_base64url(text), None, "{text}");
    }
}
