//! The gauges the server reads of itself just before its metrics leave (ADM-6.11): the age of the
//! last complete round of the feeds, the index, the servers alive, the sessions and the event
//! streams open (PRF-6.14).

use ceyx_telemetry::Metrics;

use super::shared::Shared;

/// Records in `metrics` what `shared` holds now. Before the first complete round there is no age;
/// what a broken lock hides is left as it was.
pub(super) fn record_gauges(shared: &Shared, metrics: &Metrics) {
    let now = shared.clock.monotonic();
    if let Some(started) = shared.last_complete_round() {
        let age = now.duration_since(started).unwrap_or_default();
        metrics.feeds_round_age(age.as_secs_f64());
    }
    let alive = shared.alive.count(now).get();
    metrics.servers_alive(u64::from(alive));
    if let Ok(entries) = shared.library.index.entry_count() {
        metrics.index_entries(entries);
    }
    let _ = shared.library.index.report_memory(metrics);
    if let Ok(sessions) = shared.index.open_sessions() {
        metrics.sessions_open(sessions);
    }
    metrics.event_streams_open(u64::from(shared.load.event_streams_open()));
}
