//! The chain writer of one server: writing the waiting records, closing, and a chain closed by
//! the day-close work (STO-8.1, STO-8.3, STO-8.6, CON-15.4, CON-15.11).

use std::collections::VecDeque;

use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{ActivityRecordAct, ActivityRecordDocument, Identity, Uuid};
use ceyx_storage::sequence::{NewStep, Step, StepHolding, StepWriter, WriteOutcome};

use super::end::{Chain, ChainEnd, DayChain, Found, read_end};
use super::failures::{act_unavailable, corrupt, is_corrupt, unwritten};
use super::group::{Group, MOST_RECORDS, Waiting, next_group, read_group};
use super::records::{Closer, Day, chain_closed, chain_opened, check_given};

/// What a write did (CON-15.4): the first `written` records given are in the chain, so their
/// acts may go on; the others are not, and their acts answer `CYX_ACT_UNAVAILABLE`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WriteReport {
    /// How many of the records given, from the first, are in the chain.
    pub written: usize,
    /// Why the others are not, or `None` when every record is written.
    pub failure: Option<Failure>,
}

/// How sending a step of the chain ended.
enum Sent {
    /// The step is in the chain.
    Written,
    /// The day-close work had closed the chain first (STO-8.3): nothing more is written to it.
    ClosedFirst,
    /// A step this writer sent before, whose answer it never knew, arrived first: the end is
    /// read again, and the step is sent after it (STO-3.17).
    EarlierFirst,
}

/// The writer of the chains of one server (STO-8.1): the only writer of its chains, one per
/// UTC day, `activity/<day>/<server>` (STO-2.3). It starts with no chain and no previous chain.
///
/// The day of a write is the UTC day of the clock, or the day of the latest chain of this
/// writer when the clock reads an earlier day, so that a chain is never written after the
/// chain of a later day.
pub struct ChainWriter<'a> {
    /// The writer of the steps, with the store, the ports and the feed identity.
    steps: StepWriter<'a>,
    /// The chain of the latest day.
    chain: Chain,
    /// The day of the latest chain this writer opened.
    latest_day: Option<Day>,
    /// The identity of the last record of the previous chain, for the next `chain_opened`
    /// (CON-15.11).
    previous_chain_end: Option<Identity>,
}

impl<'a> ChainWriter<'a> {
    /// The writer of the server of `steps`, with no chain and no previous chain.
    #[must_use]
    pub fn new(steps: StepWriter<'a>) -> Self {
        Self {
            steps,
            chain: Chain::Absent,
            latest_day: None,
            previous_chain_end: None,
        }
    }

    /// Writes `records`, given in the order of their acts and without `previous`, after the
    /// last record of the chain of the day (STO-8.1, STO-8.6): in steps of at most 1 000
    /// records and 1 MiB, each a `change` holding one `ceyx.activity_group`, the first record
    /// of a new chain `chain_opened` (CON-15.11). A chain of an earlier day is closed first.
    ///
    /// The report says how many records are written: a step that fails ends the call with
    /// `CYX_ACT_UNAVAILABLE`, and the end of the chain is read again before the next write; a
    /// chain closed by the day-close work writes nothing more, also `CYX_ACT_UNAVAILABLE`
    /// (STO-8.3, CON-15.4). While the server is read-only, the step fails with
    /// `CYX_STO_READ_ONLY` (ADM-6.6). A step of the chain that is damaged is `CYX_STO_CORRUPT`. A record
    /// with `previous`, of a record act of a chain or of the digests, or too large for a group
    /// alone is [`Failure::internal`], a defect of the caller, and nothing is written.
    ///
    /// A call dropped before it ends leaves the chain right for the next one (STO-3.17); its
    /// records are the caller's, who may give them again to `write_next`.
    pub async fn write(&mut self, records: Vec<ActivityRecordDocument>) -> WriteReport {
        let mut report = WriteReport {
            written: 0,
            failure: check_given(&records).err(),
        };
        let records: Vec<&ActivityRecordDocument> = records.iter().collect();
        while report.failure.is_none() && report.written < records.len() {
            let waiting = records.get(report.written..).unwrap_or_default();
            match self.write_next(waiting).await {
                Ok(written) => report.written += written,
                Err(failure) => report.failure = Some(failure),
            }
        }
        report
    }

