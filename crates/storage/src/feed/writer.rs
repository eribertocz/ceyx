//! The writer of the feed of one server: its registration, its records in groups and its
//! leaving, and when its next sign of life is due (STO-2.3, STO-5.1, STO-5.9, STO-5.14, STO-7.5,
//! STO-7.8).

use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, MonotonicInstant, Randomness, new_identifier};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{FeedRecordsRecord, StepBody, Uuid};

use super::body::{feed_body, read_feed_step};
use super::group::groups;
use super::record::{FeedRecord, Version, record_entry};
use super::registration::{change, register};
use super::unwritten::Unwritten;
use crate::sequence::{SequenceName, Step, StepNumber, StepWriter, WriteOutcome, end_of};
use crate::store::{ObjectStore, corrupt};

/// The prefix of the name of a feed, before its feed identity (STO-2.3).
const FEED_PREFIX: &str = "feeds/";

/// How long after the last sign of life written the next one is due (STO-7.5).
const SIGN_OF_LIFE_EVERY: Duration = Duration::from_secs(30);

/// What the writer knows of the end of its feed.
enum Position {
    /// The feed identity is not registered yet: its feed has no step (STO-5.9).
    Unregistered,
    /// The last step of the feed, `None` before its first.
    Known(Option<Step>),
    /// A write failed: the end must be read before the next write (STO-3.9).
    Unknown,
}

/// A step that was not written, or whose answer was not known.
struct Unsent {
    /// The number the step was sent with, `None` when it was not sent.
    sent: Option<StepNumber>,
    /// Why.
    failure: Failure,
}

impl From<Failure> for Unsent {
    /// A step not sent because of `failure`.
    fn from(failure: Failure) -> Self {
        Self {
            sent: None,
            failure,
        }
    }
}

/// The answer of [`FeedWriter::write`] (STO-5.14).
#[derive(Debug, Default, PartialEq, Eq)]
pub struct FeedReport {
    /// How many of the records, the first ones, are in a feed.
    pub written: usize,
    /// Whether the feed was found closed and the server took a new feed identity (STO-5.9).
    pub identity_changed: bool,
    /// The failure that ended the call, when one did: the records after `written` were not
    /// written.
    pub failure: Option<Failure>,
}

/// The writer of the feed of one server (STO-5.1): the only writer of its feed.
pub struct FeedWriter<'a> {
    /// The store.
    store: &'a dyn ObjectStore,
    /// The clock port.
    clock: &'a dyn Clock,
    /// The randomness port.
    randomness: &'a dyn Randomness,
    /// The Ceyx version of the server.
    version: Version,
    /// The feed identity (STO-5.1).
    identity: Uuid,
    /// The feed, `feeds/<identity>` (STO-2.3).
    feed: SequenceName,
    /// What the writer knows of the end of the feed.
    position: Position,
    /// The records of the writes that failed (STO-5.9).
    unwritten: Unwritten,
    /// The monotonic instant the last sign of life was written at, `None` before the first.
    last_sign: Option<MonotonicInstant>,
}

impl<'a> FeedWriter<'a> {
    /// Starts the feed of a server of Ceyx `version` (STO-5.1, STO-5.9): takes a new feed
    /// identity from the ports and registers it in the registry, after its last step; when
    /// another server took that step, after the steps that follow it. Nothing is written to the
    /// feed. The server serves only after this answered.
    ///
    /// # Errors
    ///
    /// `CYX_STO_CORRUPT` when a step of the registry read is damaged or not a registration
    /// (CON-40.1); [`Failure::internal`] when the ports give no identifier; otherwise the
    /// failure of the store.
    pub async fn start(
        store: &'a dyn ObjectStore,
        clock: &'a dyn Clock,
        randomness: &'a dyn Randomness,
        version: Version,
    ) -> Result<Self, Failure> {
        let identity = new_identity(clock, randomness)?;
        Self::start_as(store, clock, randomness, version, identity).await
    }

    /// Starts the feed of a server of Ceyx `version` as [`FeedWriter::start`] does, with
    /// `identity`, the feed identity the server drew before from the same ports (STO-5.1,
    /// ADM-7.13): the steps written before with it are its steps.
    ///
    /// # Errors
    ///
    /// The errors of [`FeedWriter::start`].
    pub async fn start_as(
        store: &'a dyn ObjectStore,
        clock: &'a dyn Clock,
        randomness: &'a dyn Randomness,
        version: Version,
        identity: Uuid,
    ) -> Result<Self, Failure> {
        let feed = feed_of(&identity)?;
        let mut writer = Self {
            store,
            clock,
            randomness,
            version,
            identity,
            feed,
            position: Position::Unregistered,
            unwritten: Unwritten::default(),
            last_sign: None,
        };
        writer.register().await?;
        Ok(writer)
    }

