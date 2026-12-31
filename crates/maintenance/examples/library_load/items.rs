//! The reference item and the largest indexed item (STO-12.20): their texts, the state stored of
//! each and the dashboard file an act imports.

use std::io::Cursor;

use ceyx_archive::{Entry, write_archive};
use ceyx_clock_and_randomness::Randomness;
use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentLimits, Identifier, MaxDepth, MaxDocumentBytes, Node,
    SafeInteger, canonical_bytes, read_document,
};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    DashboardDocument, DashboardPanel, EntryStateContentName, EntryStateContract,
    EntryStateCreated, EntryStateDocument, EntryStateKind, EntryStatePerson, EntryStatePublished,
    EntryStateSearch, EntryStateSearchCatalogItem, Instant, read_dashboard, write_dashboard,
};
use ceyx_text::normalization::is_nfc;

use crate::texts::Words;

/// The example of a dashboard of one tab and one panel, which the files are made from (TST-1.5).
const EXAMPLE: &str =
    include_str!("../../../../contracts/examples/ceyx.dashboard/sales_2026_shortened.json");

/// The catalog items of an item: the references the examples of the contracts name (TST-1.5).
const CATALOG: [&str; 12] = [
    "customers.region_code",
    "sales.channel",
    "sales.exchange_rate",
    "sales.gross_amount",
    "sales.net_amount",
    "sales.order_count",
    "sales.order_date",
    "sales.region",
    "sales.revenue",
    "stores.city",
    "stores.name",
    "stores.region",
];

/// The characters of a tab name and of a panel title (STO-12.20).
const TITLE: usize = 30;

/// The panels of Dashboard A (PRF-2.7).
const PANELS: usize = 12;

/// The most bytes of the texts indexed of an entry (STO-5.12).
const MOST_TEXT_BYTES: usize = 4_096;

/// Which item of STO-12.20 the data is made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ItemSize {
    /// The reference item.
    Reference,
    /// The item whose indexed texts are at the limit of STO-5.12.
    Largest,
}

impl ItemSize {
    /// How the rows name it.
    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::Reference => "with reference items",
            Self::Largest => "with the largest indexed items",
        }
    }
}

/// The texts of an item.
pub(crate) struct ItemTexts {
    /// The name.
    pub(crate) name: String,
    /// The description.
    pub(crate) description: String,
    /// The tags.
    pub(crate) tags: Vec<String>,
    /// The tab name, then the panel titles.
    pub(crate) texts: Vec<String>,
}

impl ItemTexts {
    /// The texts of an item of `size`, drawn from `randomness`.
    ///
    /// # Errors
    ///
    /// The failure of the randomness.
    pub(crate) fn new(
        words: &Words,
        randomness: &dyn Randomness,
        size: ItemSize,
    ) -> Result<Self, Failure> {
        let (name, description, tags, tag) = match size {
            ItemSize::Reference => (40, 200, 5, 10),
            ItemSize::Largest => (200, 2_000, 20, 50),
        };
        let texts = match size {
            ItemSize::Reference => 1 + PANELS,
            ItemSize::Largest => (MOST_TEXT_BYTES - name - description - tags * tag) / TITLE,
        };
        Ok(Self {
            name: words.text(randomness, name)?,
            description: words.text(randomness, description)?,
            tags: (0..tags)
                .map(|_| words.text(randomness, tag))
                .collect::<Result<_, _>>()?,
            texts: (0..texts)
                .map(|_| words.text(randomness, TITLE))
                .collect::<Result<_, _>>()?,
        })
    }
}

/// `content` as a state names it: its SHA-256 in hexadecimal, generation 0.
fn content_name(sha256: &str) -> Result<EntryStateContentName, Failure> {
    Ok(EntryStateContentName {
        generation: SafeInteger::new(0).ok_or_else(Failure::internal)?,
        sha256: sha256.to_owned(),
    })
}

