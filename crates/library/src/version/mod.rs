//! The versions of an entry (CON-16.6, CON-16.7, CON-68, ROL-5): its current draft, the versions it
//! published, the acts that publish and restore them, and the definition as a file.
//!
//! - [`run_version_act`]: `publish` and `restore` (CON-16.12, CON-62.7), checked on the state read
//!   from storage, recorded first and written as one step of the entry (CON-15.4, STO-3.15). What
//!   may be published is asked of [`PublishCheck`] before anything is written (CON-16.7).
//! - [`read_history`]: the published versions, newest first (CON-68).
//! - [`read_version`] and [`read_current_draft`]: one of them as a person receives it, after
//!   Delivery (ROL-4.1, CON-1.25).
//! - [`version_to_check`]: a version whole, for the check of whoever may edit (CON-6.6).
//! - [`download_definition`]: the file of EXP-7.7, given as EXP-7.11 says.
//!
//! An identity that is not one of the entry's own answers as one that exists nowhere (CON-62.7).
//! Nothing here logs a definition, a name or a note.

mod act;
mod definition;
mod draft;
mod file;
mod file_name;
mod history;
mod read;
mod request;
mod search;

use std::sync::Arc;

use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::Identity;
use ceyx_delivery::{Catalog, CatalogOfPerson};
use ceyx_roles::Person;
use ceyx_storage::draft::ApplyEdit;
use ceyx_text::collation::InterfaceLanguage;

pub use act::run_version_act;
pub use definition::Definition;
pub use file::{DefinitionFile, DownloadRequest, download_definition};
pub use read::{VersionToCheck, read_current_draft, read_history, read_version, version_to_check};
pub use request::{VersionAct, VersionRequest};
pub(crate) use search::search_of;

/// Whether a version may be published, as the check of the whole of it says (CON-16.7).
pub trait PublishCheck: Send + Sync {
    /// Whether the version `version` of the entry `entry`, which holds `definition`, is
    /// `publishable` for the person whose catalog is `catalog`, `None` when they have none now.
    ///
    /// # Errors
    ///
    /// The failure of the check.
    fn publishable(
        &self,
        entry: &Identifier,
        version: (&Identity, &Definition),
        catalog: Option<&Catalog>,
    ) -> Result<bool, Failure>;
}

/// What the versions of an entry need of the modules around the library.
#[derive(Clone, Copy)]
pub struct VersionPorts<'a> {
    /// Applies the edits of a draft (STO-6.2).
    pub edits: &'a dyn ApplyEdit,
    /// The catalog of each person, for Delivery and the check.
    pub catalogs: &'a dyn CatalogOfPerson,
    /// The language of the interface of the person who asks.
    pub language: InterfaceLanguage,
}

impl VersionPorts<'_> {
    /// The catalog of `person` now, `None` when they have none.
    ///
    /// # Errors
    ///
    /// The failure of asking for it: what needs it is not answered without it.
    async fn catalog_of(&self, person: &Person) -> Result<Option<Arc<Catalog>>, Failure> {
        self.catalogs.catalog(person, self.language).await
    }
}

#[cfg(test)]
mod tests;