    /// Writes the first of `records`, each checked with `check_given`, as [`Self::write`] does,
    /// in one step, and answers how many of them are in the chain now: 0 when only the opening
    /// of the chain fitted in the step.
    ///
    /// When a call before was dropped, or failed, with its step in doubt (STO-3.17), the end of
    /// the chain is read first, and the first of `records` found there are answered at once: so
    /// a caller that gives again the records whose answer it does not know, in the same order,
    /// loses none and writes none twice.
    ///
    /// # Errors
    ///
    /// Those of the report of [`Self::write`]: none of `records` is known to be in the chain.
    pub(crate) async fn write_next(
        &mut self,
        records: &[&ActivityRecordDocument],
    ) -> Result<usize, Failure> {
        loop {
            let day = self.day_of_write()?;
            let found = self.settle().await?;
            let is_found = |record: &&&ActivityRecordDocument| found.contains(&record.record_id);
            let written = records.iter().take_while(is_found).count();
            if written > 0 {
                return Ok(written);
            }
            match self.close_before(&day).await? {
                Sent::Written => {}
                Sent::ClosedFirst => return Err(act_unavailable()),
                Sent::EarlierFirst => continue,
            }
            let opened = self.opened(day)?;
            let Some(group) = self.group_of(opened, records)? else {
                return Ok(0);
            };
            let given = group.given;
            match self.send(group).await? {
                Sent::Written => return Ok(given),
                Sent::ClosedFirst => return Err(act_unavailable()),
                Sent::EarlierFirst => {}
            }
        }
    }

    /// Closes the open chain (STO-8.3, CON-15.11): one step holding `chain_closed`, naming the
    /// last record of the chain, with `count` the records before it. Without an open chain,
    /// nothing is written. The caller closes when the server stops (ADM-8.6).
    ///
    /// # Errors
    ///
    /// `CYX_ACT_UNAVAILABLE` when the step fails, `CYX_STO_READ_ONLY` while the server is
    /// read-only; the end of the chain is read again before the next write. `CYX_STO_CORRUPT` when a step of the chain is damaged.
    pub async fn close(&mut self) -> Result<(), Failure> {
        loop {
            self.settle().await?;
            if !matches!(self.close_open().await?, Sent::EarlierFirst) {
                return Ok(());
            }
        }
    }

    /// Makes the chain of `day` the open one when it is not, and answers its `chain_opened`,
    /// waiting to be its first record, unless it has a step (CON-15.11).
    ///
    /// # Errors
    ///
    /// `CYX_ACT_UNAVAILABLE` when the chain of `day` is closed (STO-8.3).
    fn opened(&mut self, day: Day) -> Result<Option<Waiting>, Failure> {
        match &self.chain {
            Chain::Open(chain) if chain.end.is_some() => return Ok(None),
            Chain::Closed if self.latest_day.as_ref() == Some(&day) => {
                return Err(act_unavailable());
            }
            Chain::Open(_) | Chain::Closed | Chain::Absent => {}
        }
        let sequence = day.chain_of(&self.steps.server)?;
        let record = chain_opened(&self.steps, &sequence, self.previous_chain_end.clone())?;
        self.latest_day = Some(day.clone());
        self.chain = Chain::Open(DayChain {
            day,
            sequence,
            end: None,
            in_doubt: false,
        });
        Ok(Some(Waiting {
            record,
            given: false,
        }))
    }

    /// The day of a write: the UTC day of the clock, never before the latest chain.
    fn day_of_write(&self) -> Result<Day, Failure> {
        let day = Day::of(self.steps.clock)?;
        Ok(match &self.latest_day {
            Some(latest) if *latest > day => latest.clone(),
            _ => day,
        })
    }

    /// The group of the next step of the open chain: `first`, then the first of `records`.
    fn group_of(
        &self,
        first: Option<Waiting>,
        records: &[&ActivityRecordDocument],
    ) -> Result<Option<Group>, Failure> {
        let given = records.iter().take(MOST_RECORDS).map(|record| Waiting {
            record: (*record).clone(),
            given: true,
        });
        let mut waiting: VecDeque<Waiting> = first.into_iter().chain(given).collect();
        let previous = match &self.chain {
            Chain::Open(chain) => chain.end.as_ref().map(|end| end.last.clone()),
            Chain::Absent | Chain::Closed => None,
        };
        next_group(&mut waiting, previous)
    }

