//! The fixtures of the speed budgets (PRF-2.6 to PRF-2.11), made by code from fixed parameters
//! and a fixed seed: every run, on every platform, makes the same bytes. Their data is invented
//! (TST-1.5). None is ever committed or shipped.
//!
//! - [`Fixture`]: each fixture and its [`Question`]s: the query as Accipiter receives it, the
//!   panel that needs it, and the result it has.
//! - [`Built`]: a result ready to be sent, as an Arrow stream and as rows of JSON, with the
//!   fingerprint its receipt signs (Accipiter RCP-3).
//! - [`model`]: the invented model every question asks about, and its catalog.
//! - [`dashboards`]: the definitions of Dashboard A and Dashboard B.

mod arrow_stream;
mod built;
mod cell;
mod column;
pub mod dashboards;
pub mod dates;
mod fingerprint;
mod fixture;
mod large;
pub mod model;
mod plan;
mod query;
mod question;
mod rows;
mod seeded;

pub use built::{BuildFailure, Built};
pub use cell::Cell;
pub use column::{Column, LogicalType};
pub use fingerprint::{FingerprintFailure, fingerprint, hexadecimal};
pub use fixture::Fixture;
pub use query::canonical;
pub use question::Question;
pub use rows::Rows;

#[cfg(test)]
mod tests;
