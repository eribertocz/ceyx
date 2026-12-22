//! Maintenance (8.5, number 32): the work one server does at a time (STO-7.4, CON-53).
//!
//! Each work has its sequence, `work/<work>`, and its turn is taken by the server that creates
//! its next step ([`Turns`]): the snapshots of the index ([`Turns::snapshots_turn`], STO-5.5),
//! the day close of the activity log ([`Turns::day_close_turn`], STO-8.4), cleaning in its two
//! phases, condemning and deleting 24 hours later ([`Turns::cleaning_turn`], STO-9.3), and the
//! monthly verification of every content object ([`Turns::verification_turn`], STO-11.6). A
//! step is due by the time since the last one on the taker's clock (CON-53.4), and each step is
//! followed by its notice in the feed (STO-5.11). Health reads the count of the last
//! verification ([`last_damaged`]).
//!
//! Time comes from the clock port (ENG-4.2). Nothing here logs a body, a name of a person or a
//! value; a turn writes in its log what it removed, by kind and count.

mod calendar;
pub mod cleaning;
mod day_close;
mod settings;
mod snapshots;
mod turn;
mod verification;

pub use day_close::DayClosed;
pub use settings::{CleaningBy, MaintenanceSettings};
pub use snapshots::Snapshotted;
pub use turn::Turns;
pub use verification::{Verified, last_damaged};

#[cfg(test)]
mod tests;
