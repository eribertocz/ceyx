//! The signature algorithms of JWS that Ceyx accepts (SGN-2.3, SGN-3.10).

/// One of the four asymmetric JWS algorithms of SGN-2.3 (RFC 7518, RFC 8037). `none` and the
/// symmetric algorithms have no value here, so they can never be accepted (SGN-3.10).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SignatureAlgorithm {
    /// `RS256`: RSASSA-PKCS1-v1_5 with SHA-256.
    Rs256,
    /// `PS256`: RSASSA-PSS with SHA-256 and MGF1 with SHA-256.
    Ps256,
    /// `ES256`: ECDSA on P-256 with SHA-256.
    Es256,
    /// `EdDSA`: Ed25519 (RFC 8037).
    EdDsa,
}

impl SignatureAlgorithm {
    /// The algorithm whose JWS name is exactly `name`, or `None` for any other name: `none`, a
    /// symmetric algorithm or an algorithm Ceyx does not offer.
    ///
    /// ```
    /// use ceyx_crypto::SignatureAlgorithm;
    ///
    /// assert_eq!(SignatureAlgorithm::from_name("ES256"), Some(SignatureAlgorithm::Es256));
    /// assert_eq!(SignatureAlgorithm::from_name("none"), None);
    /// assert_eq!(SignatureAlgorithm::from_name("HS256"), None);
    /// ```
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "RS256" => Some(Self::Rs256),
            "PS256" => Some(Self::Ps256),
            "ES256" => Some(Self::Es256),
            "EdDSA" => Some(Self::EdDsa),
            _ => None,
        }
    }

    /// The JWS name of the algorithm, the value of `alg`.
    ///
    /// ```
    /// use ceyx_crypto::SignatureAlgorithm;
    ///
    /// assert_eq!(SignatureAlgorithm::EdDsa.name(), "EdDSA");
    /// ```
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Rs256 => "RS256",
            Self::Ps256 => "PS256",
            Self::Es256 => "ES256",
            Self::EdDsa => "EdDSA",
        }
    }
}