    /// The feed identity (STO-5.1).
    #[must_use]
    pub const fn identity(&self) -> &Uuid {
        &self.identity
    }

    /// Whether a sign of life is due (STO-7.5): none was written since the start, or the last
    /// one was written at least 30 seconds ago on the monotonic time of the clock. It is due as
    /// well while the records of a write that failed wait for the next one, so that no other
    /// server misses them for longer than a round (STO-5.10).
    #[must_use]
    pub fn sign_of_life_due(&self) -> bool {
        !self.unwritten.is_empty()
            || self.last_sign.is_none_or(|written| {
                self.clock
                    .monotonic()
                    .duration_since(written)
                    .is_some_and(|elapsed| elapsed >= SIGN_OF_LIFE_EVERY)
            })
    }

    /// Writes `records`, in the order the server made them, in steps of the feed after its
    /// last step (STO-5.14): each step a `change` holding at most 1 000 records and 1 MiB. The
    /// records of the writes that failed, but for signs of life, go before them, unless their
    /// step is found in the feed. When another server closed the feed, found in a step taken or
    /// at the end read after a write that failed, the server takes a new identity, registers it
    /// and writes to its new feed (STO-5.9): no step follows `closed`.
    ///
    /// The report says how many of `records` are in a feed. A step that fails ends the call; the
    /// end of the feed is read before the next write (STO-3.9). `leaving` or `closed` among the
    /// records is [`Failure::internal`], and nothing is written.
    pub async fn write(&mut self, records: Vec<FeedRecord>) -> FeedReport {
        let mut report = FeedReport::default();
        if records.iter().any(FeedRecord::ends_the_feed) {
            report.failure = Some(Failure::internal());
            return report;
        }
        let outcome = match groups(&records) {
            Ok(groups) => self.write_groups(groups, &mut report).await,
            Err(failure) => Err(failure),
        };
        report.failure = outcome.err();
        if records
            .iter()
            .take(report.written)
            .any(|record| matches!(record, FeedRecord::Alive { .. }))
        {
            self.last_sign = Some(self.clock.monotonic());
        }
        report
    }

    /// Writes `leaving` as the last record of the feed, alone in its step (STO-7.8); nothing is
    /// written to the feed after it. The records of the writes that failed go before it. A feed
    /// another server closed is left as it is.
    ///
    /// # Errors
    ///
    /// `CYX_STO_CORRUPT` when the step taken holds anything but `closed`, or a step read is
    /// damaged; otherwise the failure of the store.
    pub async fn leave(mut self) -> Result<(), Failure> {
        let leaving = record_entry(&FeedRecord::Leaving).ok_or_else(Failure::internal)?;
        let body = feed_body(&[leaving])?;
        if self.find_end().await? {
            return Ok(());
        }
        let mut report = FeedReport::default();
        self.write_kept(&mut report)
            .await
            .map_err(|unsent| unsent.failure)?;
        let last = self.known_end()?;
        match self.send(last.as_ref(), body).await? {
            WriteOutcome::Written(_) => Ok(()),
            WriteOutcome::Taken(step) => closed(&step),
        }
    }

    /// Writes `groups` in order, one step each, after the records kept, counting
    /// the records of `groups` written in `report`. The groups not written are kept.
    async fn write_groups(
        &mut self,
        groups: Vec<Vec<FeedRecordsRecord>>,
        report: &mut FeedReport,
    ) -> Result<(), Failure> {
        let mut groups = groups.into_iter();
        while let Some(group) = groups.next() {
            if let Err(unsent) = self.write_group(&group, report).await {
                self.unwritten.keep(group, unsent.sent);
                for group in groups {
                    self.unwritten.keep(group, None);
                }
                return Err(unsent.failure);
            }
            report.written += group.len();
        }
        Ok(())
    }

    /// Writes the records kept, then `group`, each in a step of its own.
    async fn write_group(
        &mut self,
        group: &[FeedRecordsRecord],
        report: &mut FeedReport,
    ) -> Result<(), Unsent> {
        self.prepare(report).await?;
        self.write_kept(report).await?;
        self.write_step(group, report).await
    }

    /// Writes the records of the writes that failed, in order (STO-5.9).
    async fn write_kept(&mut self, report: &mut FeedReport) -> Result<(), Unsent> {
        while let Some(kept) = self.unwritten.first() {
            if let Err(unsent) = self.write_step(&kept, report).await {
                self.unwritten.first_failed(unsent.sent);
                return Err(unsent.failure.into());
            }
            self.unwritten.first_written();
        }
        Ok(())
    }

