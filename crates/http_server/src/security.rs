//! The headers every answer carries (ADM-8.4) and the content security policy of each kind of
//! answer (ADM-8.9).

/// The content security policy of an answer, by its kind (ADM-8.9). The page of a public link
/// (0.15.0) and the files of a piece (0.16.0) come with their versions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContentPolicy {
    /// The application and every answer in JSON; every answer that is not a file.
    Application,
    /// A file that is not the application: an image, a tile, a glyph, a typeface, a script or
    /// a style sheet.
    File,
}

/// The policy of the application and of every answer in JSON (ADM-8.9).
const APPLICATION_POLICY: &str = "default-src 'none'; script-src 'self'; worker-src 'self'; \
     style-src 'self'; style-src-attr 'unsafe-inline'; img-src 'self'; font-src 'self'; \
     connect-src 'self'; frame-src 'self'; manifest-src 'self'; frame-ancestors 'none'; \
     base-uri 'none'; form-action 'self'; object-src 'none'; require-trusted-types-for 'script'";

/// The policy of any other file (ADM-8.9).
const FILE_POLICY: &str = "default-src 'none'; frame-ancestors 'none'";

/// The headers of ADM-8.4 other than the policy, in the order of its table after it.
const FIXED_HEADERS: [(&str, &str); 6] = [
    ("X-Content-Type-Options", "nosniff"),
    ("Referrer-Policy", "no-referrer"),
    (
        "Permissions-Policy",
        "accelerometer=(), camera=(), geolocation=(), gyroscope=(), magnetometer=(), \
         microphone=(), payment=(), usb=(), fullscreen=(self), clipboard-write=(self)",
    ),
    ("Cross-Origin-Opener-Policy", "same-origin"),
    ("Cross-Origin-Resource-Policy", "same-origin"),
    ("Strict-Transport-Security", STRICT_TRANSPORT),
];

/// The value of `Strict-Transport-Security` (ADM-8.4).
const STRICT_TRANSPORT: &str = "max-age=63072000; includeSubDomains";

/// The header of the content security policy.
const POLICY_HEADER: &str = "Content-Security-Policy";

impl ContentPolicy {
    /// The text of the policy (ADM-8.9).
    #[must_use]
    pub const fn text(self) -> &'static str {
        match self {
            Self::Application => APPLICATION_POLICY,
            Self::File => FILE_POLICY,
        }
    }
}

/// The seven header lines of ADM-8.4 for an answer of `policy`: the policy first, then the
/// others.
pub(crate) fn security_headers(policy: ContentPolicy) -> Vec<(String, String)> {
    std::iter::once((POLICY_HEADER, policy.text()))
        .chain(FIXED_HEADERS)
        .map(|(name, value)| (name.to_owned(), value.to_owned()))
        .collect()
}
