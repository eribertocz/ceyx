//! The sessions of the readers for Viewing: the token each asks Accipiter with, and its openings
//! (SGN-5.2, SGN-5.3, SGN-5.6, CON-9.11, STO-7.9).
//!
//! The renewal of a token is of [`renewing`](crate::server::renewing), which looks at every session
//! this server met: who needs the next token marks the refused one and waits for it here.

use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use ceyx_accipiter_client::{AccessToken, Caller, TokenStanding};
use ceyx_clock_and_randomness::MonotonicInstant;
use ceyx_contracts::error::Failure;
use ceyx_delivery::CatalogOfPerson;
use ceyx_roles::{Groups, Person, Role};
use ceyx_sign_in::accipiter_token::{TokenAcceptance, no_data};
use ceyx_sign_in::renewal::access_token_sendable;
use ceyx_sign_in::session::{SessionRecord, SessionTokens, StoredOpening};
use ceyx_storage::sequence::SequenceName;
use ceyx_storage::session::TokenGeneration;
use ceyx_storage::store::is_read_only;
use ceyx_viewing::{AccipiterPass, CAPABILITIES_REFRESH, ServerFuture, SessionsOfReaders};

use super::{brake_share, unavailable};
use crate::server::handlers::ServerPorts;
use crate::server::shared::feed_left;

/// How long a call waits for the token that takes the place of one that expired or was refused: that
/// of a call to the provider, so that a renewal in course is not missed (SGN-5.4).
const RENEWAL_WAIT: Duration = Duration::from_secs(10);

/// How often it looks meanwhile.
const LOOK_EVERY: Duration = Duration::from_millis(100);

/// The role and the groups of each session when it last asked Accipiter, and when.
#[derive(Default)]
pub(super) struct RightsSeen(Mutex<BTreeMap<SequenceName, (Role, Groups, MonotonicInstant)>>);

impl RightsSeen {
    /// Notes the rights of `record`, the session `session`, at `now`, and says whether they are others
    /// than the last ones. A session that asked nothing for as long as what depends on them is kept is
    /// forgotten.
    fn changed(
        &self,
        session: &SequenceName,
        record: &SessionRecord,
        now: MonotonicInstant,
    ) -> bool {
        let mut seen = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let rights = (record.role, record.groups.clone(), now);
        let before = seen.insert(session.clone(), rights);
        if before.is_none() {
            seen.retain(|_, (_, _, at)| {
                let age = now.duration_since(*at);
                age.is_none_or(|age| age < CAPABILITIES_REFRESH)
            });
        }
        before.is_some_and(|(role, groups, _)| role != record.role || groups != record.groups)
    }
}

/// The person of `record`.
pub(super) fn person_of(record: &SessionRecord) -> Person {
    let person = &record.entry.person;
    Person {
        issuer: person.issuer().to_owned(),
        subject: person.subject().to_owned(),
    }
}

impl ServerPorts {
    /// The record of the live session `session`.
    ///
    /// # Errors
    ///
    /// `CYX_SIGN_SESSION_ENDED` once it ended; the failure of storage.
    pub(super) async fn live(&self, session: &SequenceName) -> Result<SessionRecord, Failure> {
        let mut memory = self.0.held_sessions().await;
        self.0.sessions().live_named(&mut memory, session).await
    }

    /// Changes the live session `session` as `change` says, and tells its streams.
    ///
    /// # Errors
    ///
    /// Those of [`ServerPorts::live`], that of the read-only mode, and `CYX_STO_UNAVAILABLE` once the
    /// server wrote "leaving".
    pub(super) async fn change(
        &self,
        session: &SequenceName,
        change: &(dyn Fn(&mut SessionRecord) -> bool + Sync),
    ) -> Result<(), Failure> {
        let shared = self.0;
        {
            let kept = shared.feed.read().await;
            let mut feed = kept.as_ref().ok_or_else(feed_left)?.lock().await;
            let mut memory = shared.held_sessions().await;
            let sessions = shared.sessions();
            let changed = sessions.change_named(&mut feed, &mut memory, session, change);
            changed.await?;
        }
        shared.streams.note_step(session);
        Ok(())
    }

