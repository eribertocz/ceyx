//! What the server reads once from the checked configuration and its secrets: the settings of
//! sign-in, of sessions, of sign-out and of the event streams (SGN-2.3, SGN-2.4, SGN-2.10,
//! CFG-3).

use std::sync::Mutex;
use std::time::Duration;

use ceyx_configuration::{
    ClientProofSecret, Configuration, IssuerEntry, KeyPath, SecretValue, Secrets,
};
use ceyx_contracts::error::Failure;
use ceyx_crypto::SignatureAlgorithm;
use ceyx_events::SessionLifetimes;
use ceyx_sign_in::attempt::{
    AttemptSettings, ClientIdentity, ClientProof, GroupsSource, ReturnAddress, SecretText,
    StartLimits,
};
use ceyx_sign_in::session::SessionLimits;
use ceyx_sign_in::sign_out::SignOutSettings;
use ceyx_storage::session::SessionKeys;
use ceyx_web_door::sign_in::IdentitySettings;

use super::client_key::client_key;

/// The choice of `groups_from` of an issuer entry that reads the groups from the user information
/// endpoint (SGN-3.21).
const USER_INFORMATION: &str = "userinfo";

/// The place among the issuer entries of the one the server signs people in with: the first
/// (REL-3.4).
const SERVED_ENTRY: usize = 0;

/// The settings of the server, read once at start.
pub(crate) struct ServerValues {
    /// The issuer of people and Ceyx as its client (SGN-2.3, SGN-2.4).
    pub(crate) identity: IdentitySettings,
    /// The attempts of sign-in (SGN-3.2, SGN-3.3).
    pub(crate) attempts: AttemptSettings,
    /// The limits of starting a sign-in (SGN-3.19).
    pub(crate) limits: Mutex<StartLimits>,
    /// The address of the provider's sign-out (SGN-7.1).
    pub(crate) sign_out: SignOutSettings,
    /// The keys of `keys.sessions` (SGN-4.12).
    pub(crate) keys: SessionKeys,
    /// The times of a session (SGN-2.10).
    pub(crate) lifetimes: SessionLifetimes,
    /// The times a session lives, for the checks of every request (SGN-2.10, SGN-4.3).
    pub(crate) session_limits: SessionLimits,
    /// How long requests in course may finish when the server stops, `server.drain` (ADM-8.6).
    pub(crate) drain: Duration,
}

/// The key `table.name`.
///
/// # Errors
///
/// `CYX_INTERNAL` when it is not a key.
fn key(table: &str, name: &str) -> Result<KeyPath, Failure> {
    KeyPath::from_parts(table, name).ok_or_else(Failure::internal)
}

/// The duration of the key `table.name`, which the registry of 0.2.0 always gives.
///
/// # Errors
///
/// `CYX_INTERNAL` when the configuration has none.
fn duration(configuration: &Configuration, table: &str, name: &str) -> Result<Duration, Failure> {
    optional_duration(configuration, table, name)?.ok_or_else(Failure::internal)
}

/// The duration of the key `table.name`, `None` when the configuration has none: the registry
/// of 0.2.0 has no `session.wall_display_longest` (CFG-3.14).
///
/// # Errors
///
/// `CYX_INTERNAL` when `table.name` is not a key.
fn optional_duration(
    configuration: &Configuration,
    table: &str,
    name: &str,
) -> Result<Option<Duration>, Failure> {
    Ok(configuration
        .duration(&key(table, name)?)
        .map(|duration| Duration::from_millis(duration.as_milliseconds())))
}

/// The number of the key `sign_in.name`, a count.
///
/// # Errors
///
/// `CYX_INTERNAL` when the configuration has none, or it is not a count.
fn count(configuration: &Configuration, name: &str) -> Result<usize, Failure> {
    configuration
        .integer(&key("sign_in", name)?)
        .and_then(|number| usize::try_from(number).ok())
        .ok_or_else(Failure::internal)
}

