//! Receipt check (8.5, number 25): verifies receipt signatures and recomputes result fingerprints
//! (RCT-2).
//!
//! - [`ReceiptKeys`] and [`ReceiptByIdentifier`]: the two ports by which the published keys and
//!   the receipt of a result in `arrow` enter. This module never calls Accipiter.
//! - [`CheckReceipts`]: checks a result in `json` at once, and one in `arrow` as it passes
//!   ([`StreamCheck`]).
//! - [`ReceiptChecker`]: the check itself, with the keys of a [`ReceiptKeyring`], which a server has
//!   one of, and the [`FingerprintWorkers`] of the interactive work or of the exports.
//! - [`VerifiedReceipt`]: a receipt that was verified. Only this module makes one, so that no
//!   figure is shown without it (PRI-4).
//! - [`ReceiptRefusal`]: the only ways a check fails.

mod check;
mod checker;
mod civil;
mod document;
mod fingerprint;
mod instant;
mod keyring;
mod ports;
mod published_keys;
mod receipt;
mod refusal;
mod stream;
mod verified;
mod workers;

pub use check::{CheckFuture, CheckReceipts, ExpectedReceipt, ResultPart, StreamCheck};
pub use checker::ReceiptChecker;
pub use keyring::ReceiptKeyring;
pub use ports::{KeysFuture, KeysUnavailable, ReceiptByIdentifier, ReceiptFuture, ReceiptKeys};
pub use refusal::ReceiptRefusal;
pub use verified::VerifiedReceipt;
pub use workers::FingerprintWorkers;

#[cfg(test)]
mod tests;
