//! The store (STO-1, STO-4): the four operations of storage on one trait, [`ObjectStore`].
//!
//! The local folder, [`LocalFolder`], implements it here. Object storage comes next on the same
//! trait: the S3 client, with its credentials and the clock part of the proof (STO-4.5). Both
//! use the same layout, names only (STO-1.6): the object `a/b/c` is the key `a/b/c` of a bucket
//! or the file `c` in the directories `a/b` of a folder. [`prove_store`] proves a store at
//! start (STO-4.2).

mod failures;
mod folder;
mod folder_files;
mod folder_start;
mod name;
mod network_share;
mod proof;
mod temporary_name;

use std::future::Future;
use std::pin::Pin;

use ceyx_contracts::error::Failure;

pub use folder::{FolderUse, LocalFolder};
pub use name::ObjectName;
pub use proof::prove_store;

/// The answer of a create (STO-4.1, STO-4.12).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CreateOutcome {
    /// The object did not exist and now holds the body.
    Created,
    /// The object existed; it was not changed.
    Exists,
    /// The store gave no clear answer (STO-3.8). A local folder never answers it.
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
}

#[cfg(test)]
mod tests;
