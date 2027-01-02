//! What the server does on its own for Viewing until it stops: it asks whether Accipiter is there until
//! it answers once (ADM-6.16), asks its news with one session for all (PRF-6.19), and ends the calls of
//! the sessions that ended (CON-14.6). Every wait is a sleep of the clock port (ENG-4.2).

use std::collections::BTreeSet;
use std::time::Duration;

use ceyx_accipiter_client::SessionTicket;
use ceyx_contracts::error::{ErrorClass, Failure};
use ceyx_events::{HeldOpening, SessionKey};
use ceyx_storage::sequence::SequenceName;
use ceyx_viewing::AccipiterPass;
use tokio::join;

use super::super::handlers::ServerPorts;
use super::super::shared::Shared;

/// How often Accipiter is asked whether it is ready, until it is.
const REACH_EVERY: Duration = Duration::from_secs(1);

/// How often the news are asked for [Default] (PRF-6.19).
const NEWS_EVERY: Duration = Duration::from_secs(15);

/// How often the sessions of the calls in course are looked at.
const SESSIONS_EVERY: Duration = Duration::from_secs(1);

/// The most sessions remembered as refused: more are those of sessions long gone.
const MOST_REFUSED: usize = 1_000;

/// Does all of it until `shared` is stopping (ADM-8.6).
pub(in super::super) async fn keep_viewing(shared: &'static Shared) {
    join!(reach(shared), keep_news(shared), keep_sessions(shared));
}

/// Asks Accipiter whether it is ready until it answers once.
async fn reach(shared: &'static Shared) {
    let state = &shared.viewing;
    while !state.is_reached() && !shared.is_stopping() {
        if state.accipiter().ready().await.outcome.is_ok() {
            state.note_reached();
        } else {
            shared.pause(REACH_EVERY).await;
        }
    }
}

/// Asks the news every 15 seconds.
async fn keep_news(shared: &'static Shared) {
    if !shared.viewing.has_accipiter() {
        return;
    }
    let mut refused = BTreeSet::new();
    loop {
        shared.pause(NEWS_EVERY).await;
        if shared.is_stopping() {
            return;
        }
        // What fails is asked again in the next round.
        let _failed = tell_news(shared, &mut refused).await;
    }
}

/// Asks once the news of the newest opening whose session of Accipiter lives, none of `refused`, and
/// tells them to the streams; a session that Accipiter refuses enters there. An opening that cannot ask
/// now, since its person has no token to send, leaves its place in this round to the next one.
///
/// # Errors
///
/// The failure of storage.
pub(super) async fn tell_news(
    shared: &'static Shared,
    refused: &mut BTreeSet<SessionKey>,
) -> Result<(), Failure> {
    let ports = ServerPorts(shared);
    if refused.len() > MOST_REFUSED {
        refused.clear();
    }
    let mut aside = refused.clone();
    while let Some((session, newest)) = shared.streams.newest_opening(&aside)? {
        match asker(&ports, &session, &newest.open).await {
            Ok(Some((pass, ticket))) => {
                return ask_news(shared, (&pass, &ticket), newest, refused).await;
            }
            Err(failure) if may_pass(failure.class()) => return Err(failure),
            Ok(None) | Err(_) => {
                aside.insert(newest.session_key());
            }
        }
    }
    Ok(())
}

/// The token and the ticket that ask the news for the opening `open` of `session`; `None` when the
/// opening is gone or its token is being renewed.
///
/// # Errors
///
/// The failure of the session, or of storage.
async fn asker(
    ports: &ServerPorts,
    session: &SequenceName,
    open: &str,
) -> Result<Option<(AccipiterPass, SessionTicket)>, Failure> {
    let Some(opening) = ports.opening_of(session, open).await? else {
        return Ok(None);
    };
    let pass = ports.pass_now(session, None).await?;
    Ok(pass.map(|pass| (pass, opening.ticket)))
}

/// Asks the news with the session of `newest`, and tells them to the streams or notes in `refused` that
/// Accipiter takes that session no more.
///
/// # Errors
///
/// [`Failure::internal`] when the lock of the streams is broken.
async fn ask_news(
    shared: &Shared,
    (pass, ticket): (&AccipiterPass, &SessionTicket),
    newest: HeldOpening,
    refused: &mut BTreeSet<SessionKey>,
) -> Result<(), Failure> {
    let accipiter = shared.viewing.accipiter();
    match accipiter.news(&pass.caller, ticket).await.outcome {
        Ok(news) => {
            if !news.usable {
                refused.insert(newest.session_key());
            }
            shared.streams.news_told(newest, news.changed)
        }
        Err(failure) => {
            if !may_pass(failure.class()) {
                refused.insert(newest.session_key());
            }
            Ok(())
        }
    }
}

/// Whether a failure of `class` says nothing of the session that asked: the next round tries it again.
fn may_pass(class: ErrorClass) -> bool {
    matches!(
        class,
        ErrorClass::Unavailable | ErrorClass::TooManyRequests | ErrorClass::Timeout
    )
}

/// Looks every second at the sessions of the calls in course.
async fn keep_sessions(shared: &'static Shared) {
    while !shared.is_stopping() {
        end_calls(shared).await;
        shared.pause(SESSIONS_EVERY).await;
    }
}

/// Ends the calls of the sessions that ended, by whoever ended them: each cancels its queries in
/// Accipiter.
pub(super) async fn end_calls(shared: &'static Shared) {
    let Ok(viewing) = shared.viewing.viewing() else {
        return;
    };
    for session in viewing.sessions_in_course() {
        if let Err(failure) = ServerPorts(shared).live(&session).await
            && failure.class() == ErrorClass::NotSignedIn
        {
            viewing.session_ended(&session);
        }
    }
}
