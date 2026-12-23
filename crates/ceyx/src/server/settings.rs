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
    AttemptSettings, ClientIdentity, ClientProof, GroupsSource, ResourceIndicator, ReturnAddress,
    SecretText, StartLimits,
};
use ceyx_sign_in::session::{ConfiguredIssuers, SessionLimits};
use ceyx_sign_in::sign_out::SignOutSettings;
use ceyx_storage::session::SessionKeys;
use ceyx_web_door::sign_in::{IdentitySettings, ProviderHolder, SignInEntry};

use super::client_key::client_key;

/// The choice of `groups_from` of an issuer entry that reads the groups from the user information
/// endpoint (SGN-3.21).
const USER_INFORMATION: &str = "userinfo";

/// The settings of the server, read once at start.
pub(crate) struct ServerValues {
    /// The issuer entries people sign in with, in the order of the configuration, each with its
    /// provider as the attempts of sign-in know it (REL-5.1, SGN-2.2).
    pub(crate) entries: Vec<SignInEntry>,
    /// The name of each entry, in the same order (REL-3.4).
    pub(crate) names: Vec<String>,
    /// The issuers of the entries, those a session may be of (REL-5.6).
    pub(crate) issuers: ConfiguredIssuers,
    /// The limits of starting a sign-in (SGN-3.19).
    pub(crate) limits: Mutex<StartLimits>,
    /// The address of the sign-out of the provider of each entry, in the same order (SGN-7.1).
    pub(crate) sign_out: Vec<SignOutSettings>,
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
        let of_every_entry = EverySignIn {
            address,
            resource: configuration
                .text(&key("accipiter", "resource")?)
                .and_then(ResourceIndicator::new),
            life: duration(configuration, "sign_in", "attempt_life")?,
        };
        let entries = configuration
            .issuers()
            .enumerate()
            .map(|(index, entry)| sign_in_entry(entry, index, secrets, &of_every_entry))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self {
            entries,
            names: configuration
                .issuers()
                .map(|entry| entry.name().to_owned())
                .collect(),
            issuers: ConfiguredIssuers::new(
                configuration
                    .issuers()
                    .map(|entry| entry.issuer().to_owned()),
            ),
            limits: Mutex::new(StartLimits::new(
                count(configuration, "starts_per_address")?,
                count(configuration, "pending_attempts")?,
            )),
            sign_out: sign_out(configuration, address),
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

/// What the address of the sign-out at the provider of each entry of `configuration` is made of,
/// for the server whose address is `address` (SGN-7.1).
fn sign_out(configuration: &Configuration, address: &str) -> Vec<SignOutSettings> {
    configuration
        .issuers()
        .map(|entry| SignOutSettings {
            issuer: entry.issuer().to_owned(),
            client_id: entry.client_id().to_owned(),
            public_address: address.to_owned(),
            accepts_logout_hint: entry.accepts_logout_hint(),
        })
        .collect()
}

/// What the sign-ins at every entry have the same.
struct EverySignIn<'a> {
    /// The public address of the server (SGN-3.3).
    address: &'a str,
    /// Accipiter, when its name is an address (SGN-5.1).
    resource: Option<ResourceIndicator>,
    /// How long an attempt is kept (SGN-3.2).
    life: Duration,
}

/// The entry `entry`, at `index` of `identity.issuers`, with what is `the_same` for every entry: its return address is `/signin/return` for the first, and
/// `/signin/return/<id>` for every other (REL-5.5).
///
/// # Errors
///
/// Those of [`identity`].
fn sign_in_entry(
    entry: &IssuerEntry,
    index: usize,
    secrets: &Secrets,
    the_same: &EverySignIn<'_>,
) -> Result<SignInEntry, Failure> {
    let return_address = if index == 0 {
        ReturnAddress::of_server(the_same.address)
    } else {
        ReturnAddress::of_entry(the_same.address, entry.id())
    };
    Ok(SignInEntry {
        identity: identity(entry, secrets.client_proof(index))?,
        attempts: AttemptSettings {
            entry: entry.id().clone(),
            return_address,
            resource: the_same.resource.clone(),
            life: the_same.life,
        },
        provider: ProviderHolder::new(),
    })
}

/// The settings of the issuer of people `entry`, Ceyx proved by `proof`, its client secret or its
/// client key.
///
/// # Errors
///
/// `CYX_INTERNAL` without a proof, or when an algorithm is not one Crypto knows, which the
/// configuration refuses before a server starts.
fn identity(
    entry: &IssuerEntry,
    proof: Option<&ClientProofSecret>,
) -> Result<IdentitySettings, Failure> {
    let proof = match proof {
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
        group_prefix: entry.group_prefix().to_owned(),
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
