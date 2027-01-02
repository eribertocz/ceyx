//! The access token of a sign-in, checked against Accipiter before the session (SGN-5.2, SGN-5.7).

use std::sync::Mutex;

use ceyx_contracts::error::{Failure, RetryAfterErrorCode, RetryAfterSeconds};
use ceyx_sign_in::accipiter_token::{
    AcceptanceFuture, AccipiterTokens, CheckedToken, TokenAcceptance, TokenRefusal,
};
use ceyx_sign_in::attempt::SecretText;

use super::{ID_TOKEN, ID_TOKEN_WITHOUT_ROLE, Server, attempt_cookie, get, page_to, valid_return};
use super::{attempt_cleared, same_but_cookie_values, some_session_cookie};

/// What Accipiter says of every token, and the tokens it was asked of.
pub(super) struct Says {
    /// The answer.
    answer: Mutex<Result<CheckedToken, Failure>>,
    /// The tokens.
    asked: Mutex<Vec<String>>,
}

impl Default for Says {
    fn default() -> Self {
        Self {
            answer: Mutex::new(Ok(CheckedToken {
                acceptance: TokenAcceptance::Accepted,
                refusal: None,
            })),
            asked: Mutex::default(),
        }
    }
}

impl AccipiterTokens for Says {
    fn takes_new(&self) -> Result<(), Failure> {
        Ok(())
    }

    fn check<'a>(&'a self, token: &'a SecretText) -> AcceptanceFuture<'a> {
        self.asked.lock().unwrap().push(token.expose().to_owned());
        Box::pin(std::future::ready(*self.answer.lock().unwrap()))
    }
}

/// The answer of the return of a sign-in on `server`.
async fn returned(server: &Server) -> ceyx_http_server::Reply {
    let feed = server.feed().await;
    let routes = server.routes(&feed);
    let _ = get(&routes, "/signin?place=%2Fd%2Fsales", &[]).await;
    let cookie = attempt_cookie();
    get(&routes, &valid_return(), &[("Cookie", &cookie)]).await
}

#[tokio::test]
async fn sgn_5_2_a_token_accipiter_does_not_take_gives_a_session_without_data() {
    let server = Server::new(ID_TOKEN);
    *server.accipiter.answer.lock().unwrap() = Ok(CheckedToken {
        acceptance: TokenAcceptance::Refused,
        refusal: Some(TokenRefusal::Audience),
    });
    let reply = returned(&server).await;
    let expected = page_to("/d/sales")
        .with_cookie(some_session_cookie())
        .with_cookie(attempt_cleared());
    assert!(same_but_cookie_values(&reply, &expected), "{reply:?}");
    let asked = server.accipiter.asked.lock().unwrap();
    assert_eq!(*asked, ["invented-access-token"]);
}

#[tokio::test]
async fn sgn_5_7_a_sign_in_under_the_brake_answers_too_many_failures_and_makes_no_session() {
    let server = Server::new(ID_TOKEN);
    let wait = RetryAfterSeconds::new(42).unwrap();
    let braked = Failure::retry_after(RetryAfterErrorCode::SIGN_TOO_MANY_FAILURES, wait);
    *server.accipiter.answer.lock().unwrap() = Err(braked);
    let reply = format!("{:?}", returned(&server).await);
    assert!(!reply.contains("Set(Session"), "{reply}");
    assert!(
        server
            .index
            .of_sid("provider-session-1")
            .unwrap()
            .is_empty()
    );
    assert!(server.recording.acts.lock().unwrap().is_empty());
}

#[tokio::test]
async fn sgn_5_2_nobody_without_a_role_has_their_token_sent() {
    let server = Server::new(ID_TOKEN_WITHOUT_ROLE);
    let _refused = returned(&server).await;
    assert!(server.accipiter.asked.lock().unwrap().is_empty());
}
