//! The check of the values of a `ceyx.panel_result` against its columns (CON-1.27), those of the
//! parts of a card included (CON-10.19), which its schema cannot say: it runs after the schema part
//! of strict reading.

use super::cell_form::CellForm;
use super::convert::object;
use crate::document::{
    AccipiterValue, Finding, JsonPointer, Node, ReadDocument, Rejection, rejection_of,
};
use crate::error::ErrorCode;

/// What a column says of its values.
struct Column {
    /// Their form; `None` when its parameters are not those of its type: no value has it.
    form: Option<CellForm>,
    /// Whether one may be `null`.
    nullable: bool,
}

impl Column {
    /// What the column `node` says.
    fn of(node: &Node) -> Self {
        Self {
            form: CellForm::of(node),
            nullable: field(node, "nullable") == Some(&Node::Boolean(true)),
        }
    }

    /// Adds to `refused` the places of what is not of this column in `node`, the value at `place`.
    fn check(&self, node: &Node, place: impl Fn() -> JsonPointer, refused: &mut Vec<JsonPointer>) {
        match (node, &self.form) {
            (Node::Value(AccipiterValue::Null), _) if self.nullable => {}
            (Node::Value(value), Some(form)) if form.accepts(value) => {}
            (Node::Value(value), Some(form)) => {
                refused.extend(form.refused_places(value, &place()));
            }
            _ => refused.push(place()),
        }
    }
}

/// Checks each row and each value of `document`, a `ceyx.panel_result` its schema accepted,
/// against its columns, and those of each part of a card against the columns of that part.
///
/// # Errors
///
/// The rejection holds `CYX_CON_VALUE_INVALID` at each row whose length is not that of the
/// columns, at each value that is not of its column, and at `/members` when the columns are not
/// exactly one.
pub(super) fn check(document: &ReadDocument) -> Result<(), Rejection> {
    let tree = document.tree();
    let columns = columns_of(tree);
    let root = JsonPointer::root();
    let mut refused = Vec::new();
    let rows = items(field(tree, "rows"));
    check_rows(rows, &columns, &root.property("rows"), &mut refused);
    if let Some(then) = field(tree, "then") {
        let place = root.property("then").property("rows");
        check_rows(items(field(then, "rows")), &columns, &place, &mut refused);
    }
    for (index, part) in items(field(tree, "parts")).iter().enumerate() {
        let place = root.property("parts").index(index).property("rows");
        check_rows(
            items(field(part, "rows")),
            &columns_of(part),
            &place,
            &mut refused,
        );
    }
    if let Some(members) = field(tree, "members") {
        check_members(members, &columns, &root.property("members"), &mut refused);
    }
    let mut findings = refused.into_iter().map(|place| {
        let position = document.position_of(&place);
        Finding::new(ErrorCode::CON_VALUE_INVALID, place, position, Vec::new())
    });
    match findings.next() {
        None => Ok(()),
        Some(first) => Err(rejection_of(first, findings.collect())),
    }
}

/// What each column of `node`, an answer or a part of one, says of its values.
fn columns_of(node: &Node) -> Vec<Column> {
    let columns = items(field(node, "columns")).iter();
    columns.map(Column::of).collect()
}

/// Adds to `refused` the place of each of `rows`, the list at `place`, that has not one value for
/// each of `columns`, and of each value that is not of its column.
fn check_rows(
    rows: &[Node],
    columns: &[Column],
    place: &JsonPointer,
    refused: &mut Vec<JsonPointer>,
) {
    for (row_index, row) in rows.iter().enumerate() {
        let cells = items(Some(row));
        if cells.len() != columns.len() {
            refused.push(place.index(row_index));
            continue;
        }
        for (index, (cell, column)) in cells.iter().zip(columns).enumerate() {
            column.check(cell, || place.index(row_index).index(index), refused);
        }
    }
}

/// Adds to `refused` the place of each value of `members`, the list at `place`, that is not of the
/// only one of `columns`; `place` itself when they are not exactly one.
fn check_members(
    members: &Node,
    columns: &[Column],
    place: &JsonPointer,
    refused: &mut Vec<JsonPointer>,
) {
    let [column] = columns else {
        refused.push(place.clone());
        return;
    };
    let values = items(Some(members))
        .iter()
        .enumerate()
        .filter_map(|(index, member)| Some((index, field(member, "value")?)));
    for (index, value) in values {
        column.check(value, || place.index(index).property("value"), refused);
    }
}

/// The value of the field `name` of `node`, when it is an object that has it.
fn field<'node>(node: &'node Node, name: &str) -> Option<&'node Node> {
    let mut fields = object(node)?.iter();
    fields.find_map(|(field, value)| (field == name).then_some(value))
}

/// The items of `node`; none when it is not a list.
fn items(node: Option<&Node>) -> &[Node] {
    match node {
        Some(Node::List(items)) => items,
        _ => &[],
    }
}
