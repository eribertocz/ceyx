//! The chain writer of one server: writing the waiting records, closing, and a chain closed by
//! the day-close work (STO-8.1, STO-8.3, STO-8.6, CON-15.4, CON-15.11).

use std::collections::VecDeque;

use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{ActivityRecordAct, ActivityRecordDocument, Identity};
use ceyx_storage::sequence::{NewStep, Step, StepHolding, StepWriter, WriteOutcome};

use super::end::{Chain, ChainEnd, DayChain, Found, read_end};
use super::failures::{act_unavailable, corrupt, is_corrupt, unwritten};
use super::group::{Group, Waiting, next_group, read_group};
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

/// A write that stopped: the records written before, and why.
struct Stopped {
    /// The records given that are in the chain.
    written: usize,
    /// Why the write stopped.
    failure: Failure,
}

impl Stopped {
    /// A write that stopped before writing a record.
    const fn at_start(failure: Failure) -> Self {
        Self {
            written: 0,
            failure,
        }
    }
}

/// How closing the open chain ended.
enum Closing {
    /// No chain was open.
    Nothing,
    /// This writer wrote `chain_closed`.
    ByThisWriter,
    /// The day-close work had closed the chain first (STO-8.3).
    ByDayClose,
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
    pub async fn write(&mut self, records: Vec<ActivityRecordDocument>) -> WriteReport {
        match self.write_all(records).await {
            Ok(written) => WriteReport {
                written,
                failure: None,
            },
            Err(stopped) => WriteReport {
                written: stopped.written,
                failure: Some(stopped.failure),
            },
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
        self.settle().await?;
        self.close_open().await.map(|_| ())
    }

    /// Writes `records`, or says where it stopped.
    async fn write_all(&mut self, records: Vec<ActivityRecordDocument>) -> Result<usize, Stopped> {
        check_given(&records).map_err(Stopped::at_start)?;
        if records.is_empty() {
            return Ok(0);
        }
        let day = self.day_of_write().map_err(Stopped::at_start)?;
        self.settle().await.map_err(Stopped::at_start)?;
        self.close_before(&day).await.map_err(Stopped::at_start)?;
        let mut waiting: VecDeque<Waiting> = records
            .into_iter()
            .map(|record| Waiting {
                record,
                given: true,
            })
            .collect();
        let chain = match std::mem::take(&mut self.chain) {
            Chain::Open(open) => open,
            Chain::Closed if self.latest_day.as_ref() == Some(&day) => {
                self.chain = Chain::Closed;
                return Err(Stopped::at_start(act_unavailable()));
            }
            Chain::Unsure(chain) => {
                self.chain = Chain::Unsure(chain);
                return Err(Stopped::at_start(Failure::internal()));
            }
            other @ (Chain::Absent | Chain::Closed) => match self.open(day) {
                Ok((opened, chain)) => {
                    waiting.push_front(opened);
                    chain
                }
                Err(failure) => {
                    self.chain = other;
                    return Err(Stopped::at_start(failure));
                }
            },
        };
        self.append(chain, waiting).await
    }

    /// The new chain of `day`, with its `chain_opened` (CON-15.11).
    fn open(&mut self, day: Day) -> Result<(Waiting, DayChain), Failure> {
        let sequence = day.chain_of(&self.steps.server)?;
        let record = chain_opened(&self.steps, &sequence, self.previous_chain_end.clone())?;
        self.latest_day = Some(day.clone());
        let chain = DayChain {
            day,
            sequence,
            end: None,
        };
        Ok((
            Waiting {
                record,
                given: false,
            },
            chain,
        ))
    }

    /// The day of a write: the UTC day of the clock, never before the latest chain.
    fn day_of_write(&self) -> Result<Day, Failure> {
        let day = Day::of(self.steps.clock)?;
        Ok(match &self.latest_day {
            Some(latest) if *latest > day => latest.clone(),
            _ => day,
        })
    }

    /// Writes `waiting` into `chain`, step after step, until nothing waits or a step fails.
    async fn append(
        &mut self,
        mut chain: DayChain,
        mut waiting: VecDeque<Waiting>,
    ) -> Result<usize, Stopped> {
        let mut written = 0;
        loop {
            let previous = chain.end.as_ref().map(|end| end.last.clone());
            let group = match next_group(&mut waiting, previous) {
                Ok(Some(group)) => group,
                Ok(None) => break,
                Err(failure) => {
                    self.chain = keep(chain);
                    return Err(Stopped { written, failure });
                }
            };
            let given = group.given;
            match self.write_group(chain, group).await {
                Ok(next) => {
                    chain = next;
                    written += given;
                }
                Err(failure) => return Err(Stopped { written, failure }),
            }
        }
        self.chain = keep(chain);
        Ok(written)
    }

    /// Writes `group` as the next step of `chain`, and answers the chain with its new end. On
    /// a failure, the state of the chain is set.
    async fn write_group(&mut self, chain: DayChain, group: Group) -> Result<DayChain, Failure> {
        let step = NewStep {
            holding: StepHolding::Change(group.body),
            record_id: None,
            claim: None,
        };
        let after = chain.end.as_ref().map(|end| &end.step);
        match self.steps.write(&chain.sequence, after, step).await {
            Ok(WriteOutcome::Written(step)) => {
                let count = chain.end.as_ref().map_or(0, |end| end.count) + group.records;
                let end = ChainEnd {
                    step,
                    last: group.last,
                    count,
                };
                Ok(DayChain {
                    end: Some(end),
                    ..chain
                })
            }
            Ok(WriteOutcome::Taken(step)) => Err(self
                .taken(chain, &step)
                .err()
                .unwrap_or_else(act_unavailable)),
            Err(failure) => {
                self.chain = Chain::Unsure(chain);
                Err(unwritten(failure))
            }
        }
    }

    /// Takes in `step`, which another writer created in `chain` (STO-8.3): a group ending with
    /// `chain_closed` closes the chain, whose closing record the next `chain_opened` names.
    ///
    /// # Errors
    ///
    /// `CYX_STO_CORRUPT` for any other step (CON-41.1): only this server and the day-close
    /// work write the chain. Its end is read again before the next write.
    fn taken(&mut self, chain: DayChain, step: &Step) -> Result<(), Failure> {
        match read_group(step) {
            Ok(group) if group.last_act == ActivityRecordAct::ChainClosed => {
                self.previous_chain_end = Some(group.last);
                self.chain = Chain::Closed;
                Ok(())
            }
            _ => {
                self.chain = Chain::Unsure(chain);
                Err(corrupt())
            }
        }
    }

    /// Reads the end of a chain whose step failed (STO-3.5), so that no step is written after
    /// a step this writer did not see.
    ///
    /// # Errors
    ///
    /// `CYX_STO_CORRUPT` when a step is damaged; `CYX_ACT_UNAVAILABLE` for any other failure.
    async fn settle(&mut self) -> Result<(), Failure> {
        let chain = match std::mem::take(&mut self.chain) {
            Chain::Unsure(chain) => chain,
            other => {
                self.chain = other;
                return Ok(());
            }
        };
        match read_end(self.steps.store, &chain).await {
            Ok(Found::Open(end)) => {
                self.chain = keep(DayChain { end, ..chain });
                Ok(())
            }
            Ok(Found::Closed(identity)) => {
                self.previous_chain_end = Some(identity);
                self.chain = Chain::Closed;
                Ok(())
            }
            Err(failure) => {
                self.chain = Chain::Unsure(chain);
                Err(if is_corrupt(&failure) {
                    failure
                } else {
                    act_unavailable()
                })
            }
        }
    }

    /// Closes the open chain when it is of a day before `day` (STO-8.3).
    ///
    /// # Errors
    ///
    /// The failure of the close, or `CYX_ACT_UNAVAILABLE` when the day-close work had closed
    /// it: the records of this write are not written.
    async fn close_before(&mut self, day: &Day) -> Result<(), Failure> {
        let before = matches!(&self.chain, Chain::Open(open) if open.day < *day);
        if !before {
            return Ok(());
        }
        match self.close_open().await? {
            Closing::ByDayClose => Err(act_unavailable()),
            Closing::Nothing | Closing::ByThisWriter => Ok(()),
        }
    }

    /// Writes `chain_closed` after the end of the open chain (CON-15.11).
    async fn close_open(&mut self) -> Result<Closing, Failure> {
        let chain = match std::mem::take(&mut self.chain) {
            Chain::Open(chain) => chain,
            other => {
                self.chain = other;
                return Ok(Closing::Nothing);
            }
        };
        let Some(end) = chain.end.clone() else {
            self.chain = Chain::Absent;
            return Ok(Closing::Nothing);
        };
        match chain_closed(
            &self.steps,
            &chain.sequence,
            end.last,
            end.count,
            Closer::Own,
        ) {
            Ok(record) => self.write_closing(chain, record).await,
            Err(failure) => {
                self.chain = Chain::Open(chain);
                Err(failure)
            }
        }
    }

    /// Writes the step of `closing`, the `chain_closed` of `chain`, after its end.
    async fn write_closing(
        &mut self,
        chain: DayChain,
        closing: ActivityRecordDocument,
    ) -> Result<Closing, Failure> {
        let mut waiting = VecDeque::from([Waiting {
            record: closing,
            given: false,
        }]);
        let previous = chain.end.as_ref().map(|end| end.last.clone());
        let Some(group) = next_group(&mut waiting, previous)? else {
            self.chain = keep(chain);
            return Err(Failure::internal());
        };
        let last = group.last.clone();
        match self.write_group(chain, group).await {
            Ok(_) => {
                self.previous_chain_end = Some(last);
                self.chain = Chain::Closed;
                Ok(Closing::ByThisWriter)
            }
            Err(_) if matches!(self.chain, Chain::Closed) => Ok(Closing::ByDayClose),
            Err(failure) => Err(failure),
        }
    }
}

/// The state of `chain` once a write leaves it: open when it has a step, absent otherwise.
fn keep(chain: DayChain) -> Chain {
    if chain.end.is_some() {
        Chain::Open(chain)
    } else {
        Chain::Absent
    }
}
