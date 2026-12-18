//! What the server reads once from the checked configuration and its secrets: the settings of
//! sign-in, of sessions, of sign-out and of the event streams (SGN-2.3, SGN-2.4, SGN-2.10,
//! CFG-3).

use std::sync::Mutex;
use std::time::Duration;

use ceyx_configuration::{Configuration, KeyPath, SecretValue, Secrets, Value};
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

/// The choice of `identity.groups_from` that reads the groups from the user information
/// endpoint (SGN-3.21).
const USER_INFORMATION: &str = "userinfo";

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

/// The text of the key `table.name`.
///
/// # Errors
///
/// `CYX_INTERNAL` when the configuration has none.
fn text<'a>(configuration: &'a Configuration, table: &str, name: &str) -> Result<&'a str, Failure> {
    configuration
        .text(&key(table, name)?)
        .ok_or_else(Failure::internal)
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
    /// `CYX_INTERNAL` when a key the registry of 0.2.0 requires or gives a default is missing,
    /// or a secret is not in the form its key checked.
    pub(crate) fn read(configuration: &Configuration, secrets: &Secrets) -> Result<Self, Failure> {
        let address = configuration
            .address(&key("server", "address")?)
            .ok_or_else(Failure::internal)?;
        let client_id = text(configuration, "identity", "client_id")?.to_owned();
        Ok(Self {
            identity: identity(configuration, secrets, client_id.clone())?,
            attempts: AttemptSettings {
                return_address: ReturnAddress::of_server(address),
                life: duration(configuration, "sign_in", "attempt_life")?,
            },
            limits: Mutex::new(StartLimits::new(
                count(configuration, "starts_per_address")?,
                count(configuration, "pending_attempts")?,
            )),
            sign_out: SignOutSettings {
                client_id,
                public_address: address.to_owned(),
                accepts_logout_hint: configuration.boolean(&key("identity", "logout_hint")?)
                    == Some(true),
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

/// The settings of the issuer of people, Ceyx proved by its client secret or its client key.
///
/// # Errors
///
/// `CYX_INTERNAL` when a key is missing or the proof is not one of the two.
fn identity(
    configuration: &Configuration,
    secrets: &Secrets,
    client_id: String,
) -> Result<IdentitySettings, Failure> {
    let secret = secrets.get(&key("identity", "client_secret")?);
    let proof = match (secret, secrets.get(&key("identity", "client_key")?)) {
        (Some(secret), None) => ClientProof::Secret(SecretText::new(
            String::from_utf8(secret.expose().to_vec()).map_err(|_| Failure::internal())?,
        )),
        (None, Some(key)) => ClientProof::Key(client_key(key.expose())?),
        _ => return Err(Failure::internal()),
    };
    let algorithms = configuration
        .list(&key("identity", "algorithms")?)
        .ok_or_else(Failure::internal)?
        .iter()
        .map(|item| match item {
            Value::Choice(name) => SignatureAlgorithm::from_name(name),
            _ => None,
        })
        .collect::<Option<Vec<_>>>()
        .ok_or_else(Failure::internal)?;
    let groups_from =
        if configuration.choice(&key("identity", "groups_from")?) == Some(USER_INFORMATION) {
            GroupsSource::UserInformation
        } else {
            GroupsSource::IdToken
        };
    Ok(IdentitySettings {
        issuer: configuration
            .address(&key("identity", "issuer")?)
            .ok_or_else(Failure::internal)?
            .to_owned(),
        client: ClientIdentity::new(client_id, proof),
        algorithms,
        groups_from,
        groups_claim: text(configuration, "identity", "groups_claim")?.to_owned(),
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
