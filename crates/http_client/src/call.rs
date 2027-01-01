//! The outbound calls of the server and their time limits (PRF-4.1, PRF-4.3, PRF-4.4, PRF-4.8,
//! PRF-4.9, PRF-4.13 to PRF-4.16).

use std::time::Duration;

/// An outbound call of the server: each has its row of PRF-4.1, PRF-4.14, PRF-4.15 or PRF-4.16. A
/// call of the relay enters with its user.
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
    /// Accipiter: every call but those below (PRF-4.3).
    Accipiter,
    /// Accipiter: the keys of its receipts (PRF-4.8).
    AccipiterReceiptKeys,
    /// Accipiter: collecting one result, whose limit depends on the person who asks (PRF-4.4).
    AccipiterResult(ResultTimeLimit),
}

/// The limit of collecting one result of Accipiter (PRF-4.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResultTimeLimit(Duration);

impl ResultTimeLimit {
    /// The limit of a result whose lane runs it for `time_limit` at most, after `longest_wait` in
    /// its queue at most.
    #[must_use]
    pub const fn of_lane(time_limit: Duration, longest_wait: Duration) -> Self {
        Self(
            time_limit
                .saturating_add(longest_wait)
                .saturating_add(RESULT_MARGIN),
        )
    }
}

/// What the limit of a result adds to the times of its lane (PRF-4.4).
const RESULT_MARGIN: Duration = Duration::from_secs(5);

impl OutboundCall {
    /// Every outbound call, once each, a result with no time in its lane.
    pub const ALL: [OutboundCall; 12] = [
        OutboundCall::StorageRead,
        OutboundCall::StorageCreate,
        OutboundCall::StorageDelete,
        OutboundCall::StorageList,
        OutboundCall::StorageTokenService,
        OutboundCall::StorageRoleEndpoint,
        OutboundCall::IdentityProvider,
        OutboundCall::TelemetryExport,
        OutboundCall::Probe,
        OutboundCall::Accipiter,
        OutboundCall::AccipiterReceiptKeys,
        OutboundCall::AccipiterResult(ResultTimeLimit::of_lane(Duration::ZERO, Duration::ZERO)),
    ];

    /// The time limit of the call, from its start to the last byte of its answer (PRF-4.1,
    /// PRF-4.3, PRF-4.4, PRF-4.8, PRF-4.9, PRF-4.14, PRF-4.15, PRF-4.16, REL-4.2).
    #[must_use]
    pub const fn time_limit(self) -> Duration {
        match self {
            OutboundCall::StorageRead
            | OutboundCall::StorageCreate
            | OutboundCall::StorageDelete
            | OutboundCall::StorageTokenService
            | OutboundCall::IdentityProvider
            | OutboundCall::TelemetryExport
            | OutboundCall::Accipiter
            | OutboundCall::AccipiterReceiptKeys => Duration::from_secs(5),
            OutboundCall::AccipiterResult(ResultTimeLimit(limit)) => limit,
            // Below the 5 s of REL-4.2, which the start and the end of the command count in.
            OutboundCall::Probe => Duration::from_secs(4),
            OutboundCall::StorageList => Duration::from_secs(10),
            OutboundCall::StorageRoleEndpoint => Duration::from_secs(2),
        }
    }
}
