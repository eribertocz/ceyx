//! The catalog of a person (`accipiter.catalog`, CON-1.22).

use ceyx_contracts::document::Node;

/// What an item of the catalog is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CatalogItemKind {
    /// A metric.
    Metric,
    /// A field.
    Field,
}

/// An item of the catalog of a person, named as a definition names it (CON-3.2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogItem {
    /// What it is.
    pub kind: CatalogItemKind,
    /// The name a definition refers to it by.
    pub reference: String,
    /// Its stable identifier, when the model gives one.
    pub id: Option<String>,
    /// Its label in the language asked, when the model gives one (DSG-9.4, CON-10.7).
    pub label: Option<String>,
    /// The unit the model gives it, if any (CON-10.7).
    pub unit: Option<String>,
    /// The whole item as Accipiter gave it, with the members Ceyx does not know.
    pub as_read: Node,
}

/// Whose permissions a catalog was made with (PRF-3.7).
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PermissionScope {
    /// Everyone with this fingerprint of permissions, as Accipiter gives it.
    Fingerprint(String),
    /// Only the person who asked: Accipiter gave no fingerprint.
    PersonOnly,
}

/// What tells one catalog from another (PRF-3.7).
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CatalogIdentity {
    /// The `catalog_version` Accipiter gave (CON-6.8).
    pub version: String,
    /// The permissions it was made with.
    pub permissions: PermissionScope,
}

/// The catalog of a person: every metric and field they may use, and no other.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Catalog {
    /// What tells it from another.
    pub identity: CatalogIdentity,
    /// Its items, in the order Accipiter gives them.
    pub items: Vec<CatalogItem>,
    /// The whole document as Accipiter gave it, but its items.
    pub as_read: Node,
}
