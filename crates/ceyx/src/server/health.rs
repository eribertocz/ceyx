//! What Health reads of the server (CON-67.5, ADM-3.12), each part when the route is asked: the
//! last read of each identity provider, whether Accipiter is ready now, the state of storage and its last proof, the servers alive, the age of the
//! last round of the feeds, the damage the reads of this server found and its limits. No figure,
//! token or value is among them (PRI-14, PRI-15).

use std::time::Duration;

use ceyx_clock_and_randomness::{MonotonicInstant, WallTime};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{
    HealthAccipiterState, HealthIdentityProviderState, HealthStorageState, Identity, Instant,
};
use ceyx_http_server::CURRENT_VERSION;
use ceyx_storage::feed::Version;
use ceyx_storage::sequence::{SequenceName, StepNumber, read_step};
use ceyx_web_door::admin::{
    AccipiterObserved, DamageFound, HealthFuture, HealthPorts, Observed, ProviderObserved,
    ServerAlive,
};

use super::fail_closed::object_of;
use super::handlers::ServerPorts;
use super::index_start::is_corrupt;
use super::shared::Shared;

/// The start of an identity, before its hexadecimal digits.
const IDENTITY_PREFIX: &str = "sha256:";

/// The sequence read to see whether storage answers (STO-2.3).
const REGISTRY: &str = "registry";

impl HealthPorts for ServerPorts {
    fn observed(&self) -> HealthFuture<'_> {
        Box::pin(observed(self.0))
    }
}

/// What the server observes now.
///
/// # Errors
///
/// [`Failure::internal`] for an instant outside the years Ceyx writes.
async fn observed(shared: &Shared) -> Result<Observed, Failure> {
    let now = shared.clock.monotonic();
    let proved = shared.proving.last();
    let age = shared
        .last_complete_round()
        .and_then(|started| now.duration_since(started))
        .unwrap_or_default();
    Ok(Observed {
        identity_providers: identity_providers(shared, proved.at)?,
        accipiter: accipiter(shared).await?,
        storage: (
            storage_state(shared).await?,
            instant(proved.at)?,
            rounded_seconds(proved.clock_offset),
        ),
        read_only: shared.proving.is_read_only(),
        servers: servers(shared)?,
        feeds_lag_seconds: age.as_secs(),
        damage: damage(shared, now)?,
        limits: (
            shared.library.settings.requests_per_minute,
            u64::from(shared.alive.count(now).get()),
        ),
    })
}

/// Accipiter, asked now whether it is ready; `None` when the configuration names none.
///
/// # Errors
///
/// [`Failure::internal`] for an instant outside the years Ceyx writes.
async fn accipiter(shared: &Shared) -> Result<Option<AccipiterObserved>, Failure> {
    let state = &shared.viewing;
    if !state.has_accipiter() {
        return Ok(None);
    }
    let is_ready = state.accipiter().ready().await.outcome.is_ok();
    let version = state.version();
    Ok(Some(AccipiterObserved {
        state: if is_ready {
            HealthAccipiterState::Reachable
        } else {
            HealthAccipiterState::Unreachable
        },
        checked_at: instant(shared.clock.wall_time())?,
        supported: is_accipiter_supported(&version),
        version,
    }))
}

/// The identity provider of each issuer entry, in their order (REL-5.8): the last read of its
/// discovery document, or unreachable at `proved_at`, when the server started, before the first.
///
/// # Errors
///
/// [`Failure::internal`] for an instant outside the years Ceyx writes.
fn identity_providers(
    shared: &Shared,
    proved_at: WallTime,
) -> Result<Vec<ProviderObserved>, Failure> {
    let entries = shared.values.entries.iter().zip(&shared.values.names);
    entries
        .zip(shared.issuers.iter())
        .map(|((entry, name), known)| {
            let (reached, checked_at) = known.last_read().unwrap_or((false, proved_at));
            Ok(ProviderObserved {
                id: entry.attempts.entry.clone(),
                name: name.clone(),
                state: if reached {
                    HealthIdentityProviderState::Reachable
                } else {
                    HealthIdentityProviderState::Unreachable
                },
                checked_at: instant(checked_at)?,
            })
        })
        .collect()
}

