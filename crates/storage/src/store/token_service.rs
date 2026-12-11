//! The address of the token service of a web identity (CFG-5.14).

use ceyx_contracts::error::Failure;

/// The scheme the token service is called with.
const HTTPS: &str = "https://";

/// The address of the token service: `https://sts.<region>.amazonaws.com` by default, `https`
/// only (CFG-5.14).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TokenServiceAddress(String);

impl TokenServiceAddress {
    /// The default address of `region`: `https://sts.<region>.amazonaws.com`.
    ///
    /// # Errors
    ///
    /// `CYX_INTERNAL` when the address of `region` has no host: a defect of the caller.
    pub fn for_region(region: &str) -> Result<Self, Failure> {
        Self::new(&format!("{HTTPS}sts.{region}.amazonaws.com"))
    }

    /// The address `address`.
    ///
    /// # Errors
    ///
    /// `CYX_INTERNAL` when its scheme is not `https` or it has no host: until the
    /// configuration checks it, a wrong address is a defect of the caller.
    pub fn new(address: &str) -> Result<Self, Failure> {
        let rest = address.strip_prefix(HTTPS).ok_or_else(Failure::internal)?;
        Self::with_host(address, rest)
    }

    /// An address of plain `http`, for the local token service of the tests.
    #[cfg(test)]
    pub(super) fn plain_for_tests(address: &str) -> Result<Self, Failure> {
        let rest = address
            .strip_prefix("http://")
            .ok_or_else(Failure::internal)?;
        Self::with_host(address, rest)
    }

    /// `address` when `rest`, what follows its scheme, starts with a host.
    fn with_host(address: &str, rest: &str) -> Result<Self, Failure> {
        let host_ends = rest.find(['/', '?', '#']).unwrap_or(rest.len());
        let host = &rest[..host_ends];
        if host.is_empty() || host.contains(['@', ' ']) {
            return Err(Failure::internal());
        }
        Ok(Self(address.to_owned()))
    }

    /// The address.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
