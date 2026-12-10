//! The outbound calls of the server and their time limits (PRF-4.1, PRF-4.13, PRF-4.14).

use std::time::Duration;

/// An outbound call of the server: each has its row of PRF-4.1 or PRF-4.14. A call of Accipiter,
/// of the identity provider, of the receipt keys or of the relay enters with its user.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutboundCall {
    /// Storage: a read (PRF-4.6).
    StorageRead,
    /// Storage: a create (PRF-4.6).
    StorageCreate,
    /// Storage: a delete (PRF-4.6).
    StorageDelete,
    /// Storage: a list (PRF-4.7).
    StorageList,
    /// Sending telemetry to an OTLP destination (PRF-4.14).
    TelemetryExport,
}

impl OutboundCall {
    /// Every outbound call, once each.
    pub const ALL: [OutboundCall; 5] = [
        OutboundCall::StorageRead,
        OutboundCall::StorageCreate,
        OutboundCall::StorageDelete,
        OutboundCall::StorageList,
        OutboundCall::TelemetryExport,
    ];

    /// The time limit of the call, from its start to the last byte of its answer (PRF-4.1,
    /// PRF-4.14).
    #[must_use]
    pub const fn time_limit(self) -> Duration {
        match self {
            OutboundCall::StorageRead
            | OutboundCall::StorageCreate
            | OutboundCall::StorageDelete
            | OutboundCall::TelemetryExport => Duration::from_secs(5),
            OutboundCall::StorageList => Duration::from_secs(10),
        }
    }
}