    /// Writes `records` as the next step of the feed, or of the new feed when another server
    /// closed this one (STO-5.9).
    async fn write_step(
        &mut self,
        records: &[FeedRecordsRecord],
        report: &mut FeedReport,
    ) -> Result<(), Unsent> {
        let body = feed_body(records)?;
        loop {
            self.prepare(report).await?;
            let last = self.known_end()?;
            match self.send(last.as_ref(), body.clone()).await {
                Ok(WriteOutcome::Written(step)) => {
                    self.position = Position::Known(Some(step));
                    return Ok(());
                }
                Ok(WriteOutcome::Taken(step)) => {
                    self.position = Position::Unknown;
                    closed(&step)?;
                    self.take_new_identity(report)?;
                }
                Err(failure) => {
                    self.position = Position::Unknown;
                    let sent = last.map_or(Some(StepNumber::FIRST), |last| last.number().next());
                    return Err(Unsent { sent, failure });
                }
            }
        }
    }

    /// Makes the end of a feed that did not end known: the end is read when it is not, a feed
    /// found ended is left for a new identity, and an identity not registered is (STO-5.9).
    async fn prepare(&mut self, report: &mut FeedReport) -> Result<(), Failure> {
        if self.find_end().await? {
            self.take_new_identity(report)?;
            self.register().await?;
        }
        Ok(())
    }

    /// Reads the end of the feed when it is not known, after registering the identity when it
    /// is not registered, and settles the records kept. Whether the feed ended: its end holds
    /// `closed` or `leaving`, and no step may follow it (STO-5.9).
    async fn find_end(&mut self) -> Result<bool, Failure> {
        match &self.position {
            Position::Known(_) => {}
            Position::Unregistered => self.register().await?,
            Position::Unknown => {
                let last = end_of(self.store, &self.feed).await?;
                let ended = match &last {
                    Some(step) => read_feed_step(step)?.iter().any(FeedRecord::ends_the_feed),
                    None => false,
                };
                self.unwritten.settle(self.store, &self.feed).await?;
                if ended {
                    return Ok(true);
                }
                self.position = Position::Known(last);
            }
        }
        Ok(false)
    }

    /// The last step of the feed, known, `None` before its first.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when it is not known: a defect of this writer.
    fn known_end(&self) -> Result<Option<Step>, Failure> {
        match &self.position {
            Position::Known(last) => Ok(last.clone()),
            Position::Unregistered | Position::Unknown => Err(Failure::internal()),
        }
    }

    /// Leaves the feed, closed by another server, for a new feed identity, to be registered
    /// before the next step (STO-5.9). The new feed has no sign of life yet (STO-7.5).
    fn take_new_identity(&mut self, report: &mut FeedReport) -> Result<(), Failure> {
        (self.identity, self.feed) = new_feed(self.clock, self.randomness)?;
        self.position = Position::Unregistered;
        self.last_sign = None;
        report.identity_changed = true;
        Ok(())
    }

    /// Registers the feed identity, whose feed has no step then (STO-5.9).
    async fn register(&mut self) -> Result<(), Failure> {
        register(&self.steps(), &self.version).await?;
        self.position = Position::Known(None);
        Ok(())
    }

    /// Writes a `change` holding `body` in the feed after `last`.
    async fn send(&self, last: Option<&Step>, body: StepBody) -> Result<WriteOutcome, Failure> {
        self.steps().write(&self.feed, last, change(body)).await
    }

    /// The writer of the steps of the server, with the feed identity.
    fn steps(&self) -> StepWriter<'_> {
        StepWriter {
            store: self.store,
            clock: self.clock,
            randomness: self.randomness,
            server: self.identity.clone(),
        }
    }
}

/// A new feed identity from the ports, and the name of its feed (STO-5.1, STO-2.3).
fn new_feed(
    clock: &dyn Clock,
    randomness: &dyn Randomness,
) -> Result<(Uuid, SequenceName), Failure> {
    let identity = new_identity(clock, randomness)?;
    let feed = feed_of(&identity)?;
    Ok((identity, feed))
}

/// A new feed identity from the ports (STO-5.1).
fn new_identity(clock: &dyn Clock, randomness: &dyn Randomness) -> Result<Uuid, Failure> {
    let identifier = new_identifier(clock, randomness)?;
    Uuid::parse(&identifier.hyphenated().to_string()).ok_or_else(Failure::internal)
}

/// The feed of the feed identity `identity`, `feeds/<identity>` (STO-2.3).
fn feed_of(identity: &Uuid) -> Result<SequenceName, Failure> {
    SequenceName::new(&format!("{FEED_PREFIX}{}", identity.as_str()))
}

/// Success when `step`, a step of this server's feed another server took, closes it: exactly
/// one record `closed` (STO-5.9).
///
/// # Errors
///
/// `CYX_STO_CORRUPT` otherwise: only this server, or one that closes the feed, writes it.
fn closed(step: &Step) -> Result<(), Failure> {
    if read_feed_step(step)? == [FeedRecord::Closed] {
        Ok(())
    } else {
        Err(corrupt())
    }
}
