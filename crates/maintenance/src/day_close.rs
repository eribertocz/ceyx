//! The turn of the day close (STO-8.3, STO-8.4, CON-53.3, CON-53.4): the day D after the last
//! `day_closed` of the digests, once it has ended 10 minutes ago, is closed by one server: its
//! open chains closed, its joined day written, then its digest.

use ceyx_activity_log::day::{close_day, close_open_chains, join_day};
use ceyx_contracts::document::ContractName;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{Date, read_activity_record};
use ceyx_crypto::SigningKey;
use ceyx_storage::sequence::{SequenceName, end_of};
use ceyx_storage::work::{Work, WorkStep, day_close_due, read_work, take_work};

use crate::turn::{Turns, body_of};

/// The sequence of the digests of the days (STO-8.4).
const DIGESTS: &str = "activity/digests";

/// The prefix of the names of the activity log (STO-2.3).
const ACTIVITY: &str = "activity/";

/// The characters of a day, `YYYY-MM-DD`.
const DAY_CHARACTERS: usize = 10;

/// How a turn of the day close ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DayClosed {
    /// No day was due.
    NotDue,
    /// Another server took the turn.
    Taken,
    /// This server closed the day.
    Closed(Date),
}

impl Turns<'_, '_> {
    /// The turn of the day close, the digests signed with `key` (CON-15.12).
    ///
    /// # Errors
    ///
    /// The failures of storage, of signing and of the feed.
    pub async fn day_close_turn(&self, key: &SigningKey) -> Result<DayClosed, Failure> {
        let day = self.day_to_close().await?;
        let held = read_work(self.writer.store, Work::DayClose).await?;
        if !day_close_due(self.writer.clock, &held, &day)? {
            return Ok(DayClosed::NotDue);
        }
        let step = WorkStep::DayClose { day: day.clone() };
        let Some(taken) = take_work(self.writer, &held, &step).await? else {
            return Ok(DayClosed::Taken);
        };
        self.notice(&taken).await?;
        let chains = close_open_chains(self.writer, day.as_str()).await?;
        join_day(self.writer, day.as_str(), self.condemned).await?;
        close_day(self.writer, day.as_str(), &chains, key).await?;
        Ok(DayClosed::Closed(day))
    }

    /// The day D after the last `day_closed` of the digests; with none, the earliest day of
    /// the names under `activity/`, or the day before the UTC day of the clock when there is
    /// none (CON-53.4).
    ///
    /// # Errors
    ///
    /// `CYX_STO_CORRUPT` when the last digest is damaged; the failure of the store.
    async fn day_to_close(&self) -> Result<Date, Failure> {
        let store = self.writer.store;
        let digests = SequenceName::new(DIGESTS)?;
        if let Some(last) = end_of(store, &digests).await? {
            let record = body_of(&last, ContractName::ActivityRecord)
                .and_then(|read| read_activity_record(&read).ok())
                .ok_or_else(|| Failure::new(ceyx_contracts::error::ErrorCode::STO_CORRUPT))?;
            let closed = record
                .object
                .as_ref()
                .and_then(|object| object.id.as_deref())
                .and_then(|id| id.strip_prefix(ACTIVITY)?.strip_suffix("/joined"))
                .ok_or_else(|| Failure::new(ceyx_contracts::error::ErrorCode::STO_CORRUPT))?;
            return next_day(closed);
        }
        let names = store.list(ACTIVITY).await?;
        let earliest = names
            .iter()
            .filter_map(|name| {
                let day = name
                    .as_str()
                    .strip_prefix(ACTIVITY)?
                    .get(..DAY_CHARACTERS)?;
                Date::parse(day)
            })
            .min_by(|left, right| left.as_str().cmp(right.as_str()));
        if let Some(day) = earliest {
            return Ok(day);
        }
        let today = self
            .writer
            .clock
            .wall_time()
            .rfc3339()
            .and_then(|text| text.get(..DAY_CHARACTERS).map(str::to_owned))
            .ok_or_else(Failure::internal)?;
        previous_day(&today)
    }
}

/// The day after `day`.
///
/// # Errors
///
/// [`Failure::internal`] when `day` is not a day of the years Ceyx writes.
pub(crate) fn next_day(day: &str) -> Result<Date, Failure> {
    shifted(day, 1)
}

/// The day before `day`.
///
/// # Errors
///
/// [`Failure::internal`] when `day` is not a day of the years Ceyx writes.
pub(crate) fn previous_day(day: &str) -> Result<Date, Failure> {
    shifted(day, -1)
}

/// The day `by` days after `day`.
fn shifted(day: &str, by: i64) -> Result<Date, Failure> {
    crate::calendar::civil_days(day)
        .and_then(|days| crate::calendar::day_text(days + by))
        .and_then(|text| Date::parse(&text))
        .ok_or_else(Failure::internal)
}
