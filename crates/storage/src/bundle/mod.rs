//! The browser files of every version alive, stored in storage (STO-11.7, CON-59, CON-60).
//!
//! At start and before it serves, a server writes each file of its browser application as
//! content, then the `ceyx.bundle_files` that names them by path, then, unless `bundles` holds
//! its version with those files and no `last_seen`, the next step of `bundles` with them
//! ([`store_application`], CON-59.3). Any server reads `bundles` ([`read_bundles`]) and the
//! files of a version ([`read_files`], [`read_file`]) to serve the hashed files of every
//! version stored (ADM-11.1). The cleaning work writes the next step of `bundles`
//! ([`write_bundles`]) when a version has no server alive or is past its keeping.
//!
//! Each document is written in contract version 1.0.0, which every server of 0.2.0 and 0.3.0
//! reads: the oldest version every server alive reads (STO-11.7, CON-1.4).
//!
//! Nothing here logs a step, a body or a file.

mod body;
mod sequence;

pub use sequence::{
    HeldBundles, read_bundles, read_file, read_files, store_application, versions_at, write_bundles,
};

use ceyx_contracts::generated::Instant;
use ceyx_http_server::ReleaseVersion;

use crate::sequence::ContentName;

/// The name of the sequence of the bundles (STO-2.3).
pub const BUNDLES_SEQUENCE: &str = "bundles";

/// The most files of one version (CON-60.2).
pub const MOST_FILES: usize = 10_000;

/// The most bytes of one file of the browser application read back: the most of a content
/// object (STO-4.12).
pub const MOST_FILE_BYTES: u64 = 2_000_000;

/// A Ceyx version, `MAJOR.MINOR.PATCH`, ordered as versions are.
pub type Version = ReleaseVersion;

/// The version written `text`, `MAJOR.MINOR.PATCH`, each part a decimal without a leading
/// zero, or `None`.
#[must_use]
pub fn parse_version(text: &str) -> Option<Version> {
    let mut parts = text.split('.').map(|part| {
        let plain = !part.is_empty()
            && part.bytes().all(|byte| byte.is_ascii_digit())
            && (part == "0" || !part.starts_with('0'));
        plain.then(|| part.parse::<u16>().ok()).flatten()
    });
    let version = Version::new(parts.next()??, parts.next()??, parts.next()??);
    parts.next().is_none().then_some(version)
}

/// A file of a browser application, by the path it is served at (ADM-8.7), and its content.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoredFile {
    /// The path, such as `assets/index-1a2b3c.js`.
    pub path: String,
    /// The content name of its bytes.
    pub content: ContentName,
}

/// A version whose browser application is stored (CON-59.2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoredVersion {
    /// The version.
    pub version: Version,
    /// The content name of its `ceyx.bundle_files`.
    pub files: ContentName,
    /// When the cleaning turn last found none of its servers alive.
    pub last_seen: Option<Instant>,
}

#[cfg(test)]
mod tests;