    /// What Accipiter says of the token of `record`, not known until now, which the session then keeps.
    ///
    /// # Errors
    ///
    /// The brake of SGN-5.7.
    async fn found_out(
        &self,
        session: &SequenceName,
        tokens: &SessionTokens,
    ) -> Result<TokenAcceptance, Failure> {
        let checked = self.0.viewing.tokens().check(&tokens.access_token).await?;
        if let Some(refusal) = checked.refusal {
            refusal.log(None);
        }
        let found = checked.acceptance;
        if found != TokenAcceptance::Unknown {
            let generation = tokens.generation;
            // What could not be written is found out again.
            let _unwritten = self
                .change(session, &move |record| {
                    let now = &mut record.tokens;
                    let is_it =
                        now.generation == generation && now.acceptance == TokenAcceptance::Unknown;
                    if is_it {
                        now.acceptance = found;
                    }
                    is_it
                })
                .await;
        }
        Ok(found)
    }

    /// What `session` asks Accipiter with now, `None` while it waits for the token that takes the place
    /// of one that expired, or of that of the generation `refused`.
    ///
    /// # Errors
    ///
    /// Those of [`SessionsOfReaders::pass`].
    pub(super) async fn pass_now(
        &self,
        session: &SequenceName,
        refused: Option<TokenGeneration>,
    ) -> Result<Option<AccipiterPass>, Failure> {
        let shared = self.0;
        let record = self.live(session).await?;
        let tokens = &record.tokens;
        if tokens.acceptance == TokenAcceptance::Refused {
            return Err(no_data());
        }
        let is_old = refused.is_some_and(|refused| tokens.generation <= refused);
        if is_old || !access_token_sendable(tokens, shared.clock.wall_time()) {
            return Ok(None);
        }
        let acceptance = match tokens.acceptance {
            TokenAcceptance::Unknown => self.found_out(session, tokens).await?,
            known => known,
        };
        let standing = match acceptance {
            TokenAcceptance::Refused => return Err(no_data()),
            TokenAcceptance::RefusedInUse => return Ok(None),
            TokenAcceptance::Accepted => TokenStanding::Accepted,
            TokenAcceptance::Unknown => TokenStanding::NotYetAccepted,
        };
        let state = &shared.viewing;
        if state
            .rights
            .changed(session, &record, shared.clock.monotonic())
        {
            let person = person_of(&record);
            state.capabilities.changed(&person);
            if let Some(catalogs) = state.catalogs() {
                catalogs.changed(&person);
            }
        }
        Ok(Some(AccipiterPass {
            caller: Caller {
                token: AccessToken::new(tokens.access_token.expose().to_owned()),
                standing,
                brake: brake_share(state.values.brake, &shared.alive, shared.clock),
            },
            generation: tokens.generation,
        }))
    }

    /// As [`ServerPorts::pass_now`], waiting for the token.
    ///
    /// # Errors
    ///
    /// Those of [`ServerPorts::pass_now`]; `CYX_ADM_NEIGHBOR_UNAVAILABLE` when no token comes: the
    /// provider does not answer.
    async fn pass_after(
        &self,
        session: &SequenceName,
        refused: Option<TokenGeneration>,
    ) -> Result<AccipiterPass, Failure> {
        let clock = self.0.clock;
        let started = clock.monotonic();
        loop {
            if let Some(pass) = self.pass_now(session, refused).await? {
                return Ok(pass);
            }
            let waited = clock.monotonic().duration_since(started);
            if waited.is_none_or(|waited| waited >= RENEWAL_WAIT) {
                return Err(unavailable());
            }
            clock.sleep(LOOK_EVERY).await;
        }
    }

