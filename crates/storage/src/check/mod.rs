//! The check of a whole store and its repair (STO-11.1, STO-11.13, STO-11.14): the work of
//! `ceyx storage check`, without its command and without a line printed.
//!
//! [`check_store`] lists every name of the store, sorts each into a content object, a step, a
//! proof object or another name ([`names`]), verifies every content object against its name
//! and reads every sequence from step 1, and answers a [`StoreReport`]: the damaged contents
//! and the steps a restore would drop. It writes nothing. [`repair_store`] refuses while a
//! server is alive (STO-7.5) and otherwise deletes what the report lists, never a content a
//! kept step names.
//!
//! Nothing here logs a step, a body or a content.

mod alive;
mod named;
mod names;
mod repair;
mod report;
mod scan;

pub use repair::repair_store;
pub use report::StoreReport;
pub use scan::check_store;

#[cfg(test)]
mod tests;
