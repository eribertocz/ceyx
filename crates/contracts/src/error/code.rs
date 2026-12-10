//! The three kinds of code of the registry, each a newtype over its entry (ENG-3.8).

use super::class::{ErrorClass, FindingSeverity};
use super::registry::{REGISTRY, RegistryRow};

/// One code of the registry: its text, its class or severity, its message and its rules.
#[derive(Debug, PartialEq, Eq, Hash)]
pub(super) struct RegistryEntry<Kind: 'static> {
    /// The code, `CYX_…`.
    pub(super) code: &'static str,
    /// The class of an error, or the severity of a finding.
    pub(super) kind: Kind,
    /// The fixed English message (ERR-1.8).
    pub(super) message: &'static str,
    /// The identifiers of the rules the code comes from.
    pub(super) rules: &'static [&'static str],
}

/// An error code whose class is neither `too_many_requests` nor `unavailable`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ErrorCode(pub(super) &'static RegistryEntry<ErrorClass>);

/// An error code of class `too_many_requests` or `unavailable`: it always carries a wait
/// (ERR-2.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RetryAfterErrorCode(pub(super) &'static RegistryEntry<ErrorClass>);

/// The code of a finding of the check. A finding is not a failure.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FindingCode(pub(super) &'static RegistryEntry<FindingSeverity>);

/// The reads every kind of code shares; every read is a field of the entry.
macro_rules! code_reads {
    ($code_type:ident, $variant:ident) => {
        impl $code_type {
            /// The code, `CYX_…`.
            #[must_use]
            pub const fn as_str(self) -> &'static str {
                self.0.code
            }

            /// The fixed English message of the code (ERR-1.8).
            #[must_use]
            pub const fn message(self) -> &'static str {
                self.0.message
            }

            /// The identifiers of the rules the code comes from.
            #[must_use]
            pub const fn rules(self) -> &'static [&'static str] {
                self.0.rules
            }

            /// The code of this kind whose text is `code`, if the registry has one.
            #[must_use]
            pub fn from_code(code: &str) -> Option<Self> {
                REGISTRY.iter().find_map(|row| match row {
                    RegistryRow::$variant(found) if found.as_str() == code => Some(*found),
                    _ => None,
                })
            }
        }
    };
}

code_reads!(ErrorCode, Error);
code_reads!(RetryAfterErrorCode, RetryAfter);
code_reads!(FindingCode, Finding);

impl ErrorCode {
    /// The class of the code.
    #[must_use]
    pub const fn class(self) -> ErrorClass {
        self.0.kind
    }
}

impl RetryAfterErrorCode {
    /// The class of the code: `too_many_requests` or `unavailable`.
    #[must_use]
    pub const fn class(self) -> ErrorClass {
        self.0.kind
    }
}

impl FindingCode {
    /// The severity of the finding.
    #[must_use]
    pub const fn severity(self) -> FindingSeverity {
        self.0.kind
    }
}
