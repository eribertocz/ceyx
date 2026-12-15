//! The values `ceyx.capabilities` is built from: the configuration (CFG-7.19, CFG-9.1,
//! CFG-9.2) and the versions of the neighbors of Ceyx (CON-12.12).

use std::time::Duration;

use ceyx_configuration::{Configuration, KeyPath};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{CapabilitiesLanguagesLanguage, Language};

/// The longest text of a version the contract accepts.
const LONGEST_VERSION: usize = 40;

/// The versions `ceyx.capabilities` states that are not Ceyx's own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NeighborVersions {
    /// The configured version of Accipiter (ADM-4.1, CON-12.12).
    pub accipiter: String,
    /// The Unicode version of the door Text (CON-12.5, CNV-4).
    pub unicode: String,
}

/// What `ceyx.capabilities` is built from, besides the role that asks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CapabilitiesValues {
    /// How long a document may be kept: `limits.capabilities_keep` (CON-12.3).
    pub(super) keep: Duration,
    /// The versions of the neighbors.
    pub(super) versions: NeighborVersions,
    /// The language in use: `language.default` (CFG-9.1).
    pub(super) language: CapabilitiesLanguagesLanguage,
    /// The formats in use: `language.locale` (CFG-9.2).
    pub(super) locale: Language,
}

/// The key `table.key` of the configuration.
fn key(table: &str, name: &str) -> Result<KeyPath, Failure> {
    KeyPath::from_parts(table, name).ok_or_else(Failure::internal)
}

impl CapabilitiesValues {
    /// The values of `configuration`, read against the registry of this version, with
    /// `versions`.
    ///
    /// # Errors
    ///
    /// `CYX_INTERNAL` when `configuration` lacks a key whose default the registry of 0.2.0
    /// always gives, or when a version of `versions` is not `MAJOR.MINOR.PATCH`.
    pub fn read(
        configuration: &Configuration,
        versions: NeighborVersions,
    ) -> Result<Self, Failure> {
        let keep = configuration
            .duration(&key("limits", "capabilities_keep")?)
            .map(|duration| Duration::from_millis(duration.as_milliseconds()))
            .ok_or_else(Failure::internal)?;
        let language = configuration
            .choice(&key("language", "default")?)
            .and_then(CapabilitiesLanguagesLanguage::from_text)
            .ok_or_else(Failure::internal)?;
        let locale = configuration
            .choice(&key("language", "locale")?)
            .and_then(Language::parse)
            .ok_or_else(Failure::internal)?;
        if !is_version(&versions.accipiter) || !is_version(&versions.unicode) {
            return Err(Failure::internal());
        }
        Ok(Self {
            keep,
            versions,
            language,
            locale,
        })
    }
}

/// Whether `text` is a version `MAJOR.MINOR.PATCH` of at most 40 characters: three numbers,
/// none with a leading zero.
fn is_version(text: &str) -> bool {
    let is_number = |part: &str| {
        !part.is_empty()
            && part.bytes().all(|byte| byte.is_ascii_digit())
            && (part == "0" || !part.starts_with('0'))
    };
    let parts: Vec<&str> = text.split('.').collect();
    text.len() <= LONGEST_VERSION && parts.len() == 3 && parts.into_iter().all(is_number)
}
