//! The names a span holds: the door, the outcome and the outbound call (ADM-6.11, ADM-6.15).

use ceyx_contracts::error::ErrorClass;

/// The door a request came through (ADM-6.11).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Door {
    /// The web application.
    Web,
    /// A program.
    Program,
    /// A public link.
    Public,
    /// A hosted module.
    Host,
}

impl Door {
    /// The name of the door: `web`, `program`, `public` or `host`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Door::Web => "web",
            Door::Program => "program",
            Door::Public => "public",
            Door::Host => "host",
        }
    }
}

/// How a request or a call ended (ADM-6.11).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// It succeeded.
    Ok,
    /// It failed with an error of this class.
    Error(ErrorClass),
}

impl Outcome {
    /// The name of the outcome: `ok`, or the name of the class of the error.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Outcome::Ok => "ok",
            Outcome::Error(class) => class.name(),
        }
    }
}

/// An outbound call made for a request: the name of its span (ADM-6.15).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CallName {
    /// A read of storage.
    StorageRead,
    /// A create in storage.
    StorageCreate,
    /// A list of storage.
    StorageList,
    /// A delete in storage.
    StorageDelete,
    /// A query sent to Accipiter.
    AccipiterQuery,
}

impl CallName {
    /// The name of the span of the call.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            CallName::StorageRead => "storage read",
            CallName::StorageCreate => "storage create",
            CallName::StorageList => "storage list",
            CallName::StorageDelete => "storage delete",
            CallName::AccipiterQuery => "accipiter query",
        }
    }
}
