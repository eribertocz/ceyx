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

/// The version of this build of Ceyx: that of the workspace, which every crate has.
pub const CURRENT_VERSION: ReleaseVersion = ReleaseVersion::new(
    decimal(env!("CARGO_PKG_VERSION_MAJOR")),
    decimal(env!("CARGO_PKG_VERSION_MINOR")),
    decimal(env!("CARGO_PKG_VERSION_PATCH")),
);

/// The number the decimal digits `text` write, as Cargo gives each part of a version; a number
/// over the bounds of a part stops the build.
pub(crate) const fn decimal(text: &str) -> u16 {
    let digits = text.as_bytes();
    let mut number = 0_u16;
    let mut index = 0;
    while index < digits.len() {
        number = number * 10 + (digits[index] - b'0') as u16;
        index += 1;
    }
    number
}
