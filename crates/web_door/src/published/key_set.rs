//! The key set of `GET /.well-known/ceyx-keys` (SGN-11, CON-27.3): the public key of each key of
//! `keys.signing`, in the order of the configuration. While a key is replaced, the configuration
//! lists both: the new one is published before it signs, and the old one stays until nothing
//! signed with it is kept (SGN-11.2, CFG-6.1).

use ceyx_contracts::document::canonical_bytes;
use ceyx_crypto::{SigningKey, public_key_set};
use ceyx_http_server::{Caching, Reply, ReplyBody, Status};

/// The key set of the server, as a JWK Set in canonical form.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeySet(Vec<u8>);

impl KeySet {
    /// The key set of `keys`, in their order: each the JWK of its public key only, with `kid`,
    /// `alg` and `use` `sig` (CON-27.3).
    #[must_use]
    pub fn new(keys: &[SigningKey]) -> Self {
        Self(canonical_bytes(&public_key_set(keys)))
    }

    /// The answer of `GET /.well-known/ceyx-keys`: the key set, revalidated at every use, so
    /// that a key added is seen at once.
    pub(crate) fn reply(&self) -> Reply {
        Reply::new(Status::Ok, ReplyBody::Json(self.0.clone())).with_caching(Caching::Revalidate)
    }
}

impl Default for KeySet {
    fn default() -> Self {
        Self::new(&[])
    }
}
