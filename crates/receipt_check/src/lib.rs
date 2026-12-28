//! Receipt check (8.5, number 25): verifies receipt signatures and recomputes result fingerprints
//! (RCT-2).
//!
//! - [`ReceiptKeys`] and [`ReceiptByIdentifier`]: the two ports by which the published keys and
//!   the receipt of a result in `arrow` enter. This module never calls Accipiter.
//! - [`CheckReceipts`]: checks a result in `json` at once, and one in `arrow` as it passes
//!   ([`StreamCheck`]).
//! - [`VerifiedReceipt`]: a receipt that was verified. Only this module makes one, so that no
//!   figure is shown without it (PRI-4).
//! - [`ReceiptRefusal`]: the only two ways a check fails.

mod check;
mod ports;
mod refusal;
mod verified;

pub use check::{CheckFuture, CheckReceipts, ExpectedReceipt, StreamCheck};
pub use ports::{KeysFuture, KeysUnavailable, ReceiptByIdentifier, ReceiptFuture, ReceiptKeys};
pub use refusal::ReceiptRefusal;
pub use verified::VerifiedReceipt;

#[cfg(test)]
mod tests;
