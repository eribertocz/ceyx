//! The storage users of a server for the rows STO-12.8, STO-12.11 and STO-12.13: its feed and
//! its chain written in groups (STO-5.14, STO-8.1), a sign of life every 30 seconds (STO-7.5)
//! and its follower (STO-5.3), each its own task, on one delayed store that counts every request.

use std::sync::Arc;
use std::time::Duration;

use ceyx_activity_log::chain::ChainWriter;
use ceyx_clock_and_randomness::{Period, every};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{ActivityRecordDocument, Uuid};
use ceyx_storage::feed::{FeedRecord, FeedWriter, Version};
use ceyx_storage::sequence::StepWriter;
use tokio::sync::{oneshot, watch};
use tokio::task::JoinHandle;

use crate::act::ActServer;
use crate::act_documents::ActDocuments;
use crate::delayed_store::DelayedStore;
use crate::follow::{FollowState, run_follower};
use crate::grouped::{GroupAnswer, GroupWrite, SharedLog, Waiting, queue, run_groups};
use crate::servers::{Ports, Server};

/// The time between two signs of life (STO-7.5).
const ALIVE_PERIOD: Duration = Duration::from_secs(30);

/// The Ceyx version the feed registers (STO-5.9).
const CEYX_VERSION: &str = "0.1.0";

/// The feed writer of a server, written in groups.
struct FeedGroups<'a>(FeedWriter<'a>);

impl GroupWrite for FeedGroups<'_> {
    type Record = FeedRecord;

    async fn write(&mut self, records: Vec<FeedRecord>) -> GroupAnswer {
        let report = self.0.write(records).await;
        GroupAnswer {
            written: report.written,
            failed: report.failure.is_some(),
            identity_changed: report.identity_changed,
        }
    }
}

/// The chain writer of a server, written in groups.
struct ChainGroups<'a>(ChainWriter<'a>);

impl GroupWrite for ChainGroups<'_> {
    type Record = ActivityRecordDocument;

    async fn write(&mut self, records: Vec<ActivityRecordDocument>) -> GroupAnswer {
        let report = self.0.write(records).await;
        GroupAnswer {
            written: report.written,
            failed: report.failure.is_some(),
            identity_changed: false,
        }
    }
}

/// A server with its storage users running.
pub(crate) struct FeedServer {
    /// What its acts use.
    pub(crate) act: Arc<ActServer>,
    /// What its follower shares.
    pub(crate) follow: Arc<FollowState>,
    /// The writes of its feed.
    pub(crate) feed_log: Arc<SharedLog>,
    /// The writes of its chain.
    pub(crate) chain_log: Arc<SharedLog>,
    /// Tells the sign of life and the follower to stop.
    stop: watch::Sender<bool>,
    /// The feed writer, which leaves when its queue stops.
    feed_task: JoinHandle<Result<(), Failure>>,
    /// The chain writer, the sign of life and the follower.
    other_tasks: Vec<JoinHandle<Result<(), Failure>>>,
}

/// Starts the feed writer of `store` on `waiting` (STO-5.1, STO-5.9) and answers its feed
/// identity once registered; it writes in groups into `log` until its queue stops, then leaves
/// (STO-7.8).
///
/// # Errors
///
/// The failure of the registration.
async fn start_feed(
    store: Arc<DelayedStore>,
    ports: Ports,
    mut waiting: Waiting<FeedRecord>,
    log: Arc<SharedLog>,
) -> Result<(Uuid, JoinHandle<Result<(), Failure>>), Failure> {
    let version = Version::parse(CEYX_VERSION).ok_or_else(Failure::internal)?;
    let (registered, identity) = oneshot::channel();
    let task = tokio::spawn(async move {
        let clock = &*ports.clock;
        let started = FeedWriter::start(&*store, clock, &*ports.randomness, version).await;
        let writer = match started {
            Ok(writer) => {
                // The starter waits for this answer; without it nothing is written.
                let _ = registered.send(Ok(writer.identity().clone()));
                writer
            }
            Err(failure) => {
                let _ = registered.send(Err(failure));
                return Ok(());
            }
        };
        let mut groups = FeedGroups(writer);
        run_groups(&mut groups, &mut waiting, clock, &log).await;
        groups.0.leave().await
    });
    let identity = identity.await.map_err(|_| Failure::internal())??;
    Ok((identity, task))
}

