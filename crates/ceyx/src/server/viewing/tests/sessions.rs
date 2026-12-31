//! The token and the openings of a session.

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use ceyx_accipiter_client::{SessionIdentifier, SessionTicket, TokenStanding};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{Identity, Instant, OpeningSession, OpeningSessionKind};
use ceyx_delivery::CatalogOfPerson;
use ceyx_index::session::SessionPerson;
use ceyx_sign_in::accipiter_token::TokenAcceptance;
use ceyx_sign_in::session::{MOST_OPENINGS, OpeningChange, SessionRecord, StoredOpening};
use ceyx_storage::sequence::SequenceName;
use ceyx_storage::session::SessionIdentifier as SessionKey;
use ceyx_text::collation::InterfaceLanguage;
use ceyx_viewing::SessionsOfReaders;

use super::{Site, sales};
use crate::server::tests::accipiter::{Told, silent};
use crate::server::tests::folder;
use crate::server::tests::library::block_on;

/// `CYX_SIGN_ACCIPITER_AUDIENCE`.
const NO_DATA: Failure = Failure::new(ErrorCode::SIGN_ACCIPITER_AUDIENCE);

/// An opening named `open`, used now.
pub(super) fn opening(site: &Site, open: &str) -> StoredOpening {
    let at = |text: &str| Instant::parse(text).unwrap();
    StoredOpening {
        open: open.to_owned(),
        dashboard: sales(),
        version: Identity::parse(&format!("sha256:{}", "1".repeat(64))).unwrap(),
        ticket: SessionTicket::new(format!("ticket-of-{open}")),
        session: SessionIdentifier("s-1".to_owned()),
        model: "model-1".to_owned(),
        description: OpeningSession {
            ends_at: at("2099-01-01T00:00:00Z"),
            expiry_shortened: false,
            has_live_tables: false,
            kind: OpeningSessionKind::Current,
            publication: "manifest-1".to_owned(),
            published_at: at("2026-06-30T05:00:00Z"),
            reference_time: at("2026-06-30T12:00:00Z"),
            time_zone: "UTC".to_owned(),
        },
        last_used: site.server.shared.clock.wall_time(),
    }
}

/// Changes the session of `site` as `change` says.
async fn changed(site: &Site, change: impl Fn(&mut SessionRecord) + Sync) {
    let session = site.session();
    let ports = site.ports();
    let change = |record: &mut SessionRecord| {
        change(record);
        true
    };
    ports.change(&session, &change).await.unwrap();
}

/// The live session of another person.
pub(super) async fn session_of_another(site: &Site) -> SequenceName {
    let shared = site.server.shared;
    let mut record = site.ports().live(&site.session()).await.unwrap();
    record.entry.person = SessionPerson::new("https://id.example.com".to_owned(), "b".to_owned());
    record.openings.clear();
    let sequence = SessionKey::from_bytes([9; 32]).sequence().unwrap();
    let step = record.step().unwrap();
    let written = shared.sealed_steps().write(&sequence, None, step).await;
    written.unwrap().unwrap();
    sequence
}

/// What `work` gives, while the clock of `site` goes on.
async fn while_time_passes<T>(site: &Site, work: impl Future<Output = T>) -> T {
    let mut work = std::pin::pin!(work);
    loop {
        tokio::select! {
            biased;
            done = &mut work => return done,
            () = tokio::task::yield_now() => {}
        }
        site.server.clock.advance(Duration::from_millis(50));
    }
}

#[test]
fn sgn_5_2_a_token_accipiter_does_not_take_gives_no_data_and_one_it_takes_is_sent() {
    block_on(async {
        let site = Site::new("viewing-token").await;
        let (ports, session) = (site.ports(), site.session());
        // The token of the provider of the tests is not one whose claims can be read.
        assert_eq!(ports.pass(&session).await, Err(NO_DATA));
        site.token(TokenAcceptance::Accepted).await;
        let pass = ports.pass(&session).await.unwrap();
        assert_eq!(pass.caller.standing, TokenStanding::Accepted);
        assert_eq!(pass.caller.brake.0.get(), 10);
        // One not known is found out at its first use, and what was found is kept: that of the
        // laboratory names no audience.
        site.token(TokenAcceptance::Unknown).await;
        assert_eq!(ports.pass(&session).await, Err(NO_DATA));
        let record = ports.live(&session).await.unwrap();
        assert_eq!(record.tokens.acceptance, TokenAcceptance::Refused);
    });
}

