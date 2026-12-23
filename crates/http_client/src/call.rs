//! The outbound calls of the server and their time limits (PRF-4.1, PRF-4.9, PRF-4.13 to
//! PRF-4.16).

use std::time::Duration;

/// An outbound call of the server: each has its row of PRF-4.1, PRF-4.14, PRF-4.15 or PRF-4.16. A call of Accipiter,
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
    /// Storage: the token service of a web identity (PRF-4.15).
    StorageTokenService,
    /// Storage: one call to the role endpoint of a container or an instance (PRF-4.16).
    StorageRoleEndpoint,
    /// A call to the identity provider (PRF-4.9, SGN-2.2). An expired one ends as `unavailable`,
    /// `CYX_SIGN_PROVIDER_UNAVAILABLE`, which its caller gives.
    IdentityProvider,
    /// Sending telemetry to an OTLP destination (PRF-4.14).
    TelemetryExport,
    /// The question of `ceyx probe` to the server of this machine (REL-4.2).
    Probe,
}

impl OutboundCall {
    /// Every outbound call, once each.
    pub const ALL: [OutboundCall; 9] = [
        OutboundCall::StorageRead,
        OutboundCall::StorageCreate,
        OutboundCall::StorageDelete,
        OutboundCall::StorageList,
        OutboundCall::StorageTokenService,
        OutboundCall::StorageRoleEndpoint,
        OutboundCall::IdentityProvider,
        OutboundCall::TelemetryExport,
        OutboundCall::Probe,
    ];

    /// The time limit of the call, from its start to the last byte of its answer (PRF-4.1,
    /// PRF-4.9, PRF-4.14, PRF-4.15, PRF-4.16, REL-4.2).
    #[must_use]
    pub const fn time_limit(self) -> Duration {
        match self {
            OutboundCall::StorageRead
            | OutboundCall::StorageCreate
            | OutboundCall::StorageDelete
            | OutboundCall::StorageTokenService
            | OutboundCall::IdentityProvider
            | OutboundCall::TelemetryExport => Duration::from_secs(5),
            // Below the 5 s of REL-4.2, which the start and the end of the command count in.
            OutboundCall::Probe => Duration::from_secs(4),
            OutboundCall::StorageList => Duration::from_secs(10),
            OutboundCall::StorageRoleEndpoint => Duration::from_secs(2),
        }
    }
}
