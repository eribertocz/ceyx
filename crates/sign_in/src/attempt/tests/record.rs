//! What the server keeps of an attempt, read back from its step (SGN-3.2, SGN-3.3).

use ceyx_clock_and_randomness::WallTime;
use ceyx_contracts::document::{Node, SafeInteger};
use ceyx_contracts::generated::StepBody;
use ceyx_storage::sequence::StepHolding;

use super::{FIRST_ENTRY, START_NANOSECONDS, entry};
use crate::attempt::record::AttemptRecord;
use crate::attempt::{KeptPlace, SecretText};

/// An attempt toward `/dashboards/sales`.
fn record() -> AttemptRecord {
    AttemptRecord {
        entry: Some(entry(FIRST_ENTRY)),
        nonce: SecretText::new("nonce-1".to_owned()),
        verifier: SecretText::new("verifier-1".to_owned()),
        cookie_digest: [7; 32],
        place: KeptPlace::new("/dashboards/sales").unwrap(),
        expires: WallTime::from_unix_nanoseconds(START_NANOSECONDS),
    }
}

/// The body of the step that holds `record`.
fn body_of(record: &AttemptRecord) -> StepBody {
    let StepHolding::State(body) = record.step().unwrap().holding else {
        panic!("not a state step");
    };
    body
}

/// `body` with the field `name` holding `value`.
fn with_field(mut body: StepBody, name: &str, value: &Node) -> StepBody {
    let Node::Object(fields) = &mut body.as_read else {
        panic!("not an object");
    };
    for (found, held) in fields.iter_mut() {
        if found == name {
            *held = value.clone();
        }
    }
    body
}

#[test]
fn sgn_3_2_the_step_of_an_attempt_reads_back_as_the_attempt() {
    let record = record();
    assert_eq!(AttemptRecord::read(&body_of(&record)), Some(record));
}

#[test]
fn sgn_3_2_a_step_whose_body_is_not_an_attempt_holds_none() {
    let body = body_of(&record());
    let mut not_an_object = body.clone();
    not_an_object.as_read = Node::Text("attempt".to_owned());
    let number = Node::Integer(SafeInteger::new(1).unwrap());
    let refused = [
        not_an_object,
        with_field(body.clone(), "nonce", &number),
        with_field(body.clone(), "issuer", &number),
        with_field(body.clone(), "issuer", &Node::Text("No id".to_owned())),
        with_field(body.clone(), "expires", &Node::Text("soon".to_owned())),
        with_field(body.clone(), "cookie", &Node::Text("abcd".to_owned())),
        with_field(body, "cookie", &Node::Text("zz".repeat(32))),
    ];
    for body in refused {
        assert_eq!(AttemptRecord::read(&body), None, "{:?}", body.as_read);
    }
}
