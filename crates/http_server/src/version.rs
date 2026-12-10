//! The version of a release of Ceyx, which says from when a route is served (CON-26.7).

use std::fmt;

/// A version of Ceyx, `MAJOR.MINOR.PATCH`, ordered by major, then minor, then patch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ReleaseVersion {
    /// The major version.
    pub major: u16,
    /// The minor version.
    pub minor: u16,
    /// The patch version.
    pub patch: u16,
}

impl ReleaseVersion {
    /// The version `major.minor.patch`.
    #[must_use]
    pub const fn new(major: u16, minor: u16, patch: u16) -> Self {
        Self {
            major,
            minor,
            patch,
        }
    }
}

impl fmt::Display for ReleaseVersion {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// The version of this build of Ceyx.
pub const CURRENT_VERSION: ReleaseVersion = ReleaseVersion::new(0, 1, 0);
