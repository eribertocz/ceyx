//! The registry, generated at build time from `spec/reference/error-codes.md` by `build.rs`:
//! the table of every code and one constant per code.

use super::class::{ErrorClass, FindingSeverity};
use super::code::{ErrorCode, FindingCode, RegistryEntry, RetryAfterErrorCode};

/// One row of the registry, holding the code of its kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum RegistryRow {
    /// An error without a wait.
    Error(ErrorCode),
    /// An error that carries a wait.
    RetryAfter(RetryAfterErrorCode),
    /// A finding of the check.
    Finding(FindingCode),
}

include!(concat!(env!("OUT_DIR"), "/error_codes.rs"));
