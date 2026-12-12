//! The schema part of strict reading (CON-1.2, CON-1.26): every keyword of a contract's
//! schema applied to a document the part without a schema accepted, with the findings of
//! CON-1.19.

use super::schema::{Branch, Condition, Schema};
use crate::document::{
    AcceptedValue, DocumentPosition, Finding, Identifier, JsonPointer, LimitBreach, LimitName,
    Node, ReadDocument, Rejection, SafeInteger, rejection_of,
};
use crate::error::ErrorCode;

/// The fields of the envelope, which the envelope check of strict reading checked at the root.
const ENVELOPE: [&str; 2] = ["contract", "contract_version"];

/// The position of a place in the document read (CON-1.19).
pub(super) type PositionOf<'document> = &'document dyn Fn(&JsonPointer) -> DocumentPosition;

/// Reads `document` with `schema`, the schema of its contract, and converts it with `convert`.
///
/// # Errors
///
/// As [`read_tree`].
pub(super) fn read_contract<T>(
    document: &ReadDocument,
    schema: &'static Schema,
    convert: fn(&Node) -> Option<T>,
) -> Result<T, Rejection> {
    read_tree(
        document.tree(),
        &|place| document.position_of(place),
        schema,
        convert,
    )
}

/// Checks `tree`, whose places have the positions `position_of`, with `schema`, and converts
/// it with `convert`. The root's `contract` and `contract_version` are not checked.
///
/// # Errors
///
/// The rejection holds every finding of the schema, sorted and capped (CON-1.19). A tree the
/// schema accepts and `convert` cannot convert is a defect of the generator; it is refused
/// with `CYX_CON_VALUE_INVALID` at the root rather than read in part.
pub(super) fn read_tree<T>(
    tree: &Node,
    position_of: PositionOf<'_>,
    schema: &'static Schema,
    convert: fn(&Node) -> Option<T>,
) -> Result<T, Rejection> {
    let mut checker = Checker {
        position_of,
        findings: Vec::new(),
    };
    checker.value(schema, tree, &JsonPointer::root(), "", true);
    let mut findings = checker.findings.into_iter();
    if let Some(first) = findings.next() {
        return Err(rejection_of(first, findings.collect()));
    }
    convert(tree).ok_or_else(|| {
        let root = JsonPointer::root();
        let position = position_of(&root);
        let finding = Finding::new(ErrorCode::CON_VALUE_INVALID, root, position, Vec::new());
        rejection_of(finding, Vec::new())
    })
}

/// Whether `condition` holds on the object `node`: every field of its `required` is present
/// and every field of its `properties` that is present has one of its values.
pub(super) fn holds(condition: &Condition, node: &Node) -> bool {
    let properties = properties_of(node);
    let present = condition
        .when_present
        .iter()
        .all(|name| property_of(properties, name).is_some());
    present
        && condition.when_values.iter().all(|(name, values)| {
            property_of(properties, name).is_none_or(|value| values.matches(value))
        })
}

/// The findings of one tree, as they are found.
struct Checker<'document> {
    /// The positions of the places of the tree.
    position_of: PositionOf<'document>,
    /// The findings so far.
    findings: Vec<Finding>,
}