#[test]
fn err_3_4_a_token_refused_in_use_waits_for_the_next_one_and_is_never_sent_again() {
    block_on(async {
        let site = Site::new("viewing-renewed").await;
        let (ports, session) = (site.ports(), site.session());
        site.token(TokenAcceptance::Accepted).await;
        let refused = ports.pass(&session).await.unwrap();
        let renewal = async {
            loop {
                let record = ports.live(&session).await.unwrap();
                if record.tokens.acceptance == TokenAcceptance::RefusedInUse {
                    break;
                }
                tokio::task::yield_now().await;
            }
            changed(&site, |record| {
                record.tokens.generation = record.tokens.generation.next().unwrap();
                record.tokens.acceptance = TokenAcceptance::Accepted;
            })
            .await;
        };
        let work = async { tokio::join!(ports.renewed(&session, &refused), renewal).0 };
        let next = while_time_passes(&site, work).await.unwrap();
        assert!(next.generation > refused.generation);
        // A second query with the old token asks for no other renewal.
        let again = ports.renewed(&session, &refused).await.unwrap();
        assert_eq!(again, next);
        // With a provider that does not answer, the wait ends.
        let work = ports.renewed(&session, &next);
        let failure = while_time_passes(&site, work).await.unwrap_err();
        assert_eq!(failure.code_text(), "CYX_ADM_NEIGHBOR_UNAVAILABLE");
    });
}

#[test]
fn con_9_11_sto_7_9_an_opening_goes_on_in_another_server_and_ends_with_its_session() {
    block_on(async {
        let folder = folder("viewing-openings");
        let site = Site::with(&folder, silent()).await;
        let (ports, session) = (site.ports(), site.session());
        ports.live(&session).await.unwrap();
        let store = folder.clone();
        let other = std::thread::spawn(move || Site::beside(&store));
        let other = other.join().unwrap();
        let elsewhere = other.ports();
        // The other server holds the session in memory from before the opening.
        elsewhere.live(&session).await.unwrap();
        let kept = opening(&site, "open-1");
        ports.keep(&session, kept.clone()).await.unwrap();
        let found = elsewhere.opening(&session, "open-1").await.unwrap();
        assert_eq!(found, Some(kept));
        // It is only of its session, and one that never was is the same.
        let of_other = session_of_another(&site).await;
        for open in ["open-1", "open-2"] {
            assert_eq!(elsewhere.opening(&of_other, open).await, Ok(None));
        }
        elsewhere.forget(&session, "open-1").await.unwrap();
        ports.0.memory.lock().await.read_again_named(&session);
        assert_eq!(ports.opening(&session, "open-1").await, Ok(None));
        let nobody = SequenceName::new("sessions/none").unwrap();
        let ended = Failure::new(ErrorCode::SIGN_SESSION_ENDED);
        assert_eq!(ports.opening(&nobody, "open-1").await, Err(ended));
    });
}

#[test]
fn adm_6_6_a_read_only_server_goes_on_showing_what_it_opens() {
    block_on(async {
        let (site, store) = super::served::faulty_site("viewing-read-only");
        let (ports, session) = (site.ports(), site.session());
        let before = opening(&site, "open-1");
        ports.keep(&session, before.clone()).await.unwrap();
        store.refuses_sessions.store(true, Ordering::SeqCst);
        let during = opening(&site, "open-2");
        ports.keep(&session, during.clone()).await.unwrap();
        let found = ports.opening(&session, "open-2").await.unwrap();
        assert_eq!(found, Some(during.clone()));
        ports.forget(&session, "open-1").await.unwrap();
        assert_eq!(ports.opening(&session, "open-1").await, Ok(None));
        // Its next use once the mode ended writes it.
        store.refuses_sessions.store(false, Ordering::SeqCst);
        ports.keep(&session, during.clone()).await.unwrap();
        let record = ports.live(&session).await.unwrap();
        assert!(record.openings.contains(&during));
    });
}

