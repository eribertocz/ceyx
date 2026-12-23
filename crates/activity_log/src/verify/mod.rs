//! The verification of the activity log: what proves each chain (CON-15.3, CON-15.11 to
//! CON-15.13, STO-8.4).
//!
//! [`verify_days`] decides that the log of a range of days is whole, as `ceyx activity verify`
//! (ADM-7) and Administration need it, and answers every [`Finding`]: a day without its digest
//! or a gap in the digests, a chain missing or not listed, a chain without its closing record,
//! a wrong count, a broken `previous` and a signature that does not verify. [`ensure_whole`]
//! makes the findings `CYX_ACT_CHAIN_BROKEN`. The command and its lines are not here.
//!
//! Nothing here logs a record.

mod chains;
mod digests;
mod findings;

pub use findings::{Finding, FindingKind, ensure_whole};

use ceyx_clock_and_randomness::WallTime;
use ceyx_contracts::error::Failure;
use ceyx_crypto::JsonWebKeySet;
use ceyx_storage::store::ObjectStore;

use crate::chain::records::Day;

/// The nanoseconds of a day.
const DAY_NANOSECONDS: i128 = 86_400_000_000_000;

/// How long records are kept, at an instant (CON-15.5): what tells the days past
/// `keep.activity`, whose records cleaning removes or has removed (STO-8.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RecordsKept {
    /// `keep.activity`, in days.
    pub days: u32,
    /// The instant of the clock of who verifies.
    pub now: WallTime,
}

impl RecordsKept {
    /// The first day whose records are kept, `YYYY-MM-DD`: a day before it is past its keeping
    /// time, as the cleaning work tells it (STO-8.5).
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] outside the years 0000 to 9999.
    pub fn first_day(&self) -> Result<String, Failure> {
        let kept = i128::from(self.days) * DAY_NANOSECONDS;
        WallTime::from_unix_nanoseconds(self.now.unix_nanoseconds() - kept)
            .rfc3339()
            .and_then(|text| text.get(..10).map(str::to_owned))
            .ok_or_else(Failure::internal)
    }
}

/// The findings of the days `from` to `to`, both included and `YYYY-MM-DD`, in the order of the
/// days, against the published keys `keys` (CON-15.12). A day before the first that `kept` keeps
/// is verified by its digest alone, whatever objects of it are still there. No finding means the
/// range is whole.
///
/// # Errors
///
/// [`Failure::internal`] when `from` or `to` is not a day, or `to` is before `from`;
/// `CYX_STO_CORRUPT` when a step is damaged; the failure of the store.
pub async fn verify_days(
    store: &dyn ObjectStore,
    keys: &JsonWebKeySet,
    from: &str,
    to: &str,
    kept: RecordsKept,
) -> Result<Vec<Finding>, Failure> {
    let (Some(from), Some(to)) = (Day::parse(from), Day::parse(to)) else {
        return Err(Failure::internal());
    };
    if to < from {
        return Err(Failure::internal());
    }
    let first_kept = Day::parse(&kept.first_day()?).ok_or_else(Failure::internal)?;
    let digests = digests::read_range(store, keys, &from, &to).await?;
    let mut findings = digests.findings;
    let past = digests.days.partition_point(|(day, _)| *day < first_kept);
    findings.extend(chains::verify_chains(store, &digests.days[past..]).await?);
    findings.sort_by(|first, second| first.day.cmp(&second.day));
    Ok(findings)
}

#[cfg(test)]
pub(crate) mod tests;
