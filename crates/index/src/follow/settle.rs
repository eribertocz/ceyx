//! The announcements not yet settled, and settling them (STO-5.8, STO-3.11).

use std::future::{Future, poll_fn};
use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::Duration;

use ceyx_clock_and_randomness::MonotonicInstant;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_storage::sequence::{NewStep, SequenceName, StepHolding, StepPlace, StepRead, read_step};

use super::FeedSink;
use super::ports::{Damage, Ports};

/// How long an announcement stays unsettled before this server settles it by a void step
/// (STO-5.8).
const SETTLE_AFTER: Duration = Duration::from_secs(30);

/// The most reads of announced steps in flight at once. The steps of the unsettled
/// announcements are read at the same time, so the checks of a round take about the time of
/// one read for every 64 announcements, and a round stays within the 5 seconds of STO-5.3 while
/// every announcement is still read at every round (STO-5.8).
const MOST_CHECKS_AT_ONCE: usize = 64;

/// The read of one announced step.
type StepCheck<'a> = Pin<Box<dyn Future<Output = Result<StepRead, Failure>> + Send + 'a>>;

/// What the read of an announced step found.
#[derive(Clone, Copy)]
enum Checked {
    /// Not read: the round stopped before.
    Unread,
    /// The step exists.
    Found,
    /// The step is absent.
    Absent,
    /// The step is damaged (STO-3.7).
    Damaged,
}

/// The reads of the announced steps of one round, at most [`MOST_CHECKS_AT_ONCE`] in flight.
struct Checks<'r, 'p> {
    /// The ports of this server.
    ports: &'r Ports<'p>,
    /// The announcements whose steps are read, in the order first read.
    pending: &'r [Pending],
    /// What each read found, by the position of its announcement.
    found: Vec<Checked>,
    /// The position of the next announcement to read.
    next: usize,
    /// The reads in flight, with the position of their announcement.
    in_flight: Vec<(usize, StepCheck<'r>)>,
    /// The failure of the store that stopped the reads.
    failure: Option<Failure>,
}

/// An announcement not yet settled.
struct Pending {
    /// The step it announced.
    place: StepPlace,
    /// The instant this server first read it.
    first_read: MonotonicInstant,
}

/// The announcements not yet settled, in the order first read (STO-5.8).
#[derive(Default)]
pub(super) struct Unsettled(Vec<Pending>);

impl Unsettled {
    /// Notes the announcement of `place`, read at `now`; one already unsettled keeps the instant
    /// it was first read.
    pub(super) fn announce(&mut self, place: StepPlace, now: MonotonicInstant) {
        if !self.0.iter().any(|pending| pending.place == place) {
            self.0.push(Pending {
                place,
                first_read: now,
            });
        }
    }

    /// Settles the announcement of `place`: `true` when it was unsettled.
    pub(super) fn settle(&mut self, place: &StepPlace) -> bool {
        let before = self.0.len();
        self.0.retain(|pending| pending.place != *place);
        self.0.len() != before
    }

    /// The steps announced and not settled, in the order first read (CON-54.2).
    pub(super) fn places(&self) -> Vec<StepPlace> {
        self.0.iter().map(|pending| pending.place.clone()).collect()
    }

    /// Whether an announcement of `sequence` is unsettled.
    pub(super) fn holds(&self, sequence: &SequenceName) -> bool {
        self.0
            .iter()
            .any(|pending| pending.place.sequence == *sequence)
    }

