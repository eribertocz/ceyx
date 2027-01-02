//! What the server does by itself: it reaches Accipiter, and asks its news once for every opening.

use std::collections::BTreeSet;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use ceyx_accipiter_client::Changed;
use ceyx_clock_and_randomness::{Clock, ManualClock, WallTime};
use ceyx_configuration::{Registry, read};
use ceyx_contracts::generated::{HealthAccipiterState, Instant, Uuid};
use ceyx_http_server::EventStream;
use ceyx_limits::ServersAlive;
use ceyx_sign_in::accipiter_token::TokenAcceptance;
use ceyx_viewing::SessionsOfReaders;
use ceyx_web_door::admin::HealthPorts;

use super::Site;
use super::sessions::{opening, session_of_another};
use crate::server::tests::accipiter::{Told, silent};
use crate::server::tests::library::block_on;
use crate::server::tests::{configuration_text, folder};
use crate::server::viewing::works::tell_news;
use crate::server::viewing::{ViewingState, keep_viewing};

/// Lets the works of the server go on for `time`.
async fn passes(site: &Site, time: Duration) {
    let step = Duration::from_millis(500);
    let mut passed = Duration::ZERO;
    while passed < time {
        for _ in 0..20 {
            tokio::task::yield_now().await;
        }
        site.server.clock.advance(step);
        passed += step;
    }
    for _ in 0..20 {
        tokio::task::yield_now().await;
    }
}

#[test]
fn adm_6_16_the_server_asks_until_accipiter_answers_once_and_health_says_its_state() {
    block_on(async {
        let accipiter = Arc::new(Told::default());
        let site = Site::with(&folder("viewing-reach"), Arc::clone(&accipiter) as _).await;
        let shared = site.server.shared;
        tokio::spawn(keep_viewing(shared));
        passes(&site, Duration::from_secs(3)).await;
        assert!(!shared.viewing.is_reached());
        assert!(accipiter.asked.load(Ordering::SeqCst) >= 3);
        let observed = site.ports().observed().await.unwrap().accipiter.unwrap();
        assert_eq!(observed.state, HealthAccipiterState::Unreachable);
        assert_eq!(observed.version, "0.0.0");
        assert!(!observed.supported);
        accipiter.is_ready.store(true, Ordering::SeqCst);
        passes(&site, Duration::from_secs(2)).await;
        assert!(shared.viewing.is_reached());
        // It goes down later: the server stays ready, and Health says it (ADM-4.3).
        accipiter.is_ready.store(false, Ordering::SeqCst);
        passes(&site, Duration::from_secs(5)).await;
        assert!(shared.viewing.is_reached());
        let observed = site.ports().observed().await.unwrap().accipiter.unwrap();
        assert_eq!(observed.state, HealthAccipiterState::Unreachable);
        shared.begin_stopping();
    });
}

#[test]
fn prf_6_19_con_14_7_test_case_34_one_request_of_news_a_round_tells_every_opening_behind() {
    block_on(async {
        let accipiter = Arc::new(Told::default());
        let site = Site::with(&folder("viewing-news"), Arc::clone(&accipiter) as _).await;
        let (shared, ports, session) = (site.server.shared, site.ports(), site.session());
        site.token(TokenAcceptance::Accepted).await;
        for open in ["open-1", "open-2", "open-3"] {
            let opening = opening(&site, open);
            ports.keep(&session, opening).await.unwrap();
        }
        let mut refused = BTreeSet::new();
        // Without a stream nobody would be told, and nothing is asked.
        tell_news(shared, &mut refused).await.unwrap();
        assert!(accipiter.tickets.lock().unwrap().is_empty());
        let (sink, stream) = EventStream::channel();
        let steps = shared.sealed_steps();
        let opened = shared
            .streams
            .open(&steps, session.clone(), None, Box::new(sink));
        opened.await.unwrap();
        tokio::spawn(keep_viewing(shared));
        passes(&site, Duration::from_secs(16)).await;
        assert_eq!(accipiter.tickets.lock().unwrap().len(), 1);
        *accipiter.news.lock().unwrap() = Some(Changed {
            data: true,
            model: false,
        });
        passes(&site, Duration::from_secs(45)).await;
        let told = accipiter.tickets.lock().unwrap().clone();
        assert_eq!(told.len(), 4, "{told:?}");
        assert!(
            told.iter()
                .all(|ticket| ticket.starts_with("ticket-of-open-"))
        );
        shared.streams.close();
        drop(stream);
        shared.begin_stopping();
    });
}

