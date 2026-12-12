//! The announcements not yet settled, and settling them (STO-5.8, STO-3.11).

use std::time::Duration;

use ceyx_clock_and_randomness::MonotonicInstant;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_storage::sequence::{NewStep, SequenceName, StepHolding, StepPlace, StepRead, read_step};

use super::FeedSink;
use super::ports::{Damage, Ports};

/// How long an announcement stays unsettled before this server settles it by a void step
/// (STO-5.8).
const SETTLE_AFTER: Duration = Duration::from_secs(30);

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

    /// Whether an announcement of `sequence` is unsettled.
    pub(super) fn holds(&self, sequence: &SequenceName) -> bool {
        self.0
            .iter()
            .any(|pending| pending.place.sequence == *sequence)
    }

    /// Checks every unsettled announcement in storage (STO-5.8): settled when its step exists;
    /// after 30 seconds, settled by a void step at the announced number. Each one settled is
    /// handed to `sink`. A damaged step leaves its announcement unsettled.
    ///
    /// # Errors
    ///
    /// The failure of the store, other than a damaged step: the announcements not checked stay
    /// unsettled.
    pub(super) async fn check(
        &mut self,
        ports: &Ports<'_>,
        sink: &dyn FeedSink,
        damage: &mut Damage,
    ) -> Result<(), Failure> {
        let mut pending = std::mem::take(&mut self.0).into_iter();
        while let Some(announcement) = pending.next() {
            match settles(ports, &announcement).await {
                Ok(true) => sink.settled(&announcement.place),
                Ok(false) => self.0.push(announcement),
                Err(failure) => {
                    self.0.push(announcement);
                    if let Err(failure) = damage.absorb(failure) {
                        self.0.extend(pending);
                        return Err(failure);
                    }
                }
            }
        }
        Ok(())
    }
}

/// Whether `announcement` is settled now: its step exists, or it was first read 30 seconds ago
/// and this server wrote a void step at its number, or another step took it (STO-5.8,
/// STO-3.11).
async fn settles(ports: &Ports<'_>, announcement: &Pending) -> Result<bool, Failure> {
    let place = &announcement.place;
    match read_step(ports.store, &place.sequence, place.number).await? {
        StepRead::Found(_) => Ok(true),
        StepRead::Absent if ports.since(announcement.first_read) >= SETTLE_AFTER => {
            write_void(ports, place).await.map(|()| true)
        }
        StepRead::Absent => Ok(false),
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
