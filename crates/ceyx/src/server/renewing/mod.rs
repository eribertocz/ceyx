//! The renewal of the access tokens of the sessions this server holds (SGN-5.3 to SGN-5.5,
//! SGN-6.5, SGN-6.6), through the renewal of `ceyx_sign_in::renewal`.
//!
//! A session is kept renewed once a request finds it valid on this server ([`track`]). Every
//! tenth of a second the server looks at the sessions whose instant has come: a session whose
//! renewal is not due is looked at again a second later, so that its token is renewed 60
//! seconds before it expires (SGN-5.3); a claim another server holds is read every second, and
//! taken over when it has no result after 30 seconds (SGN-5.4); a try that could not reach the
//! provider is made again after its pause of 1 second, then doubling up to 60 seconds
//! (SGN-5.5). While the server is read-only no renewal is claimed; one that could not be written
//! is written once the mode ends, and neither ends the session (ADM-6.6). A session that ended, by the renewal or otherwise, is no longer kept; nor is one
//! that ended by time, which is never renewed (SGN-1.2).
//!
//! The identifiers of the sessions are held in memory only: nothing here logs, prints or
//! writes a token or an identifier (SGN-1.3). Every wait is a sleep of the clock port
//! (ENG-4.2).

mod tracked;

#[cfg(test)]
mod tests;

use std::time::Duration;

use ceyx_contracts::error::Failure;
use ceyx_http_server::{CookieName, RequestHead, request_cookie};
use ceyx_sign_in::renewal::{Renewal, RenewalSettings, Renewals};
use ceyx_sign_in::session::ValidSession;
use ceyx_storage::session::SessionIdentifier;

use super::shared::{Shared, feed_left};

pub(crate) use tracked::RenewedSessions;
use tracked::{Looked, Waiting};

/// How often the server looks for the sessions whose instant has come: a tenth of a second, so
/// that a try is made again within a tenth of a second of the end of its pause (SGN-5.5).
const LOOK_FOR_EVERY: Duration = Duration::from_millis(100);

/// Keeps renewed the session of the request `head`, found valid as `session` (SGN-5.3). Its
/// identifier is read from the session cookie alone (SGN-4.1).
pub(crate) fn track(shared: &Shared, head: &RequestHead, session: &ValidSession) {
    if let Some(cookie) = request_cookie(head, CookieName::Session) {
        let identifier = SessionIdentifier::from_bytes(*cookie.bits());
        let _ = shared
            .renewing
            .track(&identifier, session.record(), shared.clock.monotonic());
    }
}

/// Renews the sessions of `shared` as they come due, until it is stopping (ADM-8.6).
pub(crate) async fn keep_renewing(shared: &'static Shared) {
    while !shared.is_stopping() {
        let due = shared.renewing.due(
            shared.clock.monotonic(),
            shared.clock.wall_time(),
            &shared.values.lifetimes,
        );
        for looked in due {
            if shared.is_stopping() {
                return;
            }
            let outcome = renew_one(shared, &looked).await;
            let _ = shared
                .renewing
                .answered(looked, outcome, shared.clock.monotonic());
        }
        shared.clock.sleep(LOOK_FOR_EVERY).await;
    }
}

/// The renewal of the session `looked`, as what it waits for asks: renewed when due, its
/// watched claim read, its try made again (SGN-5.3 to SGN-5.5) or its kept renewal written
/// (ADM-6.6). The issuer, the feed and the
/// sessions in memory are held while it runs, in the order every request takes them.
///
/// # Errors
///
/// `CYX_INTERNAL` while no issuer was read; `CYX_STO_UNAVAILABLE` once the server wrote
/// "leaving"; the failures of [`Renewals::renew`].
async fn renew_one(shared: &Shared, looked: &Looked) -> Result<Renewal, Failure> {
    let issuer = shared.issuer.held().await;
    let read = issuer.as_ref().ok_or_else(Failure::internal)?;
    let identity = &shared.values.identity;
    let settings = RenewalSettings {
        algorithms: &identity.algorithms,
        groups_claim: &identity.groups_claim,
        groups_from: identity.groups_from,
        grants: &shared.grants,
    };
    let renewals = Renewals {
        sessions: shared.sessions(),
        calls: shared.calls.as_ref(),
        provider: &read.metadata,
        keys: read.keys.set(),
        client: &identity.client,
        settings: &settings,
    };
    let kept = shared.feed.read().await;
    let mut feed = kept.as_ref().ok_or_else(feed_left)?.lock().await;
    let mut memory = shared.memory.lock().await;
    let identifier = &looked.identifier;
    match &looked.waiting {
        Waiting::Due => renewals.renew(&mut feed, &mut memory, identifier).await,
        Waiting::Watching(watched) => {
            renewals
                .watch(&mut feed, &mut memory, identifier, watched.clone())
                .await
        }
        Waiting::Unwritten(kept) => {
            renewals
                .write_kept(&mut feed, &mut memory, identifier, kept.clone())
                .await
        }
        Waiting::Unreachable(held) => {
            renewals
                .retry(&mut feed, &mut memory, identifier, held.clone())
                .await
        }
    }
}
