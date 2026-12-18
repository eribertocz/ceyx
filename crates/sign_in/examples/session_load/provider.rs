//! The test identity provider of STO-12.1, in the program: it answers each refresh of the tokens
//! and each read of the user information, and counts the refreshes; or, as a claimant stopped,
//! it never answers.

use std::sync::atomic::{AtomicU32, Ordering};

use ceyx_sign_in::attempt::{ProviderCalls, ProviderFuture, ProviderReply, ProviderRequest};
use tokio::sync::Notify;

use crate::installation::{GROUP, ISSUER, SUBJECT};

/// The status of an answer.
const OK: u16 = 200;

/// The status of an address the provider does not serve.
const NOT_FOUND: u16 = 404;

/// What the provider does with a refresh.
enum Answers {
    /// It answers new tokens.
    Tokens,
    /// It never answers: the server that called it stopped (STO-12.12).
    Never(Notify),
}

/// The provider of one server in one case.
pub(crate) struct TestProvider {
    /// What it does with a refresh.
    answers: Answers,
    /// The refreshes it was sent.
    refreshes: AtomicU32,
}

impl TestProvider {
    /// A provider that answers every refresh.
    pub(crate) const fn answering() -> Self {
        Self {
            answers: Answers::Tokens,
            refreshes: AtomicU32::new(0),
        }
    }

    /// A provider that never answers: the server stops at its first refresh, once its claim is
    /// written.
    pub(crate) fn never_answering() -> Self {
        Self {
            answers: Answers::Never(Notify::new()),
            refreshes: AtomicU32::new(0),
        }
    }

    /// The refreshes it was sent.
    pub(crate) fn refreshes(&self) -> u32 {
        self.refreshes.load(Ordering::SeqCst)
    }

    /// Waits for the first refresh of a provider that never answers; at once for one that
    /// answers.
    pub(crate) async fn first_refresh(&self) {
        if let Answers::Never(called) = &self.answers {
            called.notified().await;
        }
    }
}

impl ProviderCalls for TestProvider {
    fn call(&self, request: ProviderRequest) -> ProviderFuture<'_> {
        let refresh = request.address == format!("{ISSUER}/token");
        let information = request.address == format!("{ISSUER}/userinfo");
        if refresh {
            self.refreshes.fetch_add(1, Ordering::SeqCst);
        }
        Box::pin(async move {
            if let (true, Answers::Never(called)) = (refresh, &self.answers) {
                called.notify_one();
                std::future::pending::<()>().await;
            }
            let (status, body) = if refresh {
                (OK, tokens())
            } else if information {
                (OK, user_information())
            } else {
                (NOT_FOUND, String::new())
            };
            Ok(Ok(ProviderReply {
                status,
                body: body.into_bytes(),
            }))
        })
    }
}

/// The token answer of a refresh: new tokens living 300 seconds, with no ID token.
fn tokens() -> String {
    r#"{"access_token":"load-access-1","token_type":"Bearer","expires_in":300,"refresh_token":"load-refresh-1"}"#
        .to_owned()
}

/// The user information of the person, with their groups (SGN-6.6).
fn user_information() -> String {
    format!(r#"{{"sub":"{SUBJECT}","groups":["{GROUP}"]}}"#)
}
