//! Delivery (8.5, number 20): removes what is not in the person's catalog from every document that
//! leaves and that derives from a definition (ROL-4.1, CON-1.25).
//!
//! - [`CatalogOfPerson`]: the port that gives the catalog a person sees. Delivery never asks
//!   Accipiter.
//! - [`Catalog`]: that catalog, given again here for the modules that do not use the client.
//! - [`Deliver`]: the documents as a person may receive them.

mod deliver;
mod source;

pub use ceyx_accipiter_client::Catalog;
pub use deliver::Deliver;
pub use source::{CatalogFuture, CatalogOfPerson};
