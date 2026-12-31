//! The routes of an opening (CON-27.1): opening a dashboard and closing it (CON-9.10), a panel call and
//! the cancelling of one of its asks (CON-32, CON-9.5), and the signed receipt of the dashboard
//! (RCT-4.4).
//!
//! Who asks is of the composition root ([`Readers`]); what is answered is of Viewing.

mod body;
mod handler;

pub use handler::{ReaderFuture, Readers, VIEWING_ROUTES, ViewingRoutes};

#[cfg(test)]
mod tests;