impl ServerValues {
    /// The settings of `configuration` and `secrets`, both checked.
    ///
    /// # Errors
    ///
    /// `CYX_INTERNAL` when a key the registry of 0.4.0 requires or gives a default is missing,
    /// or a secret is not in the form its key checked.
    pub(crate) fn read(configuration: &Configuration, secrets: &Secrets) -> Result<Self, Failure> {
        let address = configuration
            .address(&key("server", "address")?)
            .ok_or_else(Failure::internal)?;
        let entry = configuration
            .issuers()
            .nth(SERVED_ENTRY)
            .ok_or_else(Failure::internal)?;
        Ok(Self {
            identity: identity(entry, secrets)?,
            attempts: AttemptSettings {
                return_address: ReturnAddress::of_server(address),
                life: duration(configuration, "sign_in", "attempt_life")?,
            },
            limits: Mutex::new(StartLimits::new(
                count(configuration, "starts_per_address")?,
                count(configuration, "pending_attempts")?,
            )),
            sign_out: SignOutSettings {
                client_id: entry.client_id().to_owned(),
                public_address: address.to_owned(),
                accepts_logout_hint: entry.accepts_logout_hint(),
            },
            keys: session_keys(secrets)?,
            lifetimes: SessionLifetimes {
                idle: duration(configuration, "session", "idle")?,
                longest: duration(configuration, "session", "longest")?,
                warn_idle: duration(configuration, "session", "warn_idle")?,
                warn_longest: duration(configuration, "session", "warn_longest")?,
            },
            session_limits: SessionLimits {
                idle: duration(configuration, "session", "idle")?,
                longest: duration(configuration, "session", "longest")?,
                screen_longest: optional_duration(
                    configuration,
                    "session",
                    "wall_display_longest",
                )?,
            },
            drain: duration(configuration, "server", "drain")?,
        })
    }
}

/// The settings of the issuer of people `entry`, the served one, Ceyx proved by its client secret
/// or its client key.
///
/// # Errors
///
/// `CYX_INTERNAL` when `secrets` hold no proof or an algorithm is not one Crypto knows, which the
/// configuration refuses before a server starts.
fn identity(entry: &IssuerEntry, secrets: &Secrets) -> Result<IdentitySettings, Failure> {
    let proof = match secrets.client_proof(SERVED_ENTRY) {
        Some(ClientProofSecret::Secret(secret)) => ClientProof::Secret(SecretText::new(
            String::from_utf8(secret.expose().to_vec()).map_err(|_| Failure::internal())?,
        )),
        Some(ClientProofSecret::Key(key)) => ClientProof::Key(client_key(key.expose())?),
        None => return Err(Failure::internal()),
    };
    let algorithms = entry
        .algorithms()
        .iter()
        .map(|name| SignatureAlgorithm::from_name(name))
        .collect::<Option<Vec<_>>>()
        .ok_or_else(Failure::internal)?;
    let groups_from = if entry.groups_from() == USER_INFORMATION {
        GroupsSource::UserInformation
    } else {
        GroupsSource::IdToken
    };
    Ok(IdentitySettings {
        issuer: entry.issuer().to_owned(),
        client: ClientIdentity::new(entry.client_id().to_owned(), proof),
        algorithms,
        groups_from,
        groups_claim: entry.groups_claim().to_owned(),
    })
}

/// The keys of `keys.sessions`, the first first (SGN-4.12).
///
/// # Errors
///
/// `CYX_INTERNAL` when there is none or one is not of its form.
fn session_keys(secrets: &Secrets) -> Result<SessionKeys, Failure> {
    let values = secrets
        .list(&key("keys", "sessions")?)
        .ok_or_else(Failure::internal)?;
    let bytes: Vec<&[u8]> = values.iter().map(SecretValue::expose).collect();
    SessionKeys::from_configured(&bytes)
}
