//! The store (STO-1, STO-4): the four operations of storage on one trait, [`ObjectStore`].
//!
//! Two stores implement it: the local folder, [`LocalFolder`], and S3-compatible object
//! storage, [`S3Store`], with its [`S3Location`] and a [`CredentialSource`]: [`StaticKeys`], a
//! [`WebIdentity`] at a [`TokenServiceAddress`], or an [`InstanceRole`], whose temporary sets
//! it renews before they expire (STO-4.7, STO-4.19). The S3 client is written
//! here (technology 9.3.2): its signature (STO-4.13), its retries (PRF-5.7), its reader of the
//! XML of a list (STO-4.18) and the clock part of the proof ([`S3Store::check_clock`],
//! STO-4.5). Both use the same layout, names only (STO-1.6): the object `a/b/c` is the key
//! `a/b/c` of a bucket, after its prefix, or the file `c` in the directories `a/b` of a folder.
//! [`prove_store`] proves a store at start (STO-4.2); a running server proves it again with its
//! [`StoreProof`], and its [`GuardedStore`] refuses every write while that proof fails (ADM-6.6).
//! A store that reaches storage counts each of its requests in its [`StoreTelemetry`].

mod credential_source;
mod failures;
mod folder;
mod folder_files;
mod folder_start;
mod held_credentials;
mod instance_metadata;
mod instance_role;
mod list_page;
mod name;
mod named_store;
mod network_share;
mod opened_proof;
mod proof;
mod read_only;
mod retry_budget;
mod role_address;
mod role_answer;
mod s3_clock;
mod s3_location;
mod s3_request;
mod s3_store;
mod s3_time;
mod signature;
mod signing_keys;
mod static_keys;
mod store_opening;
mod telemetry;
mod temporary_name;
mod temporary_set;
mod token_file;
mod token_service;
mod web_identity;
mod web_identity_answer;
mod xml_reader;

use std::future::Future;
use std::pin::Pin;

use ceyx_contracts::error::Failure;
pub(crate) use failures::{corrupt, unavailable};

pub use credential_source::CredentialSource;
pub use folder::{FolderUse, LocalFolder};
pub use instance_role::InstanceRole;
pub use name::ObjectName;
pub use named_store::{NamedStore, ObjectStorage, named_store};
pub use proof::prove_store;
pub use read_only::{
    GuardedStore, Mode, ProofFuture, ReadOnlyReason, StoreProof, StoreProved, is_read_only,
};
pub use s3_location::{Addressing, S3Location};
pub use s3_store::S3Store;
pub use static_keys::StaticKeys;
pub use store_opening::StoreOpening;
pub use telemetry::StoreTelemetry;
pub use token_service::TokenServiceAddress;
pub use web_identity::WebIdentity;

/// The answer of a create (STO-4.1, STO-4.12).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CreateOutcome {
    /// The object did not exist and now holds the body.
    Created,
    /// The object existed; it was not changed.
    Exists,
    /// The store gave no clear answer (STO-3.8). A local folder answers it only when a step after
    /// the link fails (STO-4.9).
    Unclear,
}

/// The answer of a read (STO-4.1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReadOutcome {
    /// The object, whole.
    Found(Vec<u8>),
    /// No object has the name.
    Absent,
}

/// The future of an operation of a store.
pub type StoreFuture<'a, T> = Pin<Box<dyn Future<Output = Result<T, Failure>> + Send + 'a>>;

/// The four operations of storage (STO-1.1). Every failure is `CYX_STO_UNAVAILABLE`,
/// `CYX_STO_CORRUPT` or `CYX_INTERNAL`.
pub trait ObjectStore: Send + Sync {
    /// Writes `body` under `name` when no object has it (STO-4.1).
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome>;

    /// Reads the object `name`. An object larger than `maximum_bytes` is `CYX_STO_CORRUPT`
    /// (STO-4.12).
    fn read<'a>(&'a self, name: &'a ObjectName, maximum_bytes: u64)
    -> StoreFuture<'a, ReadOutcome>;

    /// Every name that starts with `prefix`, sorted (STO-3.6). A list need not be current
    /// (STO-4.1).
    fn list<'a>(&'a self, prefix: &'a str) -> StoreFuture<'a, Vec<ObjectName>>;

    /// Deletes the object `name`; the delete of an absent name succeeds.
    fn delete<'a>(&'a self, name: &'a ObjectName) -> StoreFuture<'a, ()>;

    /// Where the store counts its requests, its conflicts and its void steps (ADM-6.4); a store
    /// over another one gives that of the other. `None` when it counts nothing.
    fn telemetry(&self) -> Option<&StoreTelemetry> {
        None
    }
}

#[cfg(test)]
mod tests;
