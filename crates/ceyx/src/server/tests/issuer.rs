//! The issuer kept while the server serves (SGN-2.2, ADM-6.1): a read that fails with nothing
//! held fails and leaves the server not ready; a read that fails later keeps what is held.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use ceyx_clock_and_randomness::{ManualClock, Randomness, WallTime};
use ceyx_crypto::SystemRandomness;
use ceyx_sign_in::attempt::{ProviderCalls, ProviderFuture, ProviderReply, ProviderRequest};
use ceyx_web_door::sign_out::SignOutPorts;

use super::{Provider, built, configuration, folder, free_port};
use crate::server::handlers::ServerPorts;

/// A provider that answers as [`Provider`] while it is up, and 503 while it is down.
struct Switched {
    /// Whether it answers.
    up: AtomicBool,
}

impl ProviderCalls for Switched {
    fn call(&self, request: ProviderRequest) -> ProviderFuture<'_> {
        if self.up.load(Ordering::SeqCst) {
            return Provider.call(request);
        }
        Box::pin(async {
            Ok(Ok(ProviderReply {
                status: 503,
                body: Vec::new(),
            }))
        })
    }
}

/// Runs `future` to its end on a runtime of its own.
fn block_on<F: std::future::Future>(future: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(future)
}

#[test]
fn adm_6_1_a_failed_read_of_the_issuer_fails_until_one_passes_then_keeps_it() {
    let folder = folder("issuer-switched");
    let text = std::fs::read_to_string(configuration(&folder, free_port())).unwrap();
    let clock = Arc::new(ManualClock::new(WallTime::from_unix_nanoseconds(
        1_796_893_200_000_000_000,
    )));
    let randomness: &'static dyn Randomness = Box::leak(Box::new(SystemRandomness));
    let provider = Arc::new(Switched {
        up: AtomicBool::new(false),
    });
    let calls: Arc<dyn ProviderCalls> = Arc::clone(&provider) as _;
    let (shared, _) = built(&folder, &text, &clock, randomness, calls);
    let ports = ServerPorts(shared);
    assert!(block_on(shared.issuer.refresh(&shared.issuer_source())).is_err());
    assert!(block_on(ports.provider()).is_none());
    assert!(!shared.issuer.is_loaded());
    provider.up.store(true, Ordering::SeqCst);
    assert!(block_on(shared.issuer.refresh(&shared.issuer_source())).is_ok());
    assert!(shared.issuer.is_loaded());
    provider.up.store(false, Ordering::SeqCst);
    clock.advance(Duration::from_hours(24));
    assert!(block_on(shared.issuer.refresh(&shared.issuer_source())).is_ok());
    assert!(block_on(ports.provider()).is_some());
}

#[test]
fn adm_7_13_a_server_whose_client_proves_itself_with_a_key_reads_it_from_its_pem() {
    let folder = folder("issuer-client-key");
    let text = std::fs::read_to_string(configuration(&folder, free_port()))
        .unwrap()
        .replace(
            "client_secret = { env = \"CLIENT_SECRET\" }",
            "client_key = { env = \"TLS_KEY\" }",
        );
    let clock = Arc::new(ManualClock::new(WallTime::from_unix_nanoseconds(
        1_796_893_200_000_000_000,
    )));
    let randomness: &'static dyn Randomness = Box::leak(Box::new(SystemRandomness));
    let (shared, _) = built(&folder, &text, &clock, randomness, super::provider());
    assert_eq!(shared.values.identity.client.client_id(), "ceyx");
}
