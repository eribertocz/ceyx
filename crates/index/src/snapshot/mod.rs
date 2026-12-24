//! Snapshots of the index, and the start without one (STO-5.5, STO-5.16, CON-54, CON-55).
//!
//! A snapshot is the index as content: the sequences it holds ([`IndexContent`], CON-54.3),
//! each in the part of its bucket ([`Bucket`], CON-55.1), with the positions it reflects in the
//! registry and in each feed and the announcements not settled then ([`Positions`]).
//! [`take_snapshot`] reads the index out ([`SnapshotSource`]) and writes the parts and the
//! snapshot that names them, beside whatever the server does, or does not take it when
//! a limit would be passed (CON-54.4); the same index gives the same bytes on every platform, so
//! a snapshot of an index that has not changed names the same parts (CON-54.1, ENG-4.1). The
//! turn that takes it is Maintenance's.
//!
//! A server that starts loads the last snapshot it can verify ([`load_snapshot`]), or builds the
//! index from storage without one, and is not ready until its index is loaded ([`IndexStart`],
//! STO-5.16).
//!
//! Nothing here logs a step, a body or a text.

mod bucket;
mod content;
mod limits;
mod read;
mod source;
mod start;
mod write;

pub use bucket::{BUCKETS, Bucket};
pub use content::{FeedPosition, IndexContent, LARGEST_POSITION, Positions, SnapshotSequence};
pub use read::read_snapshot_content;
pub use source::{IndexToSnapshot, SnapshotSource};
pub use start::{IndexStart, LoadedSnapshot, Readiness, Started, load_snapshot};
pub use write::{PARTS_AT_ONCE, SnapshotTaken, take_snapshot};

#[cfg(test)]
mod tests;
