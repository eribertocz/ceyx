//! The chain writer of the activity log (STO-8.1, STO-8.3, STO-8.6, CON-15.4, CON-15.11).
//!
//! Each server writes its own chain per UTC day, the sequence `activity/<day>/<server>`
//! (STO-2.3), and only that server writes it, but for the closing record the day-close work
//! puts at the end of a chain left open (STO-8.3). [`ChainWriter`] writes the records a server
//! has waiting into that chain, in steps of at most 1 000 records and 1 MiB, each a `change`
//! holding one `ceyx.activity_group` (STO-8.6, CON-41.1), every record naming the one before
//! it. It opens a chain with `chain_opened` and closes it with `chain_closed` (CON-15.11), at
//! a change of day and when the server stops. Its [`WriteReport`] says which acts may go on:
//! those whose records are in the chain (CON-15.4).
//!
//! It does not decide which acts are recorded, nor pace the writes, nor close the day. Nothing
//! here logs a record or a step body.

pub(crate) mod end;
pub(crate) mod failures;
pub(crate) mod group;
pub(crate) mod records;
mod writer;

pub use writer::{ChainWriter, WriteReport};

#[cfg(test)]
pub(crate) mod tests;