    /// Marks the token of `refused`, which Accipiter had taken, as refused now, so that it is renewed at
    /// once (ERR-3.4), and waits for the next one.
    ///
    /// # Errors
    ///
    /// Those of [`ServerPorts::pass_after`]; `CYX_SIGN_ACCIPITER_AUDIENCE` from a read-only server, which
    /// renews nothing.
    async fn pass_instead(
        &self,
        session: &SequenceName,
        refused: &AccipiterPass,
    ) -> Result<AccipiterPass, Failure> {
        let generation = refused.generation;
        let marked = self
            .change(session, &move |record| {
                let now = &mut record.tokens;
                let is_it = now.generation == generation
                    && matches!(
                        now.acceptance,
                        TokenAcceptance::Accepted | TokenAcceptance::Unknown
                    );
                if is_it {
                    now.acceptance = TokenAcceptance::RefusedInUse;
                }
                is_it
            })
            .await;
        match marked {
            Err(failure) if is_read_only(&failure) => Err(no_data()),
            Err(failure) => Err(failure),
            Ok(()) => self.pass_after(session, Some(generation)).await,
        }
    }

    /// The opening `open` of `session`: what this server knows first, then what storage holds
    /// (STO-7.9).
    ///
    /// # Errors
    ///
    /// Those of [`ServerPorts::live`].
    pub(super) async fn opening_of(
        &self,
        session: &SequenceName,
        open: &str,
    ) -> Result<Option<StoredOpening>, Failure> {
        let unwritten = &self.0.viewing.unwritten;
        // A session that ended has no opening, not even one that could not be written.
        let of = |record: SessionRecord| {
            let mut openings = record.openings.into_iter();
            openings.find(|opening| opening.open == open)
        };
        let known = of(self.live(session).await?);
        if let Some(kept) = unwritten.of(session, open) {
            return Ok(kept.into_live());
        }
        if known.is_some() {
            return Ok(known);
        }
        self.0.memory.lock().await.read_again_named(session);
        Ok(of(self.live(session).await?))
    }
}

impl SessionsOfReaders for ServerPorts {
    fn pass<'a>(&'a self, session: &'a SequenceName) -> ServerFuture<'a, AccipiterPass> {
        Box::pin(self.pass_after(session, None))
    }

    fn renewed<'a>(
        &'a self,
        session: &'a SequenceName,
        refused: &'a AccipiterPass,
    ) -> ServerFuture<'a, AccipiterPass> {
        Box::pin(self.pass_instead(session, refused))
    }

    fn opening<'a>(
        &'a self,
        session: &'a SequenceName,
        open: &'a str,
    ) -> ServerFuture<'a, Option<StoredOpening>> {
        Box::pin(self.opening_of(session, open))
    }

    fn keep<'a>(
        &'a self,
        session: &'a SequenceName,
        opening: StoredOpening,
    ) -> ServerFuture<'a, ()> {
        Box::pin(self.kept(session, opening, false))
    }

    fn forget<'a>(&'a self, session: &'a SequenceName, open: &'a str) -> ServerFuture<'a, ()> {
        Box::pin(async move {
            match self.opening_of(session, open).await? {
                Some(opening) => self.kept(session, opening, true).await,
                None => Ok(()),
            }
        })
    }
}

impl ServerPorts {
    /// Writes `opening` with `session`, or takes it away when it `is_closed`. A read-only server, which
    /// goes on showing dashboards, holds in memory what it cannot write (ADM-6.6).
    ///
    /// # Errors
    ///
    /// Those of [`ServerPorts::change`], but that of the read-only mode.
    async fn kept(
        &self,
        session: &SequenceName,
        opening: StoredOpening,
        is_closed: bool,
    ) -> Result<(), Failure> {
        let now = self.0.clock.wall_time();
        let unwritten = &self.0.viewing.unwritten;
        let change = |record: &mut SessionRecord| {
            if is_closed {
                record.openings.retain(|held| held.open != opening.open);
            } else {
                ceyx_sign_in::session::keep_opening(&mut record.openings, opening.clone(), now);
            }
            true
        };
        match self.change(session, &change).await {
            Err(failure) if is_read_only(&failure) => {
                unwritten.keep(session, opening, is_closed, now);
                Ok(())
            }
            Err(failure) => Err(failure),
            Ok(()) => {
                unwritten.written(session, &opening.open);
                Ok(())
            }
        }
    }
}