impl Checker<'_> {
    /// Adds the finding `code` at `place`, with the values `accepted`.
    fn add(&mut self, code: ErrorCode, place: &JsonPointer, accepted: Vec<AcceptedValue>) {
        let position = (self.position_of)(place);
        self.findings
            .push(Finding::new(code, place.clone(), position, accepted));
    }

    /// Checks `node` at `place` with `schema`. `field` is the name of the nearest field, which
    /// names its limits (CON-1.13); `at_root` tells that `node` is the root of the document.
    fn value(
        &mut self,
        schema: &'static Schema,
        node: &Node,
        place: &JsonPointer,
        field: &str,
        at_root: bool,
    ) {
        if !schema.one_of.is_empty() {
            self.one_of(schema, node, place, field);
            return;
        }
        if schema
            .value_type
            .is_some_and(|value_type| !value_type.matches(node))
        {
            self.add(schema.failure, place, Vec::new());
            return;
        }
        if !schema.accepted.is_empty() {
            self.closed_list(schema, node, place);
        }
        match node {
            Node::Text(text) => self.text(schema, text, place, field),
            Node::Integer(integer) => self.integer(schema, *integer, place),
            Node::List(items) => self.list(schema, items, place, field),
            Node::Object(_) => self.object(schema, node, place, field, at_root),
            Node::Boolean(_) | Node::Value(_) => {}
        }
    }

    /// `oneOf`: the findings of the alternative of the type of `node`, or one finding when no
    /// alternative has its type.
    fn one_of(&mut self, schema: &'static Schema, node: &Node, place: &JsonPointer, field: &str) {
        let alternative = schema.one_of.iter().copied().find(|alternative| {
            alternative
                .value_type
                .is_some_and(|value_type| value_type.matches(node))
        });
        match alternative {
            Some(alternative) => self.value(alternative, node, place, field, false),
            None => self.add(schema.failure, place, Vec::new()),
        }
    }

    /// `const` and `enum`: one of the values, or a finding with the values in their order.
    fn closed_list(&mut self, schema: &Schema, node: &Node, place: &JsonPointer) {
        if schema.accepted.matches(node) {
            return;
        }
        let values = schema
            .accepted
            .texts
            .iter()
            .map(|text| AcceptedValue::Text((*text).to_owned()))
            .chain(schema.accepted.boolean.map(AcceptedValue::Boolean))
            .collect();
        let code = schema.code.unwrap_or(ErrorCode::CON_VALUE_INVALID);
        self.add(code, place, values);
    }

    /// `minLength`, `maxLength` and `pattern`; lengths count code points (CON-1.13).
    fn text(&mut self, schema: &Schema, text: &str, place: &JsonPointer, field: &str) {
        let length = u64::try_from(text.chars().count()).unwrap_or(u64::MAX);
        if schema.min_length.is_some_and(|minimum| length < minimum) {
            self.add(ErrorCode::CON_VALUE_INVALID, place, Vec::new());
        }
        if let Some(maximum) = schema.max_length.filter(|maximum| length > *maximum) {
            self.over_limit(place, &format!("{field}_length"), maximum, None);
        }
        if schema.pattern.is_some_and(|matches| !matches(text)) {
            self.add(schema.failure, place, Vec::new());
        }
    }

    /// `minimum` and `maximum`.
    fn integer(&mut self, schema: &Schema, integer: SafeInteger, place: &JsonPointer) {
        let value = integer.get();
        let below = schema.minimum.is_some_and(|minimum| value < minimum);
        let above = schema.maximum.is_some_and(|maximum| value > maximum);
        if below || above {
            self.add(ErrorCode::CON_VALUE_INVALID, place, Vec::new());
        }
    }

    /// `minItems`, `maxItems` and `items`; the field of an item is the list.
    fn list(&mut self, schema: &Schema, items: &[Node], place: &JsonPointer, field: &str) {
        let count = u64::try_from(items.len()).unwrap_or(u64::MAX);
        if schema.min_items.is_some_and(|minimum| count < minimum) {
            self.add(ErrorCode::CON_VALUE_INVALID, place, Vec::new());
        }
        if let Some(maximum) = schema.max_items.filter(|maximum| count > *maximum) {
            self.over_limit(place, &format!("{field}_items"), maximum, schema.code);
        }
        if let Some(item_schema) = schema.items {
            for (index, item) in items.iter().enumerate() {
                self.value(item_schema, item, &place.index(index), field, false);
            }
        }
    }

    /// The finding of the limit `maximum` named `limit` at `place`: `CYX_CON_LIMIT` with the
    /// limit named (CON-1.13), or `code`, from `x-ceyx-code`, without it. The build script
    /// refuses a field whose limit is not an identifier, so the limit is always named.
    fn over_limit(
        &mut self,
        place: &JsonPointer,
        limit: &str,
        maximum: u64,
        code: Option<ErrorCode>,
    ) {
        let position = (self.position_of)(place);
        let finding = if let (Some(identifier), None) = (Identifier::parse(limit), code) {
            let breach = LimitBreach::new(LimitName::Field(identifier), maximum);
            Finding::over_limit(place.clone(), position, breach)
        } else {
            let accepted = i64::try_from(maximum)
                .map(AcceptedValue::Integer)
                .into_iter()
                .collect();
            let code = code.unwrap_or(ErrorCode::CON_LIMIT);
            Finding::new(code, place.clone(), position, accepted)
        };
        self.findings.push(finding);
    }

    /// The keywords of the object `node`: `properties`, `additionalProperties`, `required`,
    /// `dependentRequired`, `minProperties`, `maxProperties` and the conditions.
    fn object(
        &mut self,
        schema: &Schema,
        node: &Node,
        place: &JsonPointer,
        field: &str,
        at_root: bool,
    ) {
        let properties = properties_of(node);
        self.fields(schema, properties, (place, field), at_root);
        let count = u64::try_from(properties.len()).unwrap_or(u64::MAX);
        let too_few = schema.min_properties.is_some_and(|minimum| count < minimum);
        let too_many = schema.max_properties.is_some_and(|maximum| count > maximum);
        if too_few || too_many {
            self.add(ErrorCode::CON_VALUE_INVALID, place, Vec::new());
        }
        self.missing(schema.required, properties, place);
        for (name, needed) in schema.dependent_required {
            if property_of(properties, name).is_some() {
                self.missing(needed, properties, place);
            }
        }
        for condition in schema.conditions {
            let branch = if holds(condition, node) {
                &condition.then
            } else {
                &condition.otherwise
            };
            if let Some(branch) = branch {
                self.branch(branch, node, place, field, at_root);
            }
        }
    }

    /// The fields of an object at `place`, the value of `field`: each named one with its
    /// schema, each other one unknown where `additionalProperties` is `false`, or an entry of a
    /// map where it is a schema.
    fn fields(
        &mut self,
        schema: &Schema,
        properties: &[(String, Node)],
        (place, field): (&JsonPointer, &str),
        at_root: bool,
    ) {
        for (name, child) in properties {
            if at_root && ENVELOPE.contains(&name.as_str()) {
                continue;
            }
            let child_place = place.property(name);
            let named = schema.properties.iter().find(|(known, _)| known == name);
            match named {
                Some((_, child_schema)) => {
                    self.value(child_schema, child, &child_place, name, false);
                }
                None if schema.closed => {
                    let code = schema.code.unwrap_or(ErrorCode::CON_UNKNOWN_FIELD);
                    self.add(code, &child_place, Vec::new());
                }
                None => {
                    if let Some(entry_schema) = schema.entries {
                        let named = (name.as_str(), child);
                        self.entry((entry_schema, schema.names), named, &child_place, field);
                    }
                }
            }
        }
    }

    /// The entry `name` of a map at `place`, the value of `field`, with the schemas of its
    /// value and of its name: `CYX_CON_VALUE_INVALID` when its name breaks the `pattern` of
    /// `propertyNames`, and nothing inside it checked; otherwise its value checked by
    /// `entry_schema`. The field of an entry is the map, as the field of an item is the list.
    fn entry(
        &mut self,
        (entry_schema, names): (&'static Schema, Option<&'static Schema>),
        (name, value): (&str, &Node),
        place: &JsonPointer,
        field: &str,
    ) {
        let pattern = names.and_then(|names| names.pattern);
        if pattern.is_none_or(|matches| matches(name)) {
            self.value(entry_schema, value, place, field, false);
        } else {
            self.add(ErrorCode::CON_VALUE_INVALID, place, Vec::new());
        }
    }

    /// `CYX_CON_FIELD_MISSING` at each field of `names` absent from `properties`.
    fn missing(&mut self, names: &[&str], properties: &[(String, Node)], place: &JsonPointer) {
        for name in names {
            if property_of(properties, name).is_none() {
                self.add(
                    ErrorCode::CON_FIELD_MISSING,
                    &place.property(name),
                    Vec::new(),
                );
            }
        }
    }

    /// The `then` or `else` that applies to the object `node` at `place`, the value of
    /// `field`: the schema of its `$ref`, its `required`, its `not` and its patterns.
    fn branch(
        &mut self,
        branch: &Branch,
        node: &Node,
        place: &JsonPointer,
        field: &str,
        at_root: bool,
    ) {
        if let Some(schema) = branch.schema {
            self.value(schema, node, place, field, at_root);
        }
        let properties = properties_of(node);
        self.missing(branch.required, properties, place);
        for name in branch.forbidden {
            if property_of(properties, name).is_some() {
                self.add(
                    ErrorCode::CON_VALUE_INVALID,
                    &place.property(name),
                    Vec::new(),
                );
            }
        }
        for (name, matches) in branch.patterns {
            if let Some(Node::Text(text)) = property_of(properties, name)
                && !matches(text)
            {
                self.add(
                    ErrorCode::CON_VALUE_INVALID,
                    &place.property(name),
                    Vec::new(),
                );
            }
        }
    }
}

/// The properties of `node`; none when it is not an object.
fn properties_of(node: &Node) -> &[(String, Node)] {
    match node {
        Node::Object(properties) => properties,
        _ => &[],
    }
}

/// The value of the property `name` of `properties`, when present.
fn property_of<'node>(properties: &'node [(String, Node)], name: &str) -> Option<&'node Node> {
    properties
        .iter()
        .find_map(|(property, value)| (property == name).then_some(value))
}
