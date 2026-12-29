//! Delivery (8.5, number 20): removes what is not in the person's catalog from every document that
//! leaves and that derives from a definition (ROL-4.1, CON-1.25).
//!
//! - [`Deliver`], done by [`Delivery`]: the documents as a person may receive them. What decides the
//!   figures of a panel empties it, so that a figure never changes its meaning in silence; what is
//!   only offered goes without a trace.
//! - [`CatalogOfPerson`]: the port that gives the catalog a person sees. Delivery never asks
//!   Accipiter.
//! - [`HeldCatalogs`]: that port over the catalogs kept in memory (PRF-3.7), which asks for the ones
//!   it lacks by [`AskCatalog`].
//! - [`Catalog`]: that catalog, given again here for the modules that do not use the client.
//! - [`items_of`] and [`named_in`]: the items of a catalog as search reads them (CON-16.15).

mod conditions;
mod deliver;
mod derived;
mod held;
mod layout;
mod panel;
mod pointer;
mod removal;
mod report;
mod seen;
mod source;
mod summary;
mod tree;
mod withheld;

#[cfg(test)]
mod tests;

pub use ceyx_accipiter_client::Catalog;
pub use deliver::{Deliver, Delivery, SummaryVersions};
pub use held::{CATALOG_BYTES, CATALOG_RECHECK, HeldCatalogs};
pub use seen::{items_of, named_in};
pub use source::{AskCatalog, CatalogFuture, CatalogOfPerson};
