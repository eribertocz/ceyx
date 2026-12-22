//! The routes of the activity log: `GET /activity` (CON-15.5, CON-15.15).
//!
//! [`ActivityHandler`] answers one page of the log, newest first, as `ceyx.page` of
//! `ceyx.activity_record`, with the outcome each record delivers (CON-15.4). Someone with
//! `activity` reads every record; a person with `own_activity` only reads their own, and naming
//! another person answers `CYX_ACT_NOT_ALLOWED` (ROL-2.5). Its parameters are `person`,
//! `object`, `act`, `outcome`, `from`, `to`, `after` and `limit`, each at most once and in its
//! form, or `CYX_HTTP_PARAMETER_INVALID` names the first that is not (CON-31.5). The next page
//! is asked with the cursor `after` (CON-31); it is bound to the other parameters and to the
//! person whose records are read. Reading the log is not an act and writes nothing.

mod handler;
mod parameters;
pub(crate) mod refusal;

pub use handler::{ActivityHandler, ActivityReaders, Reader, ReaderFuture};

#[cfg(test)]
mod tests;
