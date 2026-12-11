//! The types generated from the contract schemas (CON-1.11, CON-1.26): for each contract of
//! `contracts/schemas/`, its Rust type, its reader (the schema part of strict reading,
//! CON-1.2) and its writer. The build script writes them from the schemas; nothing generated is
//! committed.
//!
//! A reader, such as `read_step`, runs on a document [`read_document`] accepted and answers the
//! typed contract or every finding of the schema (CON-1.19). A writer, such as `write_step`,
//! gives the tree whose canonical form is the document (CON-1.5, CON-1.18). `read_and_write`
//! chooses the reader and the writer by the contract of the document, and answers `None` for a
//! contract without a schema (CON-1.26).
//!
//! [`read_document`]: crate::document::read_document

mod check;
mod convert;
mod schema;

include!(concat!(env!("OUT_DIR"), "/contracts.rs"));

/// The readers and writers generated from the test schemas of `build/test_schemas/`, for the
/// tests of the generated readers only.
#[cfg(test)]
pub mod samples {
    use super::*;

    include!(concat!(env!("OUT_DIR"), "/test_contracts.rs"));
}
