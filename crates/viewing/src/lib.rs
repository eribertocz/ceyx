//! Viewing (8.5, number 29): serves a panel request: plans it, queues it, sends it, checks each
//! receipt, adds the context calculations and frames the answers (CON-9, CON-10, CON-32).
//!
//! - [`Viewing`]: what the routes of an opening ask (CON-27), done by [`ServedViewing`].
//! - [`AcceptedCall`]: a call that passed what refuses it whole, and answers when it is run on a
//!   [`FrameSink`].
//! - [`ViewingPorts`]: what it needs of the modules below, each by its own port, and of the server it
//!   runs in: [`Dashboards`], [`SessionsOfReaders`], [`Visits`] and [`ViewingRecords`].
//! - [`HeldCapabilities`]: what Accipiter allows each person, kept in memory (ADM-4.1).
//! - [`check_request`] and [`check_view_limits`]: the limits a door says with their place.

mod call;
mod capabilities;
mod failure;
mod opening;
mod pass;
mod port;
mod ports;
mod reading;
mod records;
mod served;
mod server;
mod sink;
mod view;

pub use call::{AcceptedCall, check_request};
pub use capabilities::{CAPABILITIES_REFRESH, HeldCapabilities};
pub use failure::ViewingFailure;
pub use port::{CallName, OpenRequest, Reader, Viewing, ViewingFuture};
pub use ports::{REFERENCE_TIME_STEP, ViewingPorts};
pub use records::{QueryOutcome, RecordFuture, ViewingRecords};
pub use served::ServedViewing;
pub use server::{
    AccipiterPass, Dashboards, ServerFuture, SessionsOfReaders, StoredDashboard, Visits,
};
pub use sink::{FrameSink, Sent, SinkFuture};
pub use view::check_view_limits;

#[cfg(test)]
mod tests;
