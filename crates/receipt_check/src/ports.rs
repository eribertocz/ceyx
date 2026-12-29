//! What the check of a receipt needs from outside.

use std::future::Future;
use std::pin::Pin;

use ceyx_accipiter_client::{CallFailure, CompactReceipt, RequestIdentifier};

/// The keys could not be fetched (RCT-2.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeysUnavailable;

/// The future of the published keys.
pub type KeysFuture<'a> =
    Pin<Box<dyn Future<Output = Result<Vec<u8>, KeysUnavailable>> + Send + 'a>>;

/// Reads the keys Accipiter publishes.
pub trait ReceiptKeys: Send + Sync {
    /// The document of the keys, read again at each call: when to call is of the check (RCT-2.2).
    ///
    /// # Errors
    ///
    /// [`KeysUnavailable`] when it could not be read.
    fn fetch(&self) -> KeysFuture<'_>;
}

/// The future of a receipt.
pub type ReceiptFuture<'a> =
    Pin<Box<dyn Future<Output = Result<Option<CompactReceipt>, CallFailure>> + Send + 'a>>;

/// Reads a receipt by its identifier, with the identity of the person who asked for the result
/// (RCT-2.7).
pub trait ReceiptByIdentifier: Send + Sync {
    /// The receipt of the answer `request`, `None` when there is none.
    ///
    /// # Errors
    ///
    /// The failure of the call.
    fn receipt<'a>(&'a self, request: &'a RequestIdentifier) -> ReceiptFuture<'a>;
}
