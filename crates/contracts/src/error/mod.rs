//! The error registry: every error code of Ceyx with its kind (ERR-1).
//!
//! Every code, class, message and rule comes from `spec/reference/error-codes.md`, read by
//! `build.rs` at build time (ERR-1.2). A code of one kind can never be used as another
//! (ENG-3.8): [`ErrorCode`] and [`RetryAfterErrorCode`] build a [`Failure`]; a
//! [`FindingCode`] never does.

mod class;
mod code;
mod failure;
mod registry;

pub use class::{ErrorClass, FindingSeverity};
pub use code::{ErrorCode, FindingCode, RetryAfterErrorCode};
pub use failure::{Failure, RetryAfterSeconds};

#[cfg(test)]
mod tests;
