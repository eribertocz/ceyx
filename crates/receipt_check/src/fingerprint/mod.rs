//! The public fingerprint `acc-fp1` of a result (Accipiter RCP-3.3b), which its receipt signs. It
//! depends on the columns and on the rows, never on the order of the rows nor on how they came, so
//! several workers can each add up a part of them (RCT-2.6).

mod encoding;
mod form;
mod reading;
mod rows;
mod schema;

pub(crate) use rows::{RowSum, RowsForm};
pub(crate) use schema::{Signs, fingerprints};
