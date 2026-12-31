//! What the tests of this module share.

use ceyx_accipiter_client::{CatalogIdentity, CatalogItem, CatalogItemKind, PermissionScope};
use ceyx_contracts::document::Node;
use ceyx_delivery::Catalog;

/// The item `reference` of a catalog, without `id` nor unit: a field when its name has a dataset.
pub(crate) fn item(reference: &str) -> CatalogItem {
    CatalogItem {
        kind: if reference.contains('.') {
            CatalogItemKind::Field
        } else {
            CatalogItemKind::Metric
        },
        reference: reference.to_owned(),
        id: None,
        label: None,
        unit: None,
        as_read: Node::Object(Vec::new()),
    }
}

/// The catalog that holds `items`.
pub(crate) fn catalog_of(items: Vec<CatalogItem>) -> Catalog {
    Catalog {
        identity: CatalogIdentity {
            version: "acc-cat1:4f2a".to_owned(),
            permissions: PermissionScope::Fingerprint("all".to_owned()),
        },
        items,
        as_read: Node::Object(Vec::new()),
    }
}
