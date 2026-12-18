//! The writer of the feed of one server: its registration, its records in groups and its
//! leaving, and when its next sign of life is due (STO-2.3, STO-5.1, STO-5.9, STO-5.14, STO-7.5,
//! STO-7.8).

use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, MonotonicInstant, Randomness, new_identifier};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{FeedRecordsRecord, StepBody, Uuid};

use super::body::{feed_body, read_feed_step, read_registry_step, registration_body};
use super::group::groups;
use super::record::{FeedRecord, Version, record_entry};
use crate::sequence::{
    NewStep, SequenceName, Step, StepHolding, StepRead, StepWriter, WriteOutcome, end_of, read_step,
};
use crate::store::{ObjectStore, corrupt};

/// The name of the registry (STO-2.3).
const REGISTRY: &str = "registry";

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

/// The answer of [`FeedWriter::write`] (STO-5.14).
#[derive(Debug, PartialEq, Eq)]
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
    /// one was written at least 30 seconds ago on the monotonic time of the clock.
    #[must_use]
    pub fn sign_of_life_due(&self) -> bool {
        self.last_sign.is_none_or(|written| {
            self.clock
                .monotonic()
                .duration_since(written)
                .is_some_and(|elapsed| elapsed >= SIGN_OF_LIFE_EVERY)
        })
    }

    /// Writes `records`, in the order the server made them, in steps of the feed after its
    /// last step (STO-5.14): each step a `change` holding at most 1 000 records and 1 MiB. A
    /// step another server took holds `closed`: the server takes a new identity, registers it
    /// and writes the records not yet written to its new feed (STO-5.9).
    ///
    /// The report says how many records are in a feed. A step that fails ends the call; the
    /// end of the feed is read before the next write (STO-3.9). `leaving` or `closed` among the
    /// records is [`Failure::internal`], and nothing is written.
    pub async fn write(&mut self, records: Vec<FeedRecord>) -> FeedReport {
        let mut report = FeedReport {
            written: 0,
            identity_changed: false,
            failure: None,
        };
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
    /// written to the feed after it. A feed another server closed is left as it is.
    ///
    /// # Errors
    ///
    /// `CYX_STO_CORRUPT` when the step taken holds anything but `closed`, or a step read is
    /// damaged; otherwise the failure of the store.
    pub async fn leave(mut self) -> Result<(), Failure> {
        let leaving = record_entry(&FeedRecord::Leaving).ok_or_else(Failure::internal)?;
        let body = feed_body(&[leaving])?;
        let last = self.prepare().await?;
        match self.send(&self.feed, last.as_ref(), body).await? {
            WriteOutcome::Written(_) => Ok(()),
            WriteOutcome::Taken(step) => closed(&step),
        }
    }

    /// Writes `groups` in order, one step each, counting the records written in `report`.
    async fn write_groups(
        &mut self,
        groups: Vec<Vec<FeedRecordsRecord>>,
        report: &mut FeedReport,
    ) -> Result<(), Failure> {
        for group in groups {
            let body = feed_body(&group)?;
            loop {
                let last = self.prepare().await?;
                let sent = self.send(&self.feed, last.as_ref(), body.clone()).await;
                match sent {
                    Ok(WriteOutcome::Written(step)) => {
                        self.position = Position::Known(Some(step));
                        break;
                    }
                    Ok(WriteOutcome::Taken(step)) => {
                        self.position = Position::Unknown;
                        closed(&step)?;
                        (self.identity, self.feed) = new_feed(self.clock, self.randomness)?;
                        self.position = Position::Unregistered;
                        report.identity_changed = true;
                    }
                    Err(failure) => {
                        self.position = Position::Unknown;
                        return Err(failure);
                    }
                }
            }
            report.written += group.len();
        }
        Ok(())
    }

    /// The last step of the feed, read when not known, after registering the identity when it
    /// is not registered.
    async fn prepare(&mut self) -> Result<Option<Step>, Failure> {
        match &self.position {
            Position::Known(last) => return Ok(last.clone()),
            Position::Unregistered => self.register().await?,
            Position::Unknown => {
                self.position = Position::Known(end_of(self.store, &self.feed).await?);
            }
        }
        match &self.position {
            Position::Known(last) => Ok(last.clone()),
            Position::Unregistered | Position::Unknown => Err(Failure::internal()),
        }
    }

    /// Registers the feed identity (STO-5.9): one `change` after the last step of the registry,
    /// and again after the steps that follow a step another server took.
    async fn register(&mut self) -> Result<(), Failure> {
        let registry = SequenceName::new(REGISTRY)?;
        let mut last = end_of(self.store, &registry).await?;
        if let Some(step) = &last {
            read_registry_step(step)?;
        }
        loop {
            let body = registration_body(&self.identity, &self.version)?;
            match self.send(&registry, last.as_ref(), body).await? {
                WriteOutcome::Written(_) => {
                    self.position = Position::Known(None);
                    return Ok(());
                }
                WriteOutcome::Taken(step) => {
                    read_registry_step(&step)?;
                    last = Some(self.registry_end(step).await?);
                }
            }
        }
    }

    /// The last step of the registry after `known`, each step read as a registration.
    async fn registry_end(&self, known: Step) -> Result<Step, Failure> {
        let mut last = known;
        while let Some(next) = last.number().next() {
            match read_step(self.store, last.sequence(), next).await? {
                StepRead::Found(step) => {
                    read_registry_step(&step)?;
                    last = step;
                }
                StepRead::Absent => break,
            }
        }
        Ok(last)
    }

    /// Writes a `change` holding `body` in `sequence` after `last`, with the feed identity.
    async fn send(
        &self,
        sequence: &SequenceName,
        last: Option<&Step>,
        body: StepBody,
    ) -> Result<WriteOutcome, Failure> {
        let writer = StepWriter {
            store: self.store,
            clock: self.clock,
            randomness: self.randomness,
            server: self.identity.clone(),
        };
        let step = NewStep {
            holding: StepHolding::Change(body),
            record_id: None,
            claim: None,
        };
        writer.write(sequence, last, step).await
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
