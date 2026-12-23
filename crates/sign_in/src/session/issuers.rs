//! The issuers this server signs people in with, which the issuer of every session must be one of
//! (SGN-1.4, REL-5.6).

/// The issuers of the entries of `identity.issuers`, compared by exact text (SGN-1.4).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ConfiguredIssuers(Vec<String>);

impl ConfiguredIssuers {
    /// The issuers `issuers`.
    #[must_use]
    pub fn new(issuers: impl IntoIterator<Item = String>) -> Self {
        Self(issuers.into_iter().collect())
    }

    /// Whether `issuer` is one of them, by exact text.
    #[must_use]
    pub fn holds(&self, issuer: &str) -> bool {
        self.0.iter().any(|configured| configured == issuer)
    }
}
