//! The values a filter offers (CON-9.14, DSH-2.8 to DSH-2.10, DSH-2.31).

use ceyx_accipiter_client::ValuesRequest;
use ceyx_contracts::document::{Identifier, JsonPointer, Node};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{DashboardFilter, PanelResultReceiptRole as Role};

use crate::assembly::Assembly;
use crate::clause::{Clause, Operator, Test};
use crate::context::Context;
use crate::layout::value_of;
use crate::model::{Item, Reach, ValueKind};
use crate::nodes::{boolean, member, object, text, written};
use crate::panel::no_such_part;
use crate::query::{Selected, Traced, WideQuery, range_among};

/// The place of the only column of the values of a filter.
const MEMBERS: &str = "members";

/// The most values of a list (CON-9.14).
const MOST_MEMBERS: usize = 1_000;

/// The values of a filter, as they are asked.
pub(crate) struct Members<'a> {
    /// The column, and with `with_data` the query under the other filters.
    pub(crate) assembly: Assembly<'a>,
    /// The request of the list itself, when "values of a field" can ask it; otherwise the first part
    /// of the assembly is a query.
    pub(crate) values: Option<Traced<ValuesRequest>>,
}

/// The values the filter `id` offers, by the parameters `params` of the ask.
///
/// # Errors
///
/// `CYX_VIEW_PANEL_NOT_FOUND` when the version has no such filter, and `CYX_VIEW_PART_INVALID` when
/// it has no list, or a text is searched in values that are not texts.
pub(crate) fn plan<'a>(
    context: &Context<'a>,
    id: &str,
    params: Option<&'a Node>,
) -> Result<Members<'a>, Failure> {
    let filters = context.input.definition.filters.iter().flatten();
    let found = filters
        .enumerate()
        .find(|(_, filter)| filter.id.as_str() == id);
    let not_found = || Failure::new(ErrorCode::VIEW_PANEL_NOT_FOUND);
    let (position, filter) = found.ok_or_else(not_found)?;
    let field = first_field(context, filter).ok_or_else(no_such_part)?;
    let origin = JsonPointer::root().property("filters").index(position);
    let search = params.and_then(|params| text(params, "search"));
    let search = search.filter(|search| !search.is_empty());
    if search.is_some() && field.values() != ValueKind::Text {
        return Err(no_such_part());
    }
    let narrowed = search.map(|search| Clause {
        field,
        test: Test::Values(Operator::Contains, vec![written(search)]),
        origin: origin.clone(),
    });
    let of_parents = parents_of(context, filter.parent.as_ref())?;
    let request = one_text(context, &of_parents)?.map(|filter| {
        let given = [
            Some(("field", field.reference())),
            search.map(|search| ("contains", search)),
            Some(("filter", filter.as_str())).filter(|(_, filter)| !filter.is_empty()),
        ];
        let members = given.into_iter().flatten();
        let body = members.map(|(name, value)| (name.to_owned(), written(value)));
        let of_filter = |place: &str| (place.to_owned(), origin.clone());
        Traced {
            request: ValuesRequest {
                body: Node::Object(body.collect()),
            },
            origins: vec![of_filter("/field"), of_filter("/filter")],
        }
    });
    let mut assembly = Assembly::default();
    let clauses = of_parents.into_iter().chain(narrowed.clone()).collect();
    assembly.add(list_of(field, &origin, clauses), Role::Members, None)?;
    let with_data = params.and_then(|params| boolean(params, "with_data"));
    // The values of the child of a cascade are already those there are (DSH-2.10).
    if with_data == Some(true) && filter.parent.is_none() {
        let others = others_than(context, filter, field)?;
        let clauses = others.into_iter().chain(narrowed).collect();
        assembly.add(list_of(field, &origin, clauses), Role::HasData, None)?;
    }
    Ok(Members {
        assembly,
        values: request,
    })
}

/// The query of the values of `field` under `clauses`, which involves no metric (Menura QRY-3.1).
fn list_of<'a>(field: Item<'a>, origin: &JsonPointer, clauses: Vec<Clause<'a>>) -> WideQuery<'a> {
    WideQuery {
        fields: vec![Selected {
            item: field,
            grain: None,
            place: MEMBERS,
            position: 0,
            origin: origin.property("fields").index(0),
        }],
        range: range_among(&clauses, None),
        clauses,
        order: vec![(0, false)],
        limit: Some(MOST_MEMBERS),
        ..WideQuery::default()
    }
}

/// The first field of `filter` that the catalog has: the values offered come from it (CON-2.6).
fn first_field<'a>(context: &Context<'a>, filter: &'a DashboardFilter) -> Option<Item<'a>> {
    let mut fields = filter.fields.iter().flatten();
    fields.find_map(|field| {
        context.model.field(crate::model::Named {
            reference: &field.reference,
            id: field.id.as_deref(),
        })
    })
}

/// The conditions of the filter `parent` and of its own parents: the values of a cascade exist under
/// them (DSH-2.31).
fn parents_of<'a>(
    context: &Context<'a>,
    parent: Option<&'a Identifier>,
) -> Result<Vec<Clause<'a>>, Failure> {
    let filters = context
        .input
        .definition
        .filters
        .as_deref()
        .unwrap_or_default();
    let mut clauses = Vec::new();
    let mut next = parent;
    // Each filter once: a cycle is refused before, by the contract.
    for _ in 0..filters.len() {
        let found = next.and_then(|id| filters.iter().position(|filter| filter.id == *id));
        let Some((position, filter)) = found.and_then(|at| Some((at, filters.get(at)?))) else {
            break;
        };
        let field = first_field(context, filter);
        if let Some((field, value)) = field.zip(value_of(context.input.view, &filter.id)) {
            let origin = JsonPointer::root().property("filters").index(position);
            clauses.push(context.clause(field, value, origin)?);
        }
        next = filter.parent.as_ref();
    }
    Ok(clauses)
}

/// The conditions of every other filter with a value on a field of the dataset of `field`: a member
/// has data when it is there under them (DSH-2.10).
fn others_than<'a>(
    context: &Context<'a>,
    filter: &DashboardFilter,
    field: Item<'a>,
) -> Result<Vec<Clause<'a>>, Failure> {
    let reach = Reach {
        metrics: Vec::new(),
        fields: vec![field],
    };
    let filters = context
        .input
        .definition
        .filters
        .iter()
        .flatten()
        .enumerate();
    let mut clauses = Vec::new();
    for (position, other) in filters.filter(|(_, other)| other.id != filter.id) {
        let value = value_of(context.input.view, &other.id);
        if let Some((field, value)) = context.field_for(other, &reach).zip(value) {
            let origin = JsonPointer::root().property("filters").index(position);
            clauses.push(context.clause(field, value, origin)?);
        }
    }
    Ok(clauses)
}

/// The conditions `clauses` as the only text that "values of a field" takes; `None` when they are of
/// more than one dataset, which no text may read (Menura QRY-3.4).
fn one_text(context: &Context<'_>, clauses: &[Clause<'_>]) -> Result<Option<String>, Failure> {
    let first = clauses.first().and_then(|clause| clause.field.dataset());
    if clauses.iter().any(|clause| clause.field.dataset() != first) {
        return Ok(None);
    }
    let write = |clause: &Clause<'_>| clause.expression(context.today.calendar);
    let texts: Vec<String> = clauses.iter().map(write).collect::<Result<_, _>>()?;
    Ok(Some(texts.join(" AND ")))
}

/// The parameters of the ask `node`, if it has any.
pub(crate) fn params_of(node: &Node) -> Option<&Node> {
    member(node, "params").filter(|params| **params != object([]))
}
