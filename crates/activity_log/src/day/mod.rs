//! The days of the activity log: chains closed, days joined, the day close with its signed
//! digest, and removal by whole days (CON-15.11, CON-15.12, STO-8.2 to STO-8.5, CON-57,
//! CON-58).
//!
//! These are the operations the day-close and cleaning turns of Maintenance call, in this
//! order for a day that ended: [`close_open_chains`] closes the chains its servers left open
//! (STO-8.3); [`join_day`] writes the joined day (CON-57, CON-58); [`close_day`] writes its
//! signed `day_closed` in `activity/digests` (STO-8.4). Each is safe when two servers run it
//! at once (STO-7.4). [`expired_days`] lists the whole days past their keeping time (STO-8.5).
//!
//! Nothing here logs a record, but the one line of a day close (CON-15.12).

mod chains;
mod close_chains;
mod digest;
mod join;
pub(crate) mod records;
mod removal;

pub use close_chains::{ClosedChain, close_open_chains};
pub use digest::close_day;
pub use join::join_day;
pub use removal::{ExpiredDay, KeepingTime, expired_days};

pub(crate) use chains::{DayChainRead, chains_of};
pub(crate) use digest::{day_of_digest, read_digests};
pub(crate) use join::{is_whole_joined, joined_sequence};

#[cfg(test)]
pub(crate) mod tests;
