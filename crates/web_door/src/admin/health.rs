//! `GET /admin/health`: what the area Health shows in 0.3.0, each part read when the route is
//! asked, never stored (CON-67.5, ADM-3.12).
//!
//! The servers alive and the state of the neighbors come from the server ([`HealthPorts`]);
//! the size of the index is that of the server that answers (STO-5.7); `damaged` is the count of
//! the last finished verification (STO-11.6). `configurations_differ` is true only when two
//! servers alive of one version have different hashes: two versions during an upgrade differ
//! without a fault (ADM-2.4, ADM-11.3, CFG-1.5). It holds no figure, token or value (PRI-14,
//! PRI-15).

use std::future::Future;
use std::pin::Pin;

use ceyx_contracts::document::{SafeInteger, canonical_bytes};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    HealthContract, HealthDamageItem, HealthDocument, HealthIdentityProvider,
    HealthIdentityProviderState, HealthIndex, HealthLimits, HealthServersItem, HealthStorage,
    HealthStorageState, Instant, write_health,
};
use ceyx_http_server::{Reply, ReplyBody, Status};

use super::routes::AdminRoutes;

/// The version of `ceyx.health` written (CON-67.5).
const HEALTH_VERSION: &str = "1.0.0";

/// The most damage listed, newest first (CON-67.5).
const MOST_DAMAGE: usize = 100;

/// The most servers listed (CON-67.5).
const MOST_SERVERS: usize = 64;

/// A server alive (STO-7.5), as Health lists it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServerAlive {
    /// `server.name` for the server that answers, the feed identity for each other one.
    pub name: String,
    /// Its Ceyx version, `MAJOR.MINOR.PATCH`.
    pub version: String,
    /// The hash of its configuration (STO-7.5), 64 lowercase hexadecimal digits.
    pub configuration: String,
    /// The last sign of life read from it.
    pub last_sign_of_life: Instant,
}

/// Damage a read of this server found (STO-3.1, CON-67.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DamageFound {
    /// When it was found.
    pub found_at: Instant,
    /// The name of the sequence.
    pub sequence: String,
    /// The code of the finding.
    pub finding: String,
}

/// What the server tells Health, read when the route is asked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Observed {
    /// The identity provider: whether the last read of its discovery document reached it, and
    /// when (ADM-6.1).
    pub identity_provider: (HealthIdentityProviderState, Instant),
    /// The state of storage, the last proof (STO-4.2) and the offset of the clock in whole
    /// seconds (STO-4.5).
    pub storage: (HealthStorageState, Instant, i64),
    /// Whether the server is read-only (ADM-6.6).
    pub read_only: bool,
    /// The servers alive, this one included.
    pub servers: Vec<ServerAlive>,
    /// The age of this server's feed round in whole seconds, rounded down (ADM-6.11).
    pub feeds_lag_seconds: u64,
    /// The damage this server's reads found since it started, any order.
    pub damage: Vec<DamageFound>,
    /// The requests per minute of a person (ADM-5.1) and the count of servers that share it
    /// (ADM-5.6).
    pub limits: (u64, u64),
}

/// The future of [`HealthPorts::observed`].
pub type HealthFuture<'a> = Pin<Box<dyn Future<Output = Result<Observed, Failure>> + Send + 'a>>;

/// What Health reads of the server, which the composition root gives.
pub trait HealthPorts: Send + Sync {
    /// What the server observes now.
    ///
    /// # Errors
    ///
    /// The failure of what it reads.
    fn observed(&self) -> HealthFuture<'_>;
}

impl AdminRoutes<'_, '_> {
    /// The answer of `GET /admin/health`.
    ///
    /// # Errors
    ///
    /// The failure of what Health reads; [`Failure::internal`] for a value out of the bounds of
    /// the contract.
    pub(super) async fn health_reply(&self) -> Result<Reply, Failure> {
        let observed = self.health.observed().await?;
        let entries = self.library.states()?.len();
        let memory = self.library.memory_bytes()?;
        let damaged = ceyx_maintenance::last_damaged(self.store).await?;
        let document = health_document(observed, (entries, memory), damaged)?;
        let bytes = canonical_bytes(&write_health(&document));
        Ok(Reply::new(Status::Ok, ReplyBody::Json(bytes)))
    }
}

/// `value` as an integer of the contracts.
///
/// # Errors
///
/// [`Failure::internal`] when it is above 2^53 − 1.
fn integer(value: impl TryInto<i64>) -> Result<SafeInteger, Failure> {
    value
        .try_into()
        .ok()
        .and_then(SafeInteger::new)
        .ok_or_else(Failure::internal)
}

/// Whether two servers of `servers` of one version have different hashes (ADM-2.4, CFG-1.5).
pub(super) fn configurations_differ(servers: &[ServerAlive]) -> bool {
    servers.iter().any(|server| {
        servers.iter().any(|other| {
            other.version == server.version && other.configuration != server.configuration
        })
    })
}

/// `ceyx.health` of `observed`, the index of `index` (entries, bytes) and the count `damaged` of
/// the last finished verification.
///
/// # Errors
///
/// [`Failure::internal`] for a value out of the bounds of the contract.
pub(super) fn health_document(
    observed: Observed,
    index: (usize, u64),
    damaged: Option<u64>,
) -> Result<HealthDocument, Failure> {
    let mut servers = observed.servers;
    servers.sort_by(|left, right| left.name.cmp(&right.name));
    servers.truncate(MOST_SERVERS);
    let mut damage = observed.damage;
    damage.sort_by(|left, right| right.found_at.as_str().cmp(left.found_at.as_str()));
    damage.truncate(MOST_DAMAGE);
    let (state, checked_at) = observed.identity_provider;
    let (storage_state, last_proof_at, offset) = observed.storage;
    Ok(HealthDocument {
        configurations_differ: configurations_differ(&servers),
        contract: HealthContract::CeyxHealth,
        contract_version: HEALTH_VERSION.to_owned(),
        damage: damage
            .into_iter()
            .map(|found| HealthDamageItem {
                finding: found.finding,
                found_at: found.found_at,
                sequence: found.sequence,
            })
            .collect(),
        damaged: damaged.map(integer).transpose()?,
        feeds_lag_seconds: integer(observed.feeds_lag_seconds)?,
        identity_provider: HealthIdentityProvider { checked_at, state },
        identity_providers: None,
        index: HealthIndex {
            entries: integer(index.0)?,
            memory_bytes: integer(index.1)?,
        },
        limits: HealthLimits {
            requests_per_minute: integer(observed.limits.0)?,
            servers_alive: integer(observed.limits.1)?,
        },
        read_only: observed.read_only,
        servers: servers
            .into_iter()
            .map(|server| HealthServersItem {
                configuration: server.configuration,
                last_sign_of_life: server.last_sign_of_life,
                name: server.name,
                version: server.version,
            })
            .collect(),
        storage: HealthStorage {
            clock_offset_seconds: integer(offset)?,
            last_proof_at,
            state: storage_state,
        },
    })
}
