//! Configuration (8.5, number 3): reads and checks the configuration.
//!
//! The configuration is one TOML file (CFG-1.1), read with [`read`] or [`read_file`] and
//! checked against a [`Registry`]: the closed list of keys, their kinds, bounds and defaults
//! (CFG-1.2, CFG-1.3). Every problem is a [`Finding`] `CYX_ADM_CONFIG_INVALID` at its place;
//! Ceyx does not start with a configuration it cannot honor (ADM-1.5, ADM-2.1).
//!
//! [`Registry::installation`] is the registry of 0.1.0: the tables `observability` (CFG-2.9)
//! and `storage` (CFG-5), in the forms of CFG-1.7, with the rules over several keys of
//! CFG-1.8. The other tables of CFG-2 to CFG-9 are added with the version of Ceyx that uses
//! them: [`Registry::installation_0_2_0`] is the registry of 0.2.0 and
//! [`Registry::installation_0_3_0`] that of 0.3.0, which adds the shareable groups
//! ([`ShareableGroup`], CFG-3.8), the keys that sign (CFG-3.23), and the keeping times and
//! limits of the library, and [`Registry::installation_0_4_0`] that of 0.4.0 (REL-3): one
//! listening address and port, the issuer entries ([`IssuerEntry`]), the roles by group, the
//! trusted authorities ([`TrustedAuthorities`]) and the keys that leave, each refused with the
//! key that replaces it, and [`Registry::installation_0_5_0`] that of 0.5.0: the most work a server
//! holds at once and when it refuses it (CFG-2.5 to CFG-2.8), the brake of the tokens Accipiter
//! refuses (CFG-3.18) and the recent dashboards (CFG-7.15). [`schema_text`] writes the schema of the configuration of a
//! registry (ADM-7.8).
//!
//! [`read_listening_address`] reads the two keys of `ceyx probe` alone (REL-4.2).
//!
//! A finding never holds a value that was written in the file, so it never holds a secret
//! (CFG-1.2). Secrets are references (CFG-1.4), read only by [`read_secrets`]; a
//! [`SecretValue`] is never printed. [`effective_text`] writes the effective configuration
//! without secrets (CFG-1.6).
//!
//! `toml` is used only in this crate (its door, 9.2).

pub mod brand;

mod amount;
mod check;
mod configuration;
mod duration;
mod effective;
mod finding;
mod forms;
mod installation;
mod key;
mod kind;
mod listening;
mod read;
mod registry;
mod schema;
mod secret;
mod size;

pub use configuration::Configuration;
pub use duration::Duration;
pub use effective::effective_text;
pub use finding::{ConfigurationCode, ConfigurationRefusal, Finding};
pub use forms::{Credentials, Destination, IssuerEntry, ShareableGroup};
pub use key::KeyPath;
pub use kind::{KeyDefault, KeySpec, Value, ValueKind};
pub use listening::read_listening_address;
pub use read::{read, read_file};
pub use registry::{CrossRule, Registry, RegistryError};
pub use schema::schema_text;
pub use secret::{
    ClientProofSecret, SecretReference, SecretSource, SecretValue, Secrets, SystemSecretSource,
    TrustedAuthorities, read_secrets, read_trusted_authorities,
};
pub use size::Size;

#[cfg(test)]
mod tests;