    /// Checks every unsettled announcement in storage (STO-5.8): settled when its step exists;
    /// after 30 seconds, settled by a void step at the announced number. The steps are read at
    /// the same time, at most [`MOST_CHECKS_AT_ONCE`] at once (STO-5.3); the void steps are
    /// written after, one after another. Each one settled is handed to `sink`, in the order
    /// first read. A damaged step leaves its announcement unsettled.
    ///
    /// # Errors
    ///
    /// The failure of the store, other than a damaged step: the reads in flight are dropped,
    /// no void step is written after it, and the announcements not settled stay unsettled.
    pub(super) async fn check(
        &mut self,
        ports: &Ports<'_>,
        sink: &dyn FeedSink,
        damage: &mut Damage,
    ) -> Result<(), Failure> {
        let pending = std::mem::take(&mut self.0);
        let (found, mut failure) = {
            let mut checks = Checks::new(ports, &pending);
            poll_fn(|context| checks.poll(context, damage)).await;
            (checks.found, checks.failure)
        };
        for (announcement, checked) in pending.into_iter().zip(found) {
            let settled = match checked {
                Checked::Found => true,
                Checked::Absent if failure.is_none() => {
                    match settles_absent(ports, &announcement).await {
                        Ok(settled) => settled,
                        Err(error) => {
                            failure = damage.absorb(error).err();
                            false
                        }
                    }
                }
                Checked::Absent | Checked::Unread | Checked::Damaged => false,
            };
            if settled {
                sink.settled(&announcement.place);
            } else {
                self.0.push(announcement);
            }
        }
        failure.map_or(Ok(()), Err)
    }
}

impl<'r, 'p> Checks<'r, 'p> {
    /// The reads of the steps of `pending`, none started.
    fn new(ports: &'r Ports<'p>, pending: &'r [Pending]) -> Self {
        Self {
            ports,
            pending,
            found: vec![Checked::Unread; pending.len()],
            next: 0,
            in_flight: Vec::with_capacity(MOST_CHECKS_AT_ONCE),
            failure: None,
        }
    }

    /// Starts reads while fewer than [`MOST_CHECKS_AT_ONCE`] are in flight, and polls those in
    /// flight. Ready when every step was read, or when the store failed: the reads in flight
    /// are then dropped. A damaged step is noted in `damage`.
    fn poll(&mut self, context: &mut Context<'_>, damage: &mut Damage) -> Poll<()> {
        loop {
            while self.in_flight.len() < MOST_CHECKS_AT_ONCE && self.next < self.pending.len() {
                let place = &self.pending[self.next].place;
                let read = read_step(self.ports.store, &place.sequence, place.number);
                self.in_flight.push((self.next, Box::pin(read)));
                self.next += 1;
            }
            let before = self.in_flight.len();
            let (found, failure) = (&mut self.found, &mut self.failure);
            self.in_flight.retain_mut(|(position, read)| {
                let Poll::Ready(outcome) = read.as_mut().poll(context) else {
                    return true;
                };
                found[*position] = match outcome {
                    Ok(StepRead::Found(_)) => Checked::Found,
                    Ok(StepRead::Absent) => Checked::Absent,
                    Err(error) => match damage.absorb(error) {
                        Ok(()) => Checked::Damaged,
                        Err(error) => {
                            failure.get_or_insert(error);
                            Checked::Unread
                        }
                    },
                };
                false
            });
            if self.failure.is_some()
                || self.next == self.pending.len() && self.in_flight.is_empty()
            {
                self.in_flight.clear();
                return Poll::Ready(());
            }
            if self.in_flight.len() == before {
                return Poll::Pending;
            }
        }
    }
}

/// Whether `announcement`, whose step was found absent, is settled now: it was first read 30
/// seconds ago and this server wrote a void step at its number, or another step took it
/// (STO-5.8, STO-3.11).
async fn settles_absent(ports: &Ports<'_>, announcement: &Pending) -> Result<bool, Failure> {
    if ports.since(announcement.first_read) >= SETTLE_AFTER {
        write_void(ports, &announcement.place).await.map(|()| true)
    } else {
        Ok(false)
    }
}

/// Writes a void step at `place`, after the step before it (none when it is step 1). Written
/// or taken, the announcement is settled.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when the step before it is absent or damaged (STO-3.2); otherwise the
/// failure of the store.
async fn write_void(ports: &Ports<'_>, place: &StepPlace) -> Result<(), Failure> {
    let after = match place.number.previous() {
        None => None,
        Some(previous) => match read_step(ports.store, &place.sequence, previous).await? {
            StepRead::Found(step) => Some(step),
            StepRead::Absent => return Err(Failure::new(ErrorCode::STO_CORRUPT)),
        },
    };
    let step = NewStep {
        holding: StepHolding::Void(place.clone()),
        record_id: None,
        claim: None,
    };
    ports
        .writer()
        .write(&place.sequence, after.as_ref(), step)
        .await
        .map(|_| ())
}
