//! Configuration (8.5, number 3): reads and checks the configuration.
//!
//! The configuration is one TOML file (CFG-1.1), read with [`read`] or [`read_file`] and
//! checked against a [`Registry`]: the closed list of keys, their kinds, bounds and defaults
//! (CFG-1.2, CFG-1.3). Every problem is a [`Finding`] `CYX_ADM_CONFIG_INVALID` at its place;
//! Ceyx does not start with a configuration it cannot honor (ADM-1.5, ADM-2.1).
//!
//! The tables of CFG-2 to CFG-9 are added to [`Registry::installation`] with the version of
//! Ceyx that uses them; in 0.1.0 it holds none.
//!
//! A finding never holds a value that was written in the file, so it never holds a secret
//! (CFG-1.2). Secrets are references (CFG-1.4), read only by [`read_secrets`]; a
//! [`SecretValue`] is never printed. [`effective_text`] writes the effective configuration
//! without secrets (CFG-1.6).
//!
//! `toml` is used only in this crate (its door, 9.2).

mod amount;
mod check;
mod configuration;
mod duration;
mod effective;
mod finding;
mod key;
mod kind;
mod read;
mod registry;
mod secret;
mod size;

pub use configuration::Configuration;
pub use duration::Duration;
pub use effective::effective_text;
pub use finding::{ConfigurationCode, ConfigurationRefusal, Finding};
pub use key::KeyPath;
pub use kind::{KeySpec, Value, ValueKind};
pub use read::{read, read_file};
pub use registry::{CrossRule, Registry, RegistryError};
pub use secret::{
    SecretReference, SecretSource, SecretValue, Secrets, SystemSecretSource, read_secrets,
};
pub use size::Size;

#[cfg(test)]
mod tests;