/// What the reads of this server found damaged, a feed it cannot follow named by the step it
/// stands at (STO-5.17, CON-67.5).
///
/// # Errors
///
/// [`Failure::internal`] for an instant outside the years Ceyx writes.
fn damage(shared: &Shared, now: MonotonicInstant) -> Result<Vec<DamageFound>, Failure> {
    let mut damage = shared.store.damage();
    let feeds = shared.library.following.stopped();
    damage.retain(|found| {
        feeds
            .iter()
            .all(|feed| feed.place.sequence.as_str() != found.sequence)
    });
    for feed in feeds {
        let stood = now.duration_since(feed.since).unwrap_or_default();
        let since = shared.clock.wall_time().unix_nanoseconds()
            - i128::try_from(stood.as_nanos()).unwrap_or_default();
        damage.push(DamageFound {
            found_at: instant(WallTime::from_unix_nanoseconds(since))?,
            sequence: object_of(&feed.place),
            finding: ErrorCode::STO_CORRUPT.as_str().to_owned(),
        });
    }
    Ok(damage)
}

/// The state of storage: unreachable when it does not answer a read now, whatever the mode; a
/// damaged step is an answer. Otherwise what the mode says (ADM-6.6).
///
/// # Errors
///
/// [`Failure::internal`] when the registry has no name, which it has.
async fn storage_state(shared: &Shared) -> Result<HealthStorageState, Failure> {
    let registry = SequenceName::new(REGISTRY)?;
    let read = read_step(shared.store, &registry, StepNumber::FIRST).await;
    Ok(match read {
        Err(failure) if !is_corrupt(&failure) => HealthStorageState::Unreachable,
        _ if shared.proving.is_read_only() => HealthStorageState::ReadOnly,
        _ => HealthStorageState::Writable,
    })
}

/// The servers alive (STO-7.5): this one by `server.name`, each other one by its feed identity.
/// This one is alive by itself, before its sign of life is read.
///
/// # Errors
///
/// [`Failure::internal`] for an instant outside the years Ceyx writes.
fn servers(shared: &Shared) -> Result<Vec<ServerAlive>, Failure> {
    let settings = &shared.library.settings;
    let own = shared.server.as_str();
    let alive = shared.library.following.alive();
    let mut servers = Vec::with_capacity(alive.len() + 1);
    if !alive.iter().any(|server| server.identity.as_str() == own) {
        servers.push(ServerAlive {
            name: settings.server_name.clone(),
            version: Version::from(CURRENT_VERSION).as_str().to_owned(),
            configuration: digits(&settings.hash),
            last_sign_of_life: instant(shared.clock.wall_time())?,
        });
    }
    for server in alive {
        let is_own = server.identity.as_str() == own;
        servers.push(ServerAlive {
            name: if is_own {
                settings.server_name.clone()
            } else {
                server.identity.as_str().to_owned()
            },
            version: server.version.as_str().to_owned(),
            configuration: digits(&server.configuration),
            last_sign_of_life: instant(server.last_sign_of_life)?,
        });
    }
    Ok(servers)
}

/// The hexadecimal digits of `identity`.
fn digits(identity: &Identity) -> String {
    let text = identity.as_str();
    text.strip_prefix(IDENTITY_PREFIX)
        .unwrap_or(text)
        .to_owned()
}

/// `time` as an instant of the contracts.
///
/// # Errors
///
/// [`Failure::internal`] when it is outside the years Ceyx writes.
fn instant(time: WallTime) -> Result<Instant, Failure> {
    time.rfc3339()
        .and_then(|text| Instant::parse(&text))
        .ok_or_else(Failure::internal)
}

/// `offset` rounded to the second (STO-4.5).
fn rounded_seconds(offset: Duration) -> i64 {
    let half = Duration::from_millis(500);
    i64::try_from(offset.saturating_add(half).as_secs()).unwrap_or(i64::MAX)
}

/// TEMPORARY until the matrix is exported.
fn is_accipiter_supported(version: &str) -> bool {
    version.starts_with("0.9.")
}
