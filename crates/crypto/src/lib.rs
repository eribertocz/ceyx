//! Crypto (8.5, number 7): the door of the one cryptographic library, `aws-lc-rs` (ENG-7.2).
//!
//! No other crate uses the library, and Ceyx writes no cryptographic primitive of its own: every
//! hash, encryption and random byte comes from it. The door offers:
//!
//! - [`sha256`], the SHA-256 of bytes;
//! - [`hmac_sha256`], the HMAC-SHA256 of a message under a key, for the signature of storage
//!   requests (STO-4.13);
//! - [`SystemRandomness`], the only real source of random bytes behind the port
//!   [`Randomness`](ceyx_clock_and_randomness::Randomness) (ENG-4.2);
//! - [`seal`] and [`open`] with a [`SealingKey`], the AES-256-GCM sealing of a stored step, with
//!   a random 96-bit nonce and associated data (SGN-4.2, STO-7.6).
//!
//! Nothing here logs, prints or puts into an error a key, a nonce, a plaintext or associated
//! data (ENG-3.10).

mod digest;
mod hmac;
mod sealing;
mod system_randomness;

pub use digest::sha256;
pub use hmac::hmac_sha256;
pub use sealing::{NotOpened, SealingKey, open, seal};
pub use system_randomness::SystemRandomness;

#[cfg(test)]
mod tests;
