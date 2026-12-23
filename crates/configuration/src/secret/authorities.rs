//! The trusted authorities of `server.trusted_authorities` (REL-3.3): the certificates Ceyx
//! trusts in its calls besides those of the platform. They are read in the step `secrets`.

use std::fmt;
use std::path::Path;

use super::SecretSource;
use super::form::certificates;
use crate::configuration::Configuration;
use crate::finding::{ConfigurationCode, ConfigurationRefusal, Finding};
use crate::key::KeyPath;

/// The table and the key of the trusted authorities.
const TRUSTED_AUTHORITIES: (&str, &str) = ("server", "trusted_authorities");
/// The largest file of trusted authorities, in bytes: 1 MiB (REL-3.3).
const LARGEST_FILE: usize = 1_024 * 1_024;
/// The most certificates of the file (REL-3.3).
const MOST_CERTIFICATES: usize = 200;

/// The authorities Ceyx trusts in every call it makes, besides those of the platform (REL-3.3):
/// none by default. Its `Debug` writes how many there are.
///
/// ```
/// use ceyx_configuration::TrustedAuthorities;
///
/// let none = TrustedAuthorities::default();
/// assert_eq!(none.certificates().count(), 0);
/// assert_eq!(format!("{none:?}"), "TrustedAuthorities(0)");
/// ```
#[derive(Clone, Default, PartialEq, Eq)]
pub struct TrustedAuthorities(Vec<Vec<u8>>);

impl TrustedAuthorities {
    /// The certificate of each authority, as DER, in the order of the file.
    ///
    /// ```
    /// let none = ceyx_configuration::TrustedAuthorities::default();
    /// assert!(none.certificates().next().is_none());
    /// ```
    pub fn certificates(&self) -> impl Iterator<Item = &[u8]> {
        self.0.iter().map(Vec::as_slice)
    }

    /// The finding `CYX_ADM_CONFIG_INVALID` at `server.trusted_authorities`, with `accepted`
    /// empty: the certificate of an authority is not one a call can trust (REL-3.3).
    ///
    /// ```
    /// use ceyx_configuration::TrustedAuthorities;
    ///
    /// let finding = TrustedAuthorities::refused();
    /// assert_eq!(finding.place(), "/server/trusted_authorities");
    /// ```
    #[must_use]
    pub fn refused() -> Finding {
        finding(ConfigurationCode::ConfigInvalid)
    }
}

impl fmt::Debug for TrustedAuthorities {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "TrustedAuthorities({})", self.0.len())
    }
}

/// Reads the trusted authorities `configuration` names from `source`, none when it names none:
/// a PEM file of 1 to 200 `CERTIFICATE` blocks, at most 1 MiB, one final line end apart
/// (REL-3.3). [`read_secrets`](super::read_secrets) reads them too; this reads them when another
/// secret fails.
///
/// ```
/// use ceyx_configuration::{Registry, SystemSecretSource, read, read_trusted_authorities};
///
/// let folder = if cfg!(windows) { "C:\\ceyx" } else { "/srv/ceyx" };
/// let file = format!("[storage]\nfolder = '{folder}'\n");
/// let configuration = read(&file, &Registry::installation()).unwrap();
/// let trusted = read_trusted_authorities(&configuration, &SystemSecretSource).unwrap();
/// assert_eq!(trusted.certificates().count(), 0);
/// ```
///
/// # Errors
///
/// One finding at `server.trusted_authorities`, with `accepted` empty:
/// `CYX_ADM_SECRET_UNREADABLE` when the file cannot be read, `CYX_ADM_CONFIG_INVALID` when it
/// fails its form.
pub fn read_trusted_authorities(
    configuration: &Configuration,
    source: &dyn SecretSource,
) -> Result<TrustedAuthorities, ConfigurationRefusal> {
    match configuration.path(&key()) {
        None => Ok(TrustedAuthorities::default()),
        Some(path) => {
            read_file(path, source).map_err(|code| ConfigurationRefusal::single(finding(code)))
        }
    }
}

/// The authorities of the file at `path`, read from `source`.
///
/// # Errors
///
/// The code of what is wrong with the file.
fn read_file(
    path: &Path,
    source: &dyn SecretSource,
) -> Result<TrustedAuthorities, ConfigurationCode> {
    let bytes = source
        .read_file(path)
        .ok_or(ConfigurationCode::SecretUnreadable)?;
    let value = super::without_final_line_end(bytes);
    certificates(&value, LARGEST_FILE, MOST_CERTIFICATES)
        .map(TrustedAuthorities)
        .ok_or(ConfigurationCode::ConfigInvalid)
}

/// The key of the trusted authorities.
fn key() -> KeyPath {
    KeyPath::known(TRUSTED_AUTHORITIES.0, TRUSTED_AUTHORITIES.1)
}

/// The finding of `code` at the key of the trusted authorities.
fn finding(code: ConfigurationCode) -> Finding {
    Finding::new(code, key().pointer(), Vec::new())
}
