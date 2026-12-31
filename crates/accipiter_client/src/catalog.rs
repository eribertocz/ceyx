//! The catalog of a person (`accipiter.catalog`, CON-1.22).

use ceyx_contracts::document::Node;

use crate::document::{field, list, of_contract, text, without};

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

/// The pages of a catalog put together (Accipiter DIS-2.4a): first its fields, dataset by dataset,
/// then its metrics.
pub(crate) struct CatalogPages {
    /// The first page without its items: what the others repeat.
    head: Node,
    /// The version of the catalog, that of every page (Accipiter DIS-2.4b).
    version: String,
    /// The datasets without their fields.
    datasets: Vec<Node>,
    /// The items, in their order.
    items: Vec<CatalogItem>,
    /// The cursor of the page after the last one read; `None` when that was the last.
    pub(crate) cursor: Option<String>,
}

impl CatalogPages {
    /// The first page, `body`; `None` when it is not a page of a catalog.
    pub(crate) fn first(body: &[u8]) -> Option<Self> {
        let page = of_contract(body, "accipiter.catalog")?;
        let mut pages = Self {
            head: without(&page, &["datasets", "metrics", "next_cursor"]),
            version: text(&page, "catalog_version")?.to_owned(),
            datasets: Vec::new(),
            items: Vec::new(),
            cursor: None,
        };
        pages.add(&page)?;
        Some(pages)
    }

    /// Adds the page `body`, the one of its cursor; `None` when it is not a page of this catalog.
    pub(crate) fn next(&mut self, body: &[u8]) -> Option<()> {
        let page = of_contract(body, "accipiter.catalog")?;
        let is_of_this = text(&page, "catalog_version")? == self.version;
        is_of_this.then(|| self.add(&page))?
    }

    /// Adds the items of `page` and keeps its cursor.
    fn add(&mut self, page: &Node) -> Option<()> {
        for dataset in list(page, "datasets")? {
            for field in list(dataset, "fields").unwrap_or_default() {
                self.items.push(read_item(CatalogItemKind::Field, field)?);
            }
            self.datasets.push(without(dataset, &["fields"]));
        }
        for metric in list(page, "metrics")? {
            self.items.push(read_item(CatalogItemKind::Metric, metric)?);
        }
        self.cursor = text(page, "next_cursor").map(str::to_owned);
        Some(())
    }

    /// The whole catalog. Accipiter gives no fingerprint of the permissions apart from the version.
    pub(crate) fn whole(self) -> Catalog {
        let mut as_read = self.head;
        if let Node::Object(members) = &mut as_read {
            members.push(("datasets".to_owned(), Node::List(self.datasets)));
        }
        Catalog {
            identity: CatalogIdentity {
                version: self.version,
                permissions: PermissionScope::PersonOnly,
            },
            items: self.items,
            as_read,
        }
    }
}

/// The item of the kind `kind` that `node` describes.
fn read_item(kind: CatalogItemKind, node: &Node) -> Option<CatalogItem> {
    let owned = |name: &str| text(node, name).map(str::to_owned);
    Some(CatalogItem {
        kind,
        reference: owned("reference")?,
        id: owned("id"),
        label: owned("label"),
        unit: field(node, "business")
            .and_then(|business| field(business, "unit"))
            .and_then(unit_text),
        as_read: node.clone(),
    })
}

/// The code of the unit `node`, an object with exactly one member: a currency or a unit of measure
/// (Menura BIZ-2.1).
fn unit_text(node: &Node) -> Option<String> {
    let is_known = |name: &&str| text(node, name).is_some();
    let name = ["currency", "ucum"].into_iter().find(is_known)?;
    text(node, name).map(str::to_owned)
}
