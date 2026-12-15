//! The device kind of a new session, from `User-Agent` (SGN-4.15; test cases 50 and 51).

use ceyx_contracts::document::Node;
use ceyx_contracts::generated::SessionsSessionDevice;
use ceyx_http_server::RequestHead;
use ceyx_storage::session::{HeldSessions, SealedRead};

use super::super::device_kind;
use super::{Setup, new_session, request};

/// The `User-Agent` of an invented iPhone.
const IPHONE: &str = "Mozilla/5.0 (iPhone; CPU iPhone OS 17_0 like Mac OS X) Mobile/15E148";

/// The `User-Agent` of an invented Android tablet.
const ANDROID_TABLET: &str = "Mozilla/5.0 (Linux; Android 14; Tablet) Safari/537.36";

/// The `User-Agent` of an invented desktop browser on Windows.
const WINDOWS: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) Safari/537.36";

/// A request whose `User-Agent` lines are `values`.
fn with_agents(values: &[&str]) -> RequestHead {
    let mut head = request("/auth/return", &[]);
    for value in values {
        head.headers
            .push(("User-Agent".to_owned(), value.as_bytes().to_vec()));
    }
    head
}

/// The device kind of a request whose only `User-Agent` is `value`.
fn kind_of(value: &str) -> SessionsSessionDevice {
    device_kind(&with_agents(&[value]))
}

#[test]
fn sgn_4_15_an_iphone_an_android_tablet_a_windows_desktop_and_no_header() {
    assert_eq!(kind_of(IPHONE), SessionsSessionDevice::Phone);
    assert_eq!(kind_of(ANDROID_TABLET), SessionsSessionDevice::Tablet);
    assert_eq!(kind_of(WINDOWS), SessionsSessionDevice::Computer);
    assert_eq!(
        device_kind(&with_agents(&[])),
        SessionsSessionDevice::Unknown
    );
}

#[test]
fn sgn_4_15_the_first_test_that_holds_gives_the_kind() {
    assert_eq!(kind_of("x iPad Mobile"), SessionsSessionDevice::Tablet);
    assert_eq!(kind_of("Android Mobile"), SessionsSessionDevice::Phone);
    assert_eq!(kind_of("Windows NT Mobile"), SessionsSessionDevice::Phone);
    assert_eq!(kind_of("Macintosh"), SessionsSessionDevice::Computer);
    assert_eq!(kind_of("X11; Linux"), SessionsSessionDevice::Computer);
    assert_eq!(kind_of("CrOS x86_64"), SessionsSessionDevice::Computer);
    assert_eq!(kind_of("Some robot"), SessionsSessionDevice::Unknown);
    assert_eq!(kind_of(""), SessionsSessionDevice::Unknown);
}

#[test]
fn sgn_4_15_the_tests_compare_bytes_with_case() {
    assert_eq!(kind_of("iphone mobile"), SessionsSessionDevice::Unknown);
    assert_eq!(kind_of("windows nt"), SessionsSessionDevice::Unknown);
    assert_eq!(kind_of("ipad"), SessionsSessionDevice::Unknown);
}

#[test]
fn sgn_4_15_a_header_longer_than_1_024_bytes_or_sent_twice_is_unknown() {
    let long = format!("{IPHONE}{}", "a".repeat(1_025 - IPHONE.len()));
    assert_eq!(long.len(), 1_025);
    assert_eq!(kind_of(&long), SessionsSessionDevice::Unknown);
    assert_eq!(kind_of(&long[..1_024]), SessionsSessionDevice::Phone);
    assert_eq!(
        device_kind(&with_agents(&[IPHONE, IPHONE])),
        SessionsSessionDevice::Unknown
    );
}

#[test]
fn sgn_4_15_the_header_name_is_read_without_regard_to_case() {
    let mut head = request("/auth/return", &[]);
    head.headers
        .push(("user-agent".to_owned(), IPHONE.as_bytes().to_vec()));
    assert_eq!(device_kind(&head), SessionsSessionDevice::Phone);
}

/// Whether `node` holds a text that contains `part`.
fn holds_text(node: &Node, part: &str) -> bool {
    match node {
        Node::Text(text) => text.contains(part),
        Node::List(items) => items.iter().any(|item| holds_text(item, part)),
        Node::Object(fields) => fields
            .iter()
            .any(|(name, value)| name.contains(part) || holds_text(value, part)),
        Node::Boolean(_) | Node::Integer(_) | Node::Value(_) => false,
    }
}

#[tokio::test]
async fn sgn_4_15_the_session_keeps_the_kind_and_never_the_header() {
    let setup = Setup::new(1);
    let mut feed = setup.feed_on(&setup.store).await;
    let mut memory = HeldSessions::new();
    let device = kind_of(IPHONE);
    let created = setup
        .sessions()
        .create(&mut feed, &mut memory, new_session(device))
        .await
        .unwrap();
    assert_eq!(
        created.session.record().device,
        SessionsSessionDevice::Phone
    );
    let sequence = created.session.sequence().unwrap();
    let read = setup
        .steps_on(&setup.store, &setup.keys)
        .end(&sequence, None)
        .await
        .unwrap();
    let SealedRead::Found(step) = read else {
        panic!("the step opens");
    };
    let body = step.document().body.as_ref().unwrap();
    assert!(holds_text(&body.as_read, "phone"));
    assert!(!holds_text(&body.as_read, "Mozilla"));
    assert!(!holds_text(&body.as_read, "iPhone"));
}
