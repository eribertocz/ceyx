//! What a request is signed with (STO-4.13): static keys, or the temporary set held
//! (STO-4.19).

/// The values a signature reads: a key identifier, a secret key and an optional session token.
pub(super) trait SigningKeys {
    /// The key identifier.
    fn key_identifier(&self) -> &str;

    /// The secret key.
    fn secret_key(&self) -> &str;

    /// The session token, sent in `x-amz-security-token`, when there is one.
    fn session_token(&self) -> Option<&str>;
}
