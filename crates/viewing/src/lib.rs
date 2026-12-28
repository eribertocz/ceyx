//! Viewing (8.5, number 29): serves a panel request: plans it, queues it, sends it, checks each
//! receipt, adds the context calculations and frames the answers (CON-9, CON-10, CON-32).
//!
//! - [`Viewing`]: what the routes of an opening ask (CON-27).
//! - [`ViewingPorts`]: what it needs of the modules below, each by its own port: Accipiter, the
//!   planner, the check of receipts, the calculations, and [`ViewingRecords`].
//! - [`FrameSink`]: where the frames of a call go.

mod port;
mod ports;
mod records;
mod sink;

pub use port::{CallName, OpenRequest, Reader, Viewing, ViewingFuture};
pub use ports::ViewingPorts;
pub use records::{QueryOutcome, RecordFuture, ViewingRecords};
pub use sink::{FrameSink, Sent, SinkFuture};

#[cfg(test)]
mod tests;
