//! The measurement that closes storage, part 2: the rows STO-12.8, STO-12.11 and STO-12.13, in
//! that order, on the three servers of the run, each with its feed, its chain, its signs of life
//! and its follower (STO-12.1, STO-12.2).

use std::sync::Arc;
use std::time::Duration;

use ceyx_contracts::error::Failure;

use crate::act_documents::{ActDocuments, sign_of_life};
use crate::acts_row::measure_acts;
use crate::changes::measure_changes;
use crate::feed_server::{FeedServer, start_server};
use crate::feed_verdict::{
    ActsTally, ChangesTally, IdleServer, verdict_of_acts, verdict_of_changes, verdict_of_idle,
};
use crate::idle::measure_idle;
use crate::report::Row;
use crate::servers::{Ports, Server};

/// The sizes and durations of the rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct FeedDurations {
    /// The acts of STO-12.8.
    pub(crate) changes: usize,
    /// The length of STO-12.11.
    pub(crate) acts_length: Duration,
    /// The quiet time from the last act of STO-12.11 to the idle hour.
    pub(crate) quiet: Duration,
    /// The idle time of STO-12.13.
    pub(crate) idle: Duration,
}

impl FeedDurations {
    /// Those of the measurement: 10 000 acts, 5 minutes, 60 seconds, one hour.
    pub(crate) const fn measurement() -> Self {
        Self {
            changes: 10_000,
            acts_length: Duration::from_mins(5),
            quiet: Duration::from_mins(1),
            idle: Duration::from_hours(1),
        }
    }
}

/// The three rows failed by `failures` met before or after them.
fn failed(failures: &[String]) -> Vec<Row> {
    let changes = ChangesTally {
        act_failures: failures.to_vec(),
        ..ChangesTally::default()
    };
    let acts = ActsTally {
        act_failures: failures.to_vec(),
        ..ActsTally::default()
    };
    vec![
        verdict_of_changes(&changes),
        verdict_of_acts(&acts),
        verdict_of_idle(&[]),
    ]
}

/// Starts the storage users of every one of `servers`, one after the other.
///
/// # Errors
///
/// The first failure of a start; the servers started before are stopped.
async fn start_all(servers: &[Server], ports: &Ports) -> Result<Vec<FeedServer>, Failure> {
    let documents = Arc::new(ActDocuments::new()?);
    let alive = sign_of_life(ports)?;
    let mut started = Vec::with_capacity(servers.len());
    for server in servers {
        match start_server(server, ports, Arc::clone(&documents), alive.clone()).await {
            Ok(feed_server) => started.push(feed_server),
            Err(failure) => {
                for feed_server in started {
                    feed_server.stop().await;
                }
                return Err(failure);
            }
        }
    }
    Ok(started)
}

/// Runs STO-12.8, STO-12.11 and STO-12.13 on `servers` with `durations`, then stops every
/// storage user, and answers their verdicts. A failure of starting or stopping fails every row,
/// with what it measured.
pub(crate) async fn measure_feeds(
    servers: &[Server],
    ports: &Ports,
    durations: &FeedDurations,
) -> Vec<Row> {
    let started = match start_all(servers, ports).await {
        Ok(started) => started,
        Err(failure) => return failed(&[failure.code_text().to_owned()]),
    };
    let changes = measure_changes(&started, ports, durations.changes).await;
    let acts = measure_acts(&started, ports, durations.acts_length).await;
    let idle: Vec<IdleServer> = measure_idle(
        &started,
        &*ports.clock,
        acts.last_act,
        durations.quiet,
        durations.idle,
    )
    .await;
    let mut stopping = Vec::new();
    for server in started {
        stopping.extend(server.stop().await);
    }
    let mut rows = vec![
        verdict_of_changes(&changes),
        verdict_of_acts(&acts.tally),
        verdict_of_idle(&idle),
    ];
    if !stopping.is_empty() {
        for row in &mut rows {
            row.failures.push(format!(
                "every storage user stopped: {} failed ({})",
                stopping.len(),
                stopping.join(", ")
            ));
        }
    }
    rows
}