#[test]
fn con_9_11_con_9_15_a_use_and_a_session_opened_again_at_once_both_stay() {
    block_on(async {
        let (site, store) = super::served::faulty_site("viewing-changes");
        let (ports, session) = (site.ports(), site.session());
        let at_first = opening(&site, "open-1");
        ports.keep(&session, at_first.clone()).await.unwrap();
        // Written, and held in memory by a server that writes nothing (ADM-6.6).
        for (is_refused, name) in [(false, "second"), (true, "third")] {
            store.refuses_sessions.store(is_refused, Ordering::SeqCst);
            let before = ports.opening(&session, "open-1").await.unwrap().unwrap();
            site.server.clock.advance(Duration::from_mins(6));
            let now = site.server.shared.clock.wall_time();
            let reopened = |to: &str| OpeningChange::Reopened {
                from: before.ticket.clone(),
                opening: Box::new(StoredOpening {
                    ticket: SessionTicket::new(to.to_owned()),
                    ..before.clone()
                }),
            };
            // The use was read before the session was opened again, and is written after it.
            for change in [reopened(name), OpeningChange::Used(now), reopened("late")] {
                ports
                    .change_opening(&session, "open-1", change)
                    .await
                    .unwrap();
            }
            let found = ports.opening(&session, "open-1").await.unwrap().unwrap();
            assert_eq!(found.ticket.expose(), name);
            assert_eq!(found.last_used, now);
        }
        // The next change once the mode ended writes what was held; one that was closed stays closed.
        store.refuses_sessions.store(false, Ordering::SeqCst);
        site.server.clock.advance(Duration::from_mins(6));
        let used = OpeningChange::Used(site.server.shared.clock.wall_time());
        ports
            .change_opening(&session, "open-1", used.clone())
            .await
            .unwrap();
        let record = ports.live(&session).await.unwrap();
        assert_eq!(record.openings[0].ticket.expose(), "third");
        ports.forget(&session, "open-1").await.unwrap();
        ports
            .change_opening(&session, "open-1", used)
            .await
            .unwrap();
        assert_eq!(ports.opening(&session, "open-1").await, Ok(None));
    });
}

#[test]
fn adm_6_6_sto_7_6_what_a_read_only_server_holds_of_a_session_has_a_limit() {
    block_on(async {
        let (site, store) = super::served::faulty_site("viewing-held");
        let (ports, session) = (site.ports(), site.session());
        store.refuses_sessions.store(true, Ordering::SeqCst);
        for index in 0..=MOST_OPENINGS {
            site.server.clock.advance(Duration::from_millis(1));
            let opening = opening(&site, &format!("open-{index}"));
            ports.keep(&session, opening).await.unwrap();
        }
        // The one used longest ago made room for the last one.
        assert_eq!(ports.opening(&session, "open-0").await, Ok(None));
        for index in [1, MOST_OPENINGS] {
            let open = format!("open-{index}");
            assert!(ports.opening(&session, &open).await.unwrap().is_some());
        }
    });
}

#[test]
fn con_29_9_the_catalog_is_asked_in_the_language_the_person_reads_with_a_token_of_theirs() {
    block_on(async {
        let accipiter = Arc::new(Told::default());
        let site = Site::with(&folder("viewing-language"), Arc::clone(&accipiter) as _).await;
        let (ports, person) = (site.ports(), site.reader().person);
        // Without a token Accipiter takes there is no catalog, and nothing is asked.
        let none = ports.catalog(&person, InterfaceLanguage::Spanish).await;
        assert_eq!(none, Ok(None));
        site.token(TokenAcceptance::Accepted).await;
        for language in [InterfaceLanguage::Spanish, InterfaceLanguage::English] {
            assert!(ports.catalog(&person, language).await.is_err());
        }
        let asked = accipiter.languages.lock().unwrap().clone();
        assert_eq!(
            asked,
            [InterfaceLanguage::Spanish, InterfaceLanguage::English]
        );
    });
}
