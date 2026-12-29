//! The catalog a person sees.

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use ceyx_accipiter_client::Catalog;
use ceyx_contracts::error::Failure;
use ceyx_roles::Person;
use ceyx_text::collation::InterfaceLanguage;

/// The future of a catalog.
pub type CatalogFuture<'a> =
    Pin<Box<dyn Future<Output = Result<Option<Arc<Catalog>>, Failure>> + Send + 'a>>;

/// Gives the catalog of a person, which the composition root wires to the Accipiter client.
pub trait CatalogOfPerson: Send + Sync {
    /// The catalog of `person` in `language`; `None` when they have none now: then every item of
    /// the model is one they may not see (PRI-6).
    ///
    /// # Errors
    ///
    /// The failure of asking for it.
    fn catalog<'a>(&'a self, person: &'a Person, language: InterfaceLanguage) -> CatalogFuture<'a>;

    /// The permissions or the catalog of `person` changed: the next [`CatalogOfPerson::catalog`]
    /// is a new one (PRF-3.7, `capabilities_changed`).
    fn changed(&self, person: &Person);
}
