//! The resources sequence (STO-2.3, CON-47): the content names of the brand of the
//! installation.
//!
//! It is the sequence [`RESOURCES_SEQUENCE`]; each step is a `state` holding a
//! `ceyx.resources` with the whole list (STO-3.10, CON-47.1). [`read_resources`] reads its state
//! and writes nothing; [`write_resources`] creates a step only when the list it would hold
//! differs from the state, after the last step read, and reads again the step another server
//! created first (STO-3.3).

mod body;
mod sequence;

pub use sequence::{ResourcesRead, read_resources, write_resources};

use crate::sequence::ContentName;

/// The name of the resources sequence (STO-2.3).
pub const RESOURCES_SEQUENCE: &str = "resources";

/// The most typeface files of a brand (CON-47.1).
pub const MOST_TYPEFACES: usize = 4;

/// The content names of the brand (CON-47.1): each logo, absent when the configuration writes
/// no such file, and the typeface files in the order of `brand.typeface`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BrandResources {
    /// The logo for light themes.
    pub logo_light: Option<ContentName>,
    /// The logo for dark themes.
    pub logo_dark: Option<ContentName>,
    /// The typeface files, 0 to [`MOST_TYPEFACES`].
    pub typefaces: Vec<ContentName>,
}

impl BrandResources {
    /// Whether `name` is one of the content names of the brand.
    #[must_use]
    pub fn holds(&self, name: &ContentName) -> bool {
        self.logo_light.as_ref() == Some(name)
            || self.logo_dark.as_ref() == Some(name)
            || self.typefaces.contains(name)
    }
}

#[cfg(test)]
mod tests;