/// The state of the entry `id` in `folder` with `texts`, created by `by` at `at`, its draft the
/// content `draft` and published as the content `published`: what the acts give, with
/// `published`, which no act of 0.3.0 writes (STO-12.21).
///
/// # Errors
///
/// [`Failure::internal`] when a content name has no form.
pub(crate) fn state_of(
    id: Identifier,
    folder: &Identifier,
    texts: ItemTexts,
    (by, at): (&EntryStatePerson, &Instant),
    (draft, published): (&str, &str),
) -> Result<EntryStateDocument, Failure> {
    let catalog = CATALOG
        .iter()
        .map(|reference| EntryStateSearchCatalogItem {
            id: None,
            reference: (*reference).to_owned(),
        })
        .collect();
    Ok(EntryStateDocument {
        changed: at.clone(),
        contract: EntryStateContract::CeyxEntryState,
        contract_version: "1.0.0".to_owned(),
        created: EntryStateCreated {
            at: at.clone(),
            by: by.clone(),
        },
        description: Some(texts.description),
        draft: None,
        endorsed: None,
        first_version: content_name(draft)?,
        folder: folder.clone(),
        id,
        kind: EntryStateKind::Dashboard,
        name: texts.name,
        published: Some(EntryStatePublished {
            at: at.clone(),
            by: by.clone(),
            content: content_name(published)?,
            note: None,
        }),
        search: Some(EntryStateSearch {
            catalog: Some(catalog),
            texts: Some(texts.texts),
        }),
        tags: Some(texts.tags),
        trash: None,
        uses: None,
    })
}

/// The example dashboard, read strictly.
fn example() -> Result<DashboardDocument, Failure> {
    let versions = [ContractVersion::parse("1.0.0").ok_or_else(Failure::internal)?];
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(2_000_000).ok_or_else(Failure::internal)?,
        depth: MaxDepth::new(24).ok_or_else(Failure::internal)?,
    };
    let read = read_document(
        EXAMPLE.as_bytes(),
        ContractName::Dashboard,
        &versions,
        limits,
        &is_nfc,
    )
    .map_err(|_| Failure::internal())?;
    read_dashboard(&read).map_err(|_| Failure::internal())
}

/// The member `name` of the object `node` set to `text`.
fn set_text(node: &mut Node, name: &str, text: &str) {
    if let Node::Object(members) = node {
        for (key, value) in members {
            if key == name {
                *value = Node::Text(text.to_owned());
            }
        }
    }
}

/// The dashboard file of `texts`: the example with its one tab named as the first text and a
/// panel per text after it, each a copy of its own panel (EXP-7.7).
///
/// # Errors
///
/// [`Failure::internal`] when the example has no such parts, or the archive fails.
pub(crate) fn file_of(texts: &ItemTexts) -> Result<Vec<u8>, Failure> {
    let mut dashboard = example()?;
    dashboard.name.clone_from(&texts.name);
    let mut titles = texts.texts.iter();
    let tab = dashboard.tabs.first_mut().ok_or_else(Failure::internal)?;
    tab.name
        .clone_from(titles.next().ok_or_else(Failure::internal)?);
    let placements = tab.placements.get_or_insert_default();
    let place = placements.pop().ok_or_else(Failure::internal)?;
    let Some(DashboardPanel::CeyxPanel(panel)) = dashboard.panels.pop() else {
        return Err(Failure::internal());
    };
    for (number, title) in (0_i64..).zip(titles) {
        let id = format!("p_{number:03}");
        let mut place = place.clone();
        place.panel = Identifier::parse(&id).ok_or_else(Failure::internal)?;
        place.row =
            SafeInteger::new(1 + number * place.rows.get()).ok_or_else(Failure::internal)?;
        let mut panel = panel.clone();
        panel.id = place.panel.clone();
        set_text(&mut panel.as_read, "id", &id);
        set_text(&mut panel.as_read, "title", title);
        placements.push(place);
        dashboard.panels.push(DashboardPanel::CeyxPanel(panel));
    }
    let entry = Entry {
        name: "dashboard.json".to_owned(),
        bytes: canonical_bytes(&write_dashboard(&dashboard)),
    };
    write_archive(Cursor::new(Vec::new()), &[entry])
        .map(Cursor::into_inner)
        .map_err(|_| Failure::internal())
}
