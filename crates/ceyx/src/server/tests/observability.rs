//! What the server sends of itself (ADM-6.8, REL-4.6): the technical log on standard output or to
//! the OTLP destination of `observability.logs`, the metrics and the traces to theirs, nothing
//! without one; and how a turn of maintenance is counted (ADM-6.11).

use std::sync::{Arc, Mutex};
use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, ManualClock, Randomness, WallTime};
use ceyx_configuration::{Registry, read, read_secrets};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_crypto::SystemRandomness;
use ceyx_telemetry::{
    Door, LogLines, MaintenanceWork, OtlpDestinations, OtlpExport, OtlpSendFuture, OtlpSender,
    Outcome,
};
use uuid::Uuid;

use super::library::{block_on, server};
use super::{configuration_text, folder, free_port, secrets};
use crate::server::gauges::record_gauges;
use crate::server::observability::Observability;
use crate::server::turns::counted;

/// What the server sends with the configuration of the store folder `name` and the lines `more`,
/// opened inside the runtime of the caller.
fn opened(name: &str, more: &str) -> (Observability, LogLines) {
    let text = format!("{}{more}", configuration_text(&folder(name), free_port()));
    let configuration = read(&text, &Registry::installation_0_4_0()).unwrap();
    let secrets = read_secrets(&configuration, &secrets()).unwrap();
    let clock: Arc<dyn Clock> = Arc::new(ManualClock::new(WallTime::from_unix_nanoseconds(0)));
    let randomness: Arc<dyn Randomness> = Arc::new(SystemRandomness);
    Observability::open(&configuration, &secrets, &clock, &randomness).unwrap()
}

/// Opens what [`opened`] gives, writes one record, one count and one span through it and stops it.
fn open_and_stop(name: &str, more: &str) {
    block_on(async {
        let (observability, lines) = opened(name, more);
        tracing::subscriber::with_default(lines, || tracing::info!(event = "invented"));
        observability.metrics().storage_conflict();
        let tracer = observability.tracer();
        tracer
            .start_request("GET /", Uuid::from_u128(1), Door::Web)
            .end(Outcome::Ok);
        observability.stop().await;
    });
}

#[test]
fn rel_4_6_adm_6_8_the_log_goes_to_standard_output_by_default() {
    open_and_stop("log-default", "");
    open_and_stop("log-stdout", "\n[observability]\nlogs = \"stdout\"\n");
}

#[test]
fn adm_6_8_without_a_destination_nothing_is_read_kept_or_sent() {
    block_on(async {
        let (observability, _) = opened("observed-by-nobody", "");
        observability.read_gauges(|_| panic!("read for nobody"));
        observability.stop().await;
    });
}

#[test]
fn rel_4_6_adm_6_8_adm_6_10_the_export_ends_though_nothing_answers_at_its_destinations() {
    let taken = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = taken.local_addr().unwrap().port();
    drop(taken);
    for signals in [&["logs"][..], &["traces", "metrics"]] {
        let lines: String = signals
            .iter()
            .flat_map(|signal| {
                [signal, " = \"https://127.0.0.1:", &port.to_string(), "\"\n"]
                    .concat()
                    .chars()
                    .collect::<Vec<_>>()
            })
            .collect();
        open_and_stop("exported", &format!("\n[observability]\n{lines}"));
    }
}

/// A destination that keeps the bodies it receives.
#[derive(Default)]
struct Destination(Mutex<Vec<u8>>);

impl OtlpSender for Destination {
    fn send(&self, _: String, body: Vec<u8>) -> OtlpSendFuture {
        self.0.lock().unwrap().extend(body);
        Box::pin(std::future::ready(Ok(200)))
    }
}

/// An export of metrics on `clock`, and where they go.
fn counting(clock: &Arc<ManualClock>) -> (OtlpExport, Arc<Destination>) {
    let destination = Arc::new(Destination::default());
    let export = OtlpExport::start(
        Arc::clone(clock) as Arc<dyn Clock>,
        Arc::new(SystemRandomness),
        Arc::clone(&destination) as Arc<dyn OtlpSender>,
        OtlpDestinations {
            metrics: Some("https://collector.test".to_owned()),
            ..OtlpDestinations::default()
        },
        "0.4.0",
    )
    .unwrap();
    (export, destination)
}

/// Whether `body` holds `bytes`.
fn holds(body: &[u8], bytes: &[u8]) -> bool {
    body.windows(bytes.len()).any(|window| window == bytes)
}

#[test]
fn rel_4_9_adm_6_11_a_turn_taken_or_failed_is_counted_with_its_time_and_one_not_due_is_not() {
    let clock = Arc::new(ManualClock::new(WallTime::from_unix_nanoseconds(0)));
    let body = block_on(async {
        let (export, destination) = counting(&clock);
        let metrics = export.metrics();
        counted(&*clock, &metrics, MaintenanceWork::Snapshots, async {
            Ok(false)
        })
        .await;
        counted(&*clock, &metrics, MaintenanceWork::Cleaning, async {
            clock.advance(Duration::from_millis(1_500));
            Ok(true)
        })
        .await;
        counted(&*clock, &metrics, MaintenanceWork::DayClose, async {
            Err(Failure::new(ErrorCode::STO_CORRUPT))
        })
        .await;
        export.stop().await;
        std::mem::take(&mut *destination.0.lock().unwrap())
    });
    assert!(!holds(&body, b"snapshots"));
    assert!(holds(&body, b"cleaning"));
    assert!(holds(&body, &1.5_f64.to_le_bytes()));
    assert!(holds(&body, b"day_close"));
    let class = Failure::new(ErrorCode::STO_CORRUPT).class().name();
    assert!(holds(&body, class.as_bytes()));
}

#[test]
fn adm_6_11_the_age_of_the_last_round_has_no_value_before_the_first_one() {
    let (server, _) = server(&folder("observed-gauges"), "", false);
    let sent = |complete: bool| {
        block_on(async {
            let (export, destination) = counting(&server.clock);
            if complete {
                let now = server.shared.clock.monotonic();
                server.shared.library.following.completed_at(now);
                server.clock.advance(Duration::from_secs(7));
            }
            record_gauges(server.shared, &export.metrics());
            export.stop().await;
            std::mem::take(&mut *destination.0.lock().unwrap())
        })
    };
    let before = sent(false);
    assert!(!holds(&before, b"ceyx_feeds_round_age_seconds"));
    for name in [
        "ceyx_index_entries",
        "ceyx_index_memory_bytes",
        "ceyx_servers_alive",
        "ceyx_sessions_open",
    ] {
        assert!(holds(&before, name.as_bytes()), "{name}");
    }
    let after = sent(true);
    assert!(holds(&after, b"ceyx_feeds_round_age_seconds"));
    assert!(holds(&after, &7.0_f64.to_le_bytes()));
}