#[test]
fn prf_6_19_an_opening_that_cannot_ask_leaves_its_place_to_the_next_one() {
    block_on(async {
        let accipiter = Arc::new(Told::default());
        let site = Site::with(&folder("viewing-news-next"), Arc::clone(&accipiter) as _).await;
        let (shared, ports) = (site.server.shared, site.ports());
        site.token(TokenAcceptance::Accepted).await;
        let (session, other) = (site.session(), session_of_another(&site).await);
        let mut newest = opening(&site, "newest");
        newest.description.published_at = Instant::parse("2026-06-30T06:00:00Z").unwrap();
        ports.keep(&session, newest).await.unwrap();
        ports.keep(&other, opening(&site, "older")).await.unwrap();
        let mut streams = Vec::new();
        for of in [&session, &other] {
            let (sink, stream) = EventStream::channel();
            let steps = shared.sealed_steps();
            let opened = shared
                .streams
                .open(&steps, of.clone(), None, Box::new(sink));
            opened.await.unwrap();
            streams.push(stream);
        }
        let mut refused = BTreeSet::new();
        // Accipiter takes no token of the first person, or theirs is being renewed: the other one asks,
        // once a round, and nobody is set aside for later.
        for acceptance in [TokenAcceptance::Refused, TokenAcceptance::RefusedInUse] {
            site.token(acceptance).await;
            accipiter.tickets.lock().unwrap().clear();
            let nothing = Changed {
                data: false,
                model: false,
            };
            *accipiter.news.lock().unwrap() = Some(nothing);
            tell_news(shared, &mut refused).await.unwrap();
            assert_eq!(*accipiter.tickets.lock().unwrap(), ["ticket-of-older"]);
            assert!(refused.is_empty());
        }
        site.token(TokenAcceptance::Accepted).await;
        accipiter.tickets.lock().unwrap().clear();
        tell_news(shared, &mut refused).await.unwrap();
        assert_eq!(*accipiter.tickets.lock().unwrap(), ["ticket-of-newest"]);
        // A session Accipiter refuses is not asked again.
        *accipiter.news.lock().unwrap() = None;
        for _ in 0..3 {
            tell_news(shared, &mut refused).await.unwrap();
        }
        let asked = accipiter.tickets.lock().unwrap().clone();
        assert_eq!(asked[1..], ["ticket-of-newest", "ticket-of-older"]);
        shared.streams.close();
        drop(streams);
    });
}

#[test]
fn con_12_12_adm_6_16_the_version_is_the_configured_one_and_without_an_address_there_is_none() {
    // Absolute on every platform, as the configuration asks.
    let folder = folder("viewing-version");
    let read = |table: &str| {
        let text = configuration_text(&folder, 1);
        let (before, _) = text.split_once("[accipiter]").unwrap();
        let text = format!("{before}{table}");
        let configuration = read(&text, &Registry::installation_0_5_0()).unwrap();
        let clock: Arc<dyn Clock> = Arc::new(ManualClock::new(WallTime::from_unix_nanoseconds(0)));
        let server = Uuid::parse("01938f2a-0000-7000-8000-000000000001").unwrap();
        let alive = Arc::new(ServersAlive::new(server));
        ViewingState::read(&configuration, silent(), (&alive, &clock)).unwrap()
    };
    let address = "[accipiter]\naddress = \"https://accipiter.example\"\n";
    let versioned = read(&format!("{address}version = \"0.9.0\"\n"));
    assert_eq!(versioned.configured_version(), "0.9.0");
    assert!(versioned.has_accipiter() && !versioned.is_reached());
    assert_eq!(read(address).configured_version(), "0.0.0");
    for without in ["", "[accipiter]\nresource = \"accipiter\"\n"] {
        let state = read(without);
        assert!(!state.has_accipiter() && state.is_reached());
    }
}
