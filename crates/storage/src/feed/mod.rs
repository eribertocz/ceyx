//! The feeds the index follows (STO-5).
//!
//! Each server writes its own feed, `feeds/<identity>`, named by a feed identity it takes at
//! each start and registers in `registry` before it serves ([`FeedWriter::start`], STO-2.3,
//! STO-5.1, STO-5.9). Its records ([`FeedRecord`], STO-5.15, CON-39.2) are written in groups
//! of at most 1 000 records and 1 MiB, one `change` step each ([`FeedWriter::write`],
//! STO-5.14); a feed another server closed is left for a new identity, which takes the records
//! of the writes that failed (STO-5.9); "leaving" is its last record ([`FeedWriter::leave`], STO-7.8). A sign of life is due at start and 30
//! seconds after the last one written ([`FeedWriter::sign_of_life_due`], STO-7.5). The steps of
//! a feed and of the registry are read strictly by [`read_feed_step`] and [`read_registry_step`]
//! (CON-39, CON-40). When to write, and the hash of roles and keys a sign of life carries, are
//! the caller's.
//!
//! Nothing here logs a record, a body or a step.

mod body;
mod group;
mod record;
mod record_read;
mod registration;
mod unwritten;
mod writer;

pub use body::{read_feed_step, read_registry_step};
pub use record::{ContractRead, FeedRecord, Layout, Notice, Outcome, Version};
pub use writer::{FeedReport, FeedWriter};

#[cfg(test)]
mod tests;
