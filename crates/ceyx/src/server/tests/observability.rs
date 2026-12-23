//! Where the technical log goes (ADM-6.8, REL-4.6): standard output, or the OTLP destination of
//! `observability.logs`, whose export ends with the server.

use std::sync::Arc;

use ceyx_clock_and_randomness::{Clock, ManualClock, Randomness, WallTime};
use ceyx_configuration::{Registry, read, read_secrets};
use ceyx_crypto::SystemRandomness;

use super::library::block_on;
use super::{configuration_text, folder, free_port, secrets};
use crate::server::observability::Observability;

/// Opens the log of the configuration of the store folder `name` with the lines `more`, writes one
/// record through it and stops it.
fn open_and_stop(name: &str, more: &str) {
    let text = format!("{}{more}", configuration_text(&folder(name), free_port()));
    let configuration = read(&text, &Registry::installation_0_4_0()).unwrap();
    let secrets = read_secrets(&configuration, &secrets()).unwrap();
    let clock: Arc<dyn Clock> = Arc::new(ManualClock::new(WallTime::from_unix_nanoseconds(0)));
    let randomness: Arc<dyn Randomness> = Arc::new(SystemRandomness);
    block_on(async {
        let (log, lines) =
            Observability::open(&configuration, &secrets, &clock, &randomness).unwrap();
        tracing::subscriber::with_default(lines, || tracing::info!(event = "invented"));
        log.stop().await;
    });
}

#[test]
fn rel_4_6_adm_6_8_the_log_goes_to_standard_output_by_default() {
    open_and_stop("log-default", "");
    open_and_stop("log-stdout", "\n[observability]\nlogs = \"stdout\"\n");
}

#[test]
fn rel_4_6_adm_6_8_the_log_of_an_otlp_destination_ends_though_nothing_answers_there() {
    let taken = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = taken.local_addr().unwrap().port();
    drop(taken);
    open_and_stop(
        "log-exported",
        &format!("\n[observability]\nlogs = \"https://127.0.0.1:{port}\"\n"),
    );
}
