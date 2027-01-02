//! Reading a result in `json` (`accipiter.result`).

use ceyx_arrow::ResultColumn;
use ceyx_contracts::document::{AccipiterNumber, AccipiterValue, Node, SafeInteger};
use ceyx_contracts::generated::{
    PanelResultElement, PanelResultElementPrecision, PanelResultElementPrecisionText,
    PanelResultElementType,
};

use crate::document::{boolean, field, list, of_contract, text};
use crate::query::{CompactReceipt, JsonResult, OfferedValues, RequestIdentifier};

/// The result `body` holds; `None` when it is not one, or a row has not one value for each column.
pub(crate) fn read_result(body: &[u8]) -> Option<JsonResult> {
    result_of(&of_contract(body, "accipiter.result")?)
}

/// The values of a field that `body` holds; `None` when it holds none, or does not say whether the
/// field may have more.
pub(crate) fn read_values(body: &[u8]) -> Option<OfferedValues> {
    let document = of_contract(body, "accipiter.result")?;
    Some(OfferedValues {
        may_have_more: boolean(&document, "may_have_more")?,
        result: result_of(&document)?,
    })
}

/// The result `document` is.
fn result_of(document: &Node) -> Option<JsonResult> {
    let columns: Vec<ResultColumn> = list(document, "columns")?
        .iter()
        .map(read_column)
        .collect::<Option<_>>()?;
    let rows = list(document, "rows")?
        .iter()
        .map(|row| match row {
            Node::List(cells) if cells.len() == columns.len() => {
                Some(cells.iter().map(value_of).collect())
            }
            _ => None,
        })
        .collect::<Option<_>>()?;
    Some(JsonResult {
        request_id: RequestIdentifier(text(document, "request_id")?.to_owned()),
        receipt: CompactReceipt(text(document, "receipt")?.to_owned()),
        columns,
        rows,
    })
}

/// The column `node` describes.
fn read_column(node: &Node) -> Option<ResultColumn> {
    Some(ResultColumn {
        name: text(node, "name")?.to_owned(),
        form: read_type(node)?,
        nullable: boolean(node, "nullable")?,
    })
}

/// The type `node`, a column or the `element` of a list, describes, with its parameters.
fn read_type(node: &Node) -> Option<PanelResultElement> {
    let integer = |name: &str| match field(node, name) {
        Some(Node::Integer(integer)) => Some(*integer),
        _ => None,
    };
    let precision = match field(node, "precision") {
        Some(Node::Integer(digits)) => Some(PanelResultElementPrecision::Integer(*digits)),
        Some(Node::Text(unit)) => Some(PanelResultElementPrecision::Text(
            PanelResultElementPrecisionText::from_text(unit)?,
        )),
        _ => None,
    };
    let element = match field(node, "element") {
        Some(element) => Some(Box::new(read_type(element)?)),
        None => None,
    };
    Some(PanelResultElement {
        bits: integer("bits"),
        element,
        precision,
        scale: integer("scale"),
        signed: boolean(node, "signed"),
        r#type: PanelResultElementType::from_text(text(node, "type")?)?,
        with_time_zone: boolean(node, "with_time_zone"),
    })
}

/// The value of `node`, kept with its form (CON-1.27).
fn value_of(node: &Node) -> AccipiterValue {
    match node {
        Node::Boolean(value) => AccipiterValue::Boolean(*value),
        Node::Integer(integer) => number_of(*integer),
        Node::Text(text) => AccipiterValue::Text(text.clone()),
        Node::List(items) => AccipiterValue::List(items.iter().map(value_of).collect()),
        Node::Object(members) => AccipiterValue::Object(
            members
                .iter()
                .map(|(name, value)| (name.clone(), value_of(value)))
                .collect(),
        ),
        Node::Value(value) => value.clone(),
    }
}

/// The number of `integer`, which binary64 holds exactly.
#[expect(
    clippy::cast_precision_loss,
    reason = "a safe integer is at most 2^53 - 1 in magnitude, and binary64 holds each of them"
)]
fn number_of(integer: SafeInteger) -> AccipiterValue {
    AccipiterNumber::new(integer.get() as f64).map_or(AccipiterValue::Null, AccipiterValue::Number)
}
