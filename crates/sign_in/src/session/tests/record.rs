//! What is kept of a session, written to its step and read back (SGN-4.2), and printed
//! (SGN-1.3).

use ceyx_contracts::document::{Node, SafeInteger};
use ceyx_contracts::generated::{SessionsSessionDevice, StepBody};
use ceyx_roles::Role;
use ceyx_storage::sequence::StepHolding;
use ceyx_storage::session::HeldSessions;

use super::{ACCESS_TOKEN, REFRESH_TOKEN, Setup, new_session};
use crate::session::SessionRecord;

/// The body of the step that holds `record`.
fn body_of(record: &SessionRecord) -> StepBody {
    let StepHolding::State(body) = record.step().unwrap().holding else {
        panic!("a session record is a state step");
    };
    body
}

/// `body` with the field `name` holding `value`.
fn with_field(body: &StepBody, name: &str, value: &Node) -> StepBody {
    let mut changed = body.clone();
    let Node::Object(fields) = &mut changed.as_read else {
        panic!("a body is an object");
    };
    for field in fields.iter_mut().filter(|field| field.0 == name) {
        field.1 = value.clone();
    }
    changed
}

/// The record of a session just created.
async fn created_record() -> SessionRecord {
    let setup = Setup::new(1);
    let mut feed = setup.feed_on(&setup.store).await;
    let created = setup
        .sessions()
        .create(
            &mut feed,
            &mut HeldSessions::new(),
            new_session(SessionsSessionDevice::Phone),
        )
        .await
        .unwrap();
    created.session.record().clone()
}

#[tokio::test]
async fn sgn_4_2_a_record_of_an_administrator_without_expiry_is_read_back_as_written() {
    let mut record = created_record().await;
    record.role = Role::Administrator;
    record.tokens.access_expires = None;
    record.tokens.refresh_token = None;
    assert_eq!(SessionRecord::read(&body_of(&record)), Some(record));
}

#[tokio::test]
async fn sgn_4_2_a_body_whose_fields_are_not_of_a_session_holds_no_record() {
    let body = body_of(&created_record().await);
    let integer = Node::Integer(SafeInteger::new(7).unwrap());
    let text = Node::Text("seven".to_owned());
    for (name, value) in [
        ("access_token", integer.clone()),
        ("generation", text.clone()),
        ("refresh_token", integer.clone()),
        ("groups", text),
        ("groups", Node::List(vec![integer])),
    ] {
        assert_eq!(
            SessionRecord::read(&with_field(&body, name, &value)),
            None,
            "{name}"
        );
    }
}

#[tokio::test]
async fn sgn_1_3_a_session_and_its_tokens_show_no_token_when_printed() {
    let setup = Setup::new(1);
    let mut feed = setup.feed_on(&setup.store).await;
    let created = setup.create(&mut feed, &mut HeldSessions::new()).await;
    for printed in [
        format!("{:?}", created.session),
        format!("{:?}", created.session.record().tokens),
    ] {
        assert!(!printed.contains(ACCESS_TOKEN), "{printed}");
        assert!(!printed.contains(REFRESH_TOKEN), "{printed}");
    }
}
