//! Crypto (8.5, number 7): the door of the one cryptographic library, `aws-lc-rs` (ENG-7.2).
//!
//! No other crate uses the library, and Ceyx writes no cryptographic primitive of its own: every
//! hash, encryption and random byte comes from it. The door offers:
//!
//! - [`sha256`], the SHA-256 of bytes;
//! - [`hmac_sha256`], the HMAC-SHA256 of a message under a key, for the signature of storage
//!   requests (STO-4.13);
//! - [`DerivationSalt`], the bytes HKDF-SHA-512 derives, for the public fingerprint of a result
//!   (RCT-2.3);
//! - [`SystemRandomness`], the only real source of random bytes behind the port
//!   [`Randomness`](ceyx_clock_and_randomness::Randomness) (ENG-4.2);
//! - [`seal`] and [`open`] with a [`SealingKey`], the AES-256-GCM sealing of a stored step, with
//!   a random 96-bit nonce and associated data (SGN-4.2, STO-7.6);
//! - [`JsonWebKeySet`], the signing keys of an issuer (RSA, P-256, Ed25519), and
//!   [`verify_compact_jws`], the verification of a JWS signed with `RS256`, `PS256`, `ES256` or
//!   `EdDSA` with the key found by `kid` (SGN-3.10, SGN-3.11);
//! - [`ClientKey`] and [`client_assertion`], the client assertion of `private_key_jwt`
//!   (SGN-2.12);
//! - [`SigningKey`], [`public_key_set`] and [`sign_compact_jws`], the keys with which Ceyx signs
//!   (`EdDSA` or `ES256`), read from PKCS #8 or from hexadecimal digits (REL-3.6), their key set and the JWS of what they sign (SGN-11.1, CON-15.12).
//!
//! Nothing here logs, prints or puts into an error a key, a nonce, a plaintext, associated
//! data, a token or an assertion (ENG-3.10).

mod base64url;
mod client_assertion;
mod client_key;
mod digest;
mod hmac;
mod json_web_key;
mod json_web_key_set;
mod jws;
mod jws_signing;
mod key_derivation;
mod sealing;
mod signature_algorithm;
mod signing_key;
mod system_randomness;

pub use client_assertion::{ClientAssertion, client_assertion};
pub use client_key::{ClientKey, KeyNotAccepted};
pub use digest::sha256;
pub use hmac::hmac_sha256;
pub use json_web_key_set::{JsonWebKeySet, NotAKeySet};
pub use jws::{JwsRefusal, VerifiedJws, verify_compact_jws};
pub use jws_signing::{SignedContent, sign_compact_jws};
pub use key_derivation::{DerivationSalt, NotDerived};
pub use sealing::{NotOpened, SealingKey, open, seal};
pub use signature_algorithm::SignatureAlgorithm;
pub use signing_key::{SigningKey, public_key_set};
pub use system_randomness::SystemRandomness;

#[cfg(test)]
mod tests;
