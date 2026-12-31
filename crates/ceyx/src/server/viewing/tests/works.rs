//! What the server does by itself: it reaches Accipiter, and asks its news once for every opening.

use std::collections::BTreeSet;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use ceyx_accipiter_client::Changed;
use ceyx_contracts::generated::HealthAccipiterState;
use ceyx_http_server::EventStream;
use ceyx_sign_in::accipiter_token::TokenAcceptance;
use ceyx_viewing::SessionsOfReaders;
use ceyx_web_door::admin::HealthPorts;

use super::Site;
use super::sessions::opening;
use crate::server::tests::accipiter::Told;
use crate::server::tests::folder;
use crate::server::tests::library::block_on;
use crate::server::viewing::keep_viewing;
use crate::server::viewing::works::tell_news;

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