/// Starts the chain writer of `store` for the server of feed identity `own` (STO-8.1): it
/// writes in groups into `log` until its queue stops.
fn start_chain(
    store: Arc<DelayedStore>,
    ports: Ports,
    own: Uuid,
    mut waiting: Waiting<ActivityRecordDocument>,
    log: Arc<SharedLog>,
) -> JoinHandle<Result<(), Failure>> {
    tokio::spawn(async move {
        let clock = &*ports.clock;
        let steps = StepWriter {
            store: &*store,
            clock,
            randomness: &*ports.randomness,
            server: own,
        };
        let mut groups = ChainGroups(ChainWriter::new(steps));
        run_groups(&mut groups, &mut waiting, clock, &log).await;
        Ok(())
    })
}

/// Puts `alive` in waiting for the feed of `server` at once and then every 30 seconds, until
/// `stop` changes.
fn start_alive(
    server: Arc<ActServer>,
    alive: FeedRecord,
    mut stop: watch::Receiver<bool>,
) -> JoinHandle<Result<(), Failure>> {
    tokio::spawn(async move {
        let period = Period::new(ALIVE_PERIOD).ok_or_else(Failure::internal)?;
        let mut grid = every(&*server.ports.clock, period);
        loop {
            let put = server.feed.put(alive.clone());
            tokio::select! {
                biased;
                _ = stop.changed() => return Ok(()),
                _ = put => {}
            }
            tokio::select! {
                biased;
                _ = stop.changed() => return Ok(()),
                () = grid.tick() => {}
            }
        }
    })
}

/// Starts the storage users of `server` with `ports`: its feed registers before anything else
/// (STO-5.9), then its chain, its signs of life `alive` and its follower start.
///
/// # Errors
///
/// The failure of the registration.
pub(crate) async fn start_server(
    server: &Server,
    ports: &Ports,
    documents: Arc<ActDocuments>,
    alive: FeedRecord,
) -> Result<FeedServer, Failure> {
    let store = Arc::new(DelayedStore::new(
        Arc::clone(&server.store),
        Arc::clone(&ports.clock),
        Arc::clone(&ports.randomness),
    ));
    let (feed, feed_waiting) = queue();
    let (chain, chain_waiting) = queue();
    let feed_log = Arc::new(SharedLog::default());
    let chain_log = Arc::new(SharedLog::default());
    let (identity, feed_task) = start_feed(
        Arc::clone(&store),
        ports.clone(),
        feed_waiting,
        Arc::clone(&feed_log),
    )
    .await?;
    let chain_task = start_chain(
        Arc::clone(&store),
        ports.clone(),
        identity.clone(),
        chain_waiting,
        Arc::clone(&chain_log),
    );
    let act = Arc::new(ActServer {
        store: Arc::clone(&store),
        ports: ports.clone(),
        identity,
        feed,
        chain,
        documents,
    });
    Ok(start_followers(
        act, alive, feed_log, chain_log, feed_task, chain_task,
    ))
}

/// Starts the follower and the signs of life of the server of `act`, and answers the server
/// with every task.
fn start_followers(
    act: Arc<ActServer>,
    alive: FeedRecord,
    feed_log: Arc<SharedLog>,
    chain_log: Arc<SharedLog>,
    feed_task: JoinHandle<Result<(), Failure>>,
    chain_task: JoinHandle<Result<(), Failure>>,
) -> FeedServer {
    let (stop, stopped) = watch::channel(false);
    let follow = Arc::new(FollowState::new(Arc::clone(&act.ports.clock)));
    let follower = tokio::spawn(run_follower(
        Arc::clone(&act.store),
        act.ports.clone(),
        act.identity.clone(),
        Arc::clone(&follow),
        stopped.clone(),
    ));
    let alive_task = start_alive(Arc::clone(&act), alive, stopped);
    FeedServer {
        act,
        follow,
        feed_log,
        chain_log,
        stop,
        feed_task,
        other_tasks: vec![chain_task, alive_task, follower],
    }
}

impl FeedServer {
    /// Stops the storage users: the sign of life and the follower, then the chain, then the
    /// feed, which leaves (STO-7.8). Answers the codes of the failures met.
    pub(crate) async fn stop(self) -> Vec<String> {
        // The tasks that read it may have ended already.
        let _ = self.stop.send(true);
        self.act.chain.stop();
        self.act.feed.stop();
        let mut failures = Vec::new();
        for task in self.other_tasks.into_iter().chain([self.feed_task]) {
            match task.await {
                Ok(Ok(())) => {}
                Ok(Err(failure)) => failures.push(failure.code_text().to_owned()),
                Err(_) => failures.push(Failure::internal().code_text().to_owned()),
            }
        }
        failures
    }
}
