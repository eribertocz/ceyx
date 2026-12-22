//! The clock of the S3 store (STO-4.5, STO-4.14, STO-4.15): the part of the proof that compares
//! the clock port with the `Date` of the store.

use std::time::Duration;

use ceyx_clock_and_randomness::{WallTime, new_identifier};
use ceyx_contracts::error::Failure;
use ceyx_http_client::OutboundCall;

use super::failures::{clock_skew, not_supported, unavailable};
use super::name::ObjectName;
use super::s3_store::{S3Store, SMALL_ANSWER_BYTES};
use super::s3_time::parse_imf_fixdate;

/// The largest difference of the clocks (STO-4.5).
const LARGEST_DIFFERENCE: Duration = Duration::from_secs(5);

impl S3Store {
    /// The difference of [`S3Store::measure_clock`], when it is within the limit of STO-4.5.
    ///
    /// # Errors
    ///
    /// Those of [`S3Store::measure_clock`]; `CYX_STO_CLOCK_SKEW` above 5 s.
    pub async fn check_clock(&self) -> Result<Duration, Failure> {
        within_limit(self.measure_clock().await?)
    }

    /// The difference between the clock port and the store's (STO-4.5, STO-4.14), however large:
    /// it reads the name `proof/` + 32 hexadecimal characters of a new identifier + `-absent`, and gives
    /// `|date − wall time at the end| − (monotonic end − monotonic start)`, floored at zero.
    ///
    /// # Errors
    ///
    /// `CYX_STO_NOT_SUPPORTED` when the answer has no `date` in IMF-fixdate;
    /// `CYX_STO_UNAVAILABLE` when the call gives no answer; the failure of the identifier.
    pub(super) async fn measure_clock(&self) -> Result<Duration, Failure> {
        let identifier = new_identifier(&*self.clock, &*self.randomness)?;
        let name = ObjectName::new(&format!("proof/{}-absent", identifier.simple()))?;
        let request = self.read_request(&name, SMALL_ANSWER_BYTES);
        let start = self.clock.monotonic();
        self.budget.count_first(start);
        let reply = self.send_once(OutboundCall::StorageRead, &request).await?;
        let end = self.clock.monotonic();
        let wall_time = self.clock.wall_time();
        let answer = reply.map_err(|_| unavailable())?;
        let date = answer
            .headers()
            .iter()
            .find(|(header, _)| header == "date")
            .and_then(|(_, value)| parse_imf_fixdate(value))
            .ok_or_else(not_supported)?;
        let call = end.duration_since(start).unwrap_or_default();
        Ok(difference(date, wall_time, call))
    }
}

/// `difference`, when the clocks may differ by it (STO-4.5).
///
/// # Errors
///
/// `CYX_STO_CLOCK_SKEW` above 5 s.
pub(super) fn within_limit(difference: Duration) -> Result<Duration, Failure> {
    if difference > LARGEST_DIFFERENCE {
        Err(clock_skew())
    } else {
        Ok(difference)
    }
}

/// `|date − wall_time| − call`, floored at zero.
fn difference(date: WallTime, wall_time: WallTime, call: Duration) -> Duration {
    let apart = date
        .unix_nanoseconds()
        .abs_diff(wall_time.unix_nanoseconds());
    let call = call.as_nanos();
    Duration::from_nanos(u64::try_from(apart.saturating_sub(call)).unwrap_or(u64::MAX))
}