    /// Sends `group` as the next step of the open chain. From before it is sent until its
    /// answer is known the chain is in doubt, so that a call dropped meanwhile, for whatever
    /// reason, is followed by a read of the end (STO-3.17, STO-3.9).
    async fn send(&mut self, group: Group) -> Result<Sent, Failure> {
        let Chain::Open(chain) = &mut self.chain else {
            return Err(Failure::internal());
        };
        let step = NewStep {
            holding: StepHolding::Change(group.body),
            record_id: None,
            claim: None,
        };
        chain.in_doubt = true;
        let after = chain.end.as_ref().map(|end| &end.step);
        match self.steps.write(&chain.sequence, after, step).await {
            Ok(WriteOutcome::Written(step)) => {
                let count = chain.end.as_ref().map_or(0, |end| end.count) + group.records;
                chain.end = Some(ChainEnd {
                    step,
                    last: group.last,
                    count,
                });
                chain.in_doubt = false;
                Ok(Sent::Written)
            }
            Ok(WriteOutcome::Taken(step)) => self.taken(&step),
            Err(failure) => Err(unwritten(failure)),
        }
    }

    /// Takes in `step`, found in the chain where a step of this writer was to go: a group ending
    /// with `chain_closed` closes the chain, whose closing record the next `chain_opened` names
    /// (STO-8.3); another group of this server is a step this writer sent before, whose answer
    /// it never knew, and the chain stays in doubt.
    ///
    /// # Errors
    ///
    /// `CYX_STO_CORRUPT` for any other step (CON-41.1): only this server and the day-close
    /// work write the chain. Its end is read again before the next write.
    fn taken(&mut self, step: &Step) -> Result<Sent, Failure> {
        let group = read_group(step).map_err(|_| corrupt())?;
        if group.last_act == ActivityRecordAct::ChainClosed {
            self.previous_chain_end = Some(group.last);
            self.chain = Chain::Closed;
            return Ok(Sent::ClosedFirst);
        }
        if step.document().server == self.steps.server {
            return Ok(Sent::EarlierFirst);
        }
        Err(corrupt())
    }

    /// Reads the end of a chain in doubt (STO-3.5), so that no step is written after a step this
    /// writer did not see, and answers the identifiers of the records found after the end it
    /// knew, in their order. The chain stays in doubt until its end is read.
    ///
    /// # Errors
    ///
    /// `CYX_STO_CORRUPT` when a step is damaged; `CYX_ACT_UNAVAILABLE` for any other failure.
    async fn settle(&mut self) -> Result<Vec<Uuid>, Failure> {
        let chain = match &mut self.chain {
            Chain::Open(chain) if chain.in_doubt => chain,
            Chain::Open(_) | Chain::Absent | Chain::Closed => return Ok(Vec::new()),
        };
        let read = read_end(self.steps.store, chain).await.map_err(|failure| {
            if is_corrupt(&failure) {
                failure
            } else {
                act_unavailable()
            }
        })?;
        match read.found {
            Found::Open(Some(end)) => {
                chain.end = Some(end);
                chain.in_doubt = false;
            }
            Found::Open(None) => self.chain = Chain::Absent,
            Found::Closed(identity) => {
                self.previous_chain_end = Some(identity);
                self.chain = Chain::Closed;
            }
        }
        Ok(read.record_ids)
    }

    /// Closes the open chain when it is of a day before `day` (STO-8.3): [`Sent::Written`] when
    /// no chain of an earlier day is open any more.
    ///
    /// # Errors
    ///
    /// The failure of the close.
    async fn close_before(&mut self, day: &Day) -> Result<Sent, Failure> {
        match &self.chain {
            Chain::Open(open) if open.day < *day => self.close_open().await,
            Chain::Open(_) | Chain::Absent | Chain::Closed => Ok(Sent::Written),
        }
    }

    /// Writes `chain_closed` after the end of the open chain, when there is one (CON-15.11).
    async fn close_open(&mut self) -> Result<Sent, Failure> {
        let (sequence, last, count) = match &self.chain {
            Chain::Open(chain) => match &chain.end {
                Some(end) => (&chain.sequence, end.last.clone(), end.count),
                None => return Ok(Sent::Written),
            },
            Chain::Absent | Chain::Closed => return Ok(Sent::Written),
        };
        let closing = Waiting {
            record: chain_closed(&self.steps, sequence, last, count, Closer::Own)?,
            given: false,
        };
        let group = self
            .group_of(Some(closing), &[])?
            .ok_or_else(Failure::internal)?;
        let last = group.last.clone();
        let sent = self.send(group).await?;
        if matches!(sent, Sent::Written) {
            self.previous_chain_end = Some(last);
            self.chain = Chain::Closed;
        }
        Ok(sent)
    }
}
