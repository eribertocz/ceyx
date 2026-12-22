//! The algorithm of the client key (CFG-3.25, SGN-2.12), read from its PEM text. The text and the
//! document are never printed (ENG-3.10).

use ceyx_crypto::ClientKey;

use crate::pem::private_key_document;

/// The name of the algorithm the client key `pem` signs with (`RS256`, `ES256` or `EdDSA`),
/// or `None` when `pem` holds no block of a key Crypto accepts.
pub(super) fn client_key_algorithm(pem: &[u8]) -> Option<&'static str> {
    let document = private_key_document(pem)?;
    ClientKey::from_pkcs8(&document)
        .ok()
        .map(|key| key.algorithm().name())
}
