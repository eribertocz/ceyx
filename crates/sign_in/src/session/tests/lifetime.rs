//! The end of a session by time (SGN-4.3, SGN-4.8, SGN-4.9; test case 25): a `person` session
//! idle longer than the idle time, or any session past its longest life, is refused as ended,
//! held in memory or read from storage.

use std::time::Duration;

use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::SessionsSessionDevice;
use ceyx_storage::feed::FeedWriter;
use ceyx_storage::session::HeldSessions;

use super::super::{SessionLimits, Sessions};
use super::{Setup, cookie_of, new_screen_session, with_cookie};

/// The code of `failure`.
fn code(failure: &Failure) -> &'static str {
    failure.code_text()
}

/// Whether the session of `cookie` is valid for a request marked `mark`, from `memory` and
/// from storage alone.
async fn valid(
    sessions: &Sessions<'_>,
    feed: &mut FeedWriter<'_>,
    memory: &mut HeldSessions,
    cookie: &str,
    mark: &str,
) -> [Result<(), &'static str>; 2] {
    let head = with_cookie(cookie, mark);
    let from_memory = sessions.of_request(feed, memory, &head).await;
    let from_storage = sessions
        .of_request(feed, &mut HeldSessions::new(), &head)
        .await;
    [from_memory, from_storage].map(|answer| answer.map(|_| ()).map_err(|failure| code(&failure)))
}

/// `CYX_SIGN_SESSION_ENDED`, held and read.
const ENDED: [Result<(), &str>; 2] = [
    Err(ErrorCode::SIGN_SESSION_ENDED.as_str()),
    Err(ErrorCode::SIGN_SESSION_ENDED.as_str()),
];

/// Valid, held and read.
const VALID: [Result<(), &str>; 2] = [Ok(()), Ok(())];

#[tokio::test]
async fn sgn_4_3_a_person_session_idle_for_the_idle_time_ended() {
    let setup = Setup::new(1);
    let mut feed = setup.feed_on(&setup.store).await;
    let mut memory = HeldSessions::new();
    let created = setup.create(&mut feed, &mut memory).await;
    let cookie = cookie_of(&created);
    let sessions = setup.sessions();
    setup
        .clock
        .advance(Duration::from_hours(2) - Duration::from_millis(1));
    let before = valid(&sessions, &mut feed, &mut memory, &cookie, "auto").await;
    assert_eq!(before, VALID);
    setup.clock.advance(Duration::from_millis(1));
    let after = valid(&sessions, &mut feed, &mut memory, &cookie, "act").await;
    assert_eq!(after, ENDED);
}

#[tokio::test]
async fn sgn_4_8_a_page_left_open_with_its_automatic_requests_ends_by_idle_time() {
    let setup = Setup::new(1);
    let mut feed = setup.feed_on(&setup.store).await;
    let mut memory = HeldSessions::new();
    let created = setup.create(&mut feed, &mut memory).await;
    let cookie = cookie_of(&created);
    let sessions = setup.sessions();
    for _ in 0..7 {
        setup.clock.advance(Duration::from_mins(15));
        let answer = valid(&sessions, &mut feed, &mut memory, &cookie, "auto").await;
        assert_eq!(answer, VALID);
    }
    setup.clock.advance(Duration::from_mins(15));
    let answer = valid(&sessions, &mut feed, &mut memory, &cookie, "auto").await;
    assert_eq!(answer, ENDED);
}

#[tokio::test]
async fn sgn_4_3_a_person_session_in_use_ends_at_its_longest_life() {
    let setup = Setup::new(1);
    let mut feed = setup.feed_on(&setup.store).await;
    let mut memory = HeldSessions::new();
    let created = setup.create(&mut feed, &mut memory).await;
    let cookie = cookie_of(&created);
    let sessions = setup.sessions();
    for _ in 0..11 {
        setup.clock.advance(Duration::from_hours(1));
        let answer = valid(&sessions, &mut feed, &mut memory, &cookie, "act").await;
        assert_eq!(answer, VALID);
    }
    setup
        .clock
        .advance(Duration::from_hours(1) - Duration::from_millis(1));
    let before = valid(&sessions, &mut feed, &mut memory, &cookie, "act").await;
    assert_eq!(before, VALID);
    setup.clock.advance(Duration::from_millis(1));
    let after = valid(&sessions, &mut feed, &mut memory, &cookie, "act").await;
    assert_eq!(after, ENDED);
}

#[tokio::test]
async fn sgn_4_9_a_screen_session_has_no_idle_end_and_ends_at_its_own_longest_life() {
    let setup = Setup::new(1);
    let mut feed = setup.feed_on(&setup.store).await;
    let mut memory = HeldSessions::new();
    let created = setup
        .sessions()
        .create(
            &mut feed,
            &mut memory,
            new_screen_session(SessionsSessionDevice::Computer),
        )
        .await
        .unwrap();
    let cookie = cookie_of(&created);
    let sessions = Sessions {
        limits: SessionLimits {
            screen_longest: Some(Duration::from_hours(30 * 24)),
            ..setup.sessions().limits
        },
        ..setup.sessions()
    };
    setup.clock.advance(Duration::from_hours(13));
    let idle = valid(&sessions, &mut feed, &mut memory, &cookie, "auto").await;
    assert_eq!(idle, VALID);
    setup
        .clock
        .advance(Duration::from_hours(30 * 24 - 13) - Duration::from_millis(1));
    let before = valid(&sessions, &mut feed, &mut memory, &cookie, "auto").await;
    assert_eq!(before, VALID);
    setup.clock.advance(Duration::from_millis(1));
    let after = valid(&sessions, &mut feed, &mut memory, &cookie, "auto").await;
    assert_eq!(after, ENDED);
}

#[tokio::test]
async fn sgn_4_9_a_screen_session_without_a_known_longest_life_is_refused_as_ended() {
    let setup = Setup::new(1);
    let mut feed = setup.feed_on(&setup.store).await;
    let mut memory = HeldSessions::new();
    let created = setup
        .sessions()
        .create(
            &mut feed,
            &mut memory,
            new_screen_session(SessionsSessionDevice::Computer),
        )
        .await
        .unwrap();
    let cookie = cookie_of(&created);
    let answer = valid(&setup.sessions(), &mut feed, &mut memory, &cookie, "auto").await;
    assert_eq!(answer, ENDED);
}
