//! The documents the writers of the tests store: the published examples of `ceyx.dashboard` and
//! `ceyx.edit`, as they are or with the texts of a person in every text field (STO-10.3).

use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentLimits, MaxDepth, MaxDocumentBytes, Node, ReadDocument,
    canonical_bytes, read_document,
};
use ceyx_contracts::generated::{EditDocument, StepBody, read_edit};
use ceyx_text::normalization::is_nfc;

/// The example of a dashboard, from the crate.
const DASHBOARD: &str = "../../contracts/examples/ceyx.dashboard/sales_overview.json";

/// The example of an edit, from the crate.
const EDIT: &str = "../../contracts/examples/ceyx.edit/new_tab_and_layout_changes.json";

/// What a person may write that no name of an object may hold (STO-10.3): a person's name, an
/// e-mail, a dashboard title, a session identifier and a value.
pub const PERSONAL_TEXTS: [&str; 5] = [
    "Ana P\u{e9}rez",
    "ana@example.org",
    "Ventas 2026",
    "session-7f3a",
    "1234.5",
];

/// The fields of the examples whose text an author writes.
const TEXT_FIELDS: [&str; 9] = [
    "name",
    "title",
    "label",
    "note",
    "restore_point",
    "reason",
    "description",
    "text",
    "key",
];

/// What the documents of a test hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Texts {
    /// The texts of the examples.
    AsPublished,
    /// [`PERSONAL_TEXTS`] in every text field.
    Personal,
}

/// The documents of a test.
pub struct Documents {
    /// The canonical bytes of the dashboard.
    pub dashboard_bytes: Vec<u8>,
    /// The dashboard as the body of a step.
    pub dashboard_body: StepBody,
    /// The edit, read strictly as a door would.
    pub edit: EditDocument,
}

/// The documents holding `texts`.
pub fn documents(texts: Texts) -> Documents {
    let dashboard = read(DASHBOARD, ContractName::Dashboard, texts);
    let edit = read(EDIT, ContractName::Edit, texts);
    let edit = read_edit(&read_tree(&canonical_bytes(&edit), ContractName::Edit)).unwrap();
    Documents {
        dashboard_bytes: canonical_bytes(&dashboard),
        dashboard_body: StepBody {
            contract: "ceyx.dashboard".to_owned(),
            contract_version: "1.0.0".to_owned(),
            as_read: dashboard,
        },
        edit,
    }
}

/// The text written in every text field with [`Texts::Personal`].
pub fn personal_text() -> String {
    PERSONAL_TEXTS.join(" ")
}

/// The tree of the example at `path`, of `contract`, holding `texts`, read strictly.
fn read(path: &str, contract: ContractName, texts: Texts) -> Node {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    let tree = read_tree(&std::fs::read(path).unwrap(), contract)
        .tree()
        .clone();
    let tree = match texts {
        Texts::AsPublished => tree,
        Texts::Personal => with_personal_texts(tree, None),
    };
    read_tree(&canonical_bytes(&tree), contract).tree().clone()
}

/// The document `bytes` of `contract`, read strictly.
fn read_tree(bytes: &[u8], contract: ContractName) -> ReadDocument {
    read_document(
        bytes,
        contract,
        &[ContractVersion::parse("1.0.0").unwrap()],
        DocumentLimits {
            bytes: MaxDocumentBytes::new(4_000_000).unwrap(),
            depth: MaxDepth::new(28).unwrap(),
        },
        &is_nfc,
    )
    .unwrap()
}

/// `node`, the value of the field `field`, with [`personal_text`] in every text field.
fn with_personal_texts(node: Node, field: Option<&str>) -> Node {
    match node {
        Node::Text(_) if field.is_some_and(|field| TEXT_FIELDS.contains(&field)) => {
            Node::Text(personal_text())
        }
        Node::List(items) => Node::List(
            items
                .into_iter()
                .map(|item| with_personal_texts(item, field))
                .collect(),
        ),
        Node::Object(properties) => Node::Object(
            properties
                .into_iter()
                .map(|(name, value)| {
                    let value = with_personal_texts(value, Some(&name));
                    (name, value)
                })
                .collect(),
        ),
        other => other,
    }
}
