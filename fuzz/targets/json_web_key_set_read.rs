//! `JsonWebKeySet::read` of Crypto: the JWK reader of the keys of the provider (SGN-2.2).
#![no_main]

use ceyx_crypto::JsonWebKeySet;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|input: &[u8]| {
    let _ = JsonWebKeySet::read(input);
});
