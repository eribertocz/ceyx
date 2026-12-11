//! Writes the Rust source of the schemas: the common forms, then each contract or test schema
//! with its statics, its types and its public reader and writer.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use serde_json::{Map, Value};

use super::check::{COMMON_FILE, FORM_REFERENCE, LOCAL_REFERENCE, Refusal};
use super::references::{
    CONTRACT_PREFIX, FORM_PREFIX, collect_targets, contract_static, entry_static, reached_entries,
    upper_name,
};
use super::rust_items::{Items, pascal_case, snake_case};
use super::rust_types::Contract;
use super::schema_static::{IDENTIFIER_FORM, Statics, pattern_function};

/// The path of the module of the documents, which the public readers name.
const PATH_DOCUMENT: &str = "crate::document";

/// The newtypes of the common forms that are texts.
pub fn write_newtypes(forms: &Map<String, Value>) -> String {
    let mut items = Items::default();
    for (form, schema) in forms {
        if form != IDENTIFIER_FORM && schema["type"] == "string" {
            let documentation = schema["title"].as_str().map_or_else(
                || format!("The common form `{form}` of `{COMMON_FILE}` (CON-1.23)."),
                |title| format!("{title}."),
            );
            items.newtype(&pascal_case(form), &documentation, &form_condition(schema));
        }
    }
    items.source
}

/// The statics of the common forms that `schemas` name, and of the forms those name.
pub fn write_form_statics(forms: &Map<String, Value>, schemas: &[&Value]) -> String {
    let mut reached = BTreeSet::new();
    for schema in schemas {
        collect_targets(schema, FORM_REFERENCE, &mut reached);
    }
    let mut waiting: Vec<String> = reached.iter().cloned().collect();
    while let Some(form) = waiting.pop() {
        let mut found = BTreeSet::new();
        collect_targets(&forms[&form], LOCAL_REFERENCE, &mut found);
        waiting.extend(
            found
                .into_iter()
                .filter(|name| reached.insert(name.clone())),
        );
    }
    let own = String::new();
    let statics = Statics {
        own: &own,
        prefix: FORM_PREFIX,
    };
    reached
        .iter()
        .filter_map(|form| Some(statics.write_form(form, forms.get(form)?)))
        .collect()
}

/// The condition, an expression of `text`, that the newtype of the common form `schema`
/// checks: its pattern and its lengths; empty when it has none.
fn form_condition(schema: &Value) -> String {
    let mut conditions = Vec::new();
    if let Some(pattern) = schema["pattern"].as_str() {
        conditions.push(format!("{}(text)", pattern_function(pattern)));
    }
    if let Some(minimum) = schema["minLength"].as_u64() {
        conditions.push(format!("text.chars().count() >= {minimum}"));
    }
    if let Some(maximum) = schema["maxLength"].as_u64() {
        conditions.push(format!("text.chars().count() <= {maximum}"));
    }
    conditions.join(" && ")
}

/// Checks that every `maxLength` and `maxItems` of `schema`, at `pointer`, inside the field
/// `field`, names its limit with an identifier: `<field>_length` or `<field>_items`. The field
/// of an item is its list, and the field of an entry is its map (CON-1.13).
///
/// # Errors
///
/// The pointer of the first that does not.
pub fn limit_identifiers(schema: &Value, field: &str, pointer: &str) -> Result<(), String> {
    for (keyword, suffix) in [("maxLength", "_length"), ("maxItems", "_items")] {
        if schema.get(keyword).is_some() && !is_identifier(&format!("{field}{suffix}")) {
            return Err(format!("{pointer}/{keyword}"));
        }
    }
    for (name, property) in schema["properties"].as_object().into_iter().flatten() {
        limit_identifiers(property, name, &format!("{pointer}/properties/{name}"))?;
    }
    if let Some(items) = schema.get("items") {
        limit_identifiers(items, field, &format!("{pointer}/items"))?;
    }
    if let Some(entries) = schema
        .get("additionalProperties")
        .filter(|entries| entries.is_object())
    {
        limit_identifiers(entries, field, &format!("{pointer}/additionalProperties"))?;
    }
    for (index, alternative) in schema["oneOf"].as_array().into_iter().flatten().enumerate() {
        limit_identifiers(alternative, field, &format!("{pointer}/oneOf/{index}"))?;
    }
    for (name, entry) in schema["$defs"].as_object().into_iter().flatten() {
        limit_identifiers(entry, field, &format!("{pointer}/$defs/{name}"))?;
    }
    Ok(())
}

/// Whether `text` has the form of an identifier (CON-1.6).
fn is_identifier(text: &str) -> bool {
    (2..=64).contains(&text.len())
        && text
            .bytes()
            .next()
            .is_some_and(|byte| byte.is_ascii_lowercase())
        && text
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
}

/// The statics, types, reader and writer of one schema file.
struct Written {
    /// The source of the statics and types.
    source: String,
    /// The static of the whole schema.
    own: String,
    /// The type of the whole document.
    root: String,
}

/// Writes the statics and types of the schema `schema` of `name`, whose types are named after
/// `base` and whose statics start with `upper`.
fn write_schema(
    name: &str,
    base: &str,
    upper: &str,
    schema: &Value,
    forms: &Map<String, Value>,
) -> Result<Written, Refusal> {
    let own = format!("{upper}_SCHEMA");
    let prefix = format!("{upper}_DEF");
    let statics = Statics {
        own: &own,
        prefix: &prefix,
    };
    let documentation = format!("The schema of `{name}`.");
    let mut source = statics.write(&own, &documentation, schema, false);
    for entry in reached_entries(schema, LOCAL_REFERENCE) {
        let entry_documentation = format!("The entry `{entry}` of the `$defs` of `{name}`.");
        let entry_schema = &schema["$defs"][&entry];
        let entry_name = entry_static(&prefix, &entry);
        source.push_str(&statics.write(&entry_name, &entry_documentation, entry_schema, false));
    }
    let mut types = Contract::new(name, base, schema, forms, (own.clone(), prefix.clone()));
    types.write_root()?;
    source.push_str(&types.items.source);
    Ok(Written {
        source,
        own,
        root: types.root_type().to_owned(),
    })
}

/// The source of the contract `contract` of schema `schema`: its statics, its types and its
/// public reader and writer.
///
/// # Errors
///
/// A common form the generator cannot type, or two parts of the schema that would give the
/// generated code one name (CON-1.26): the second part, and the first in its reason.
pub fn write_contract(
    contract: &str,
    schema: &Value,
    forms: &Map<String, Value>,
) -> Result<String, Refusal> {
    let short = contract.strip_prefix(CONTRACT_PREFIX).unwrap_or(contract);
    let base = pascal_case(short);
    let snake = snake_case(&base);
    let static_name = contract_static(contract);
    let upper = static_name.trim_end_matches("_SCHEMA");
    let Written {
        mut source,
        own,
        root,
    } = write_schema(contract, &base, upper, schema, forms)?;
    let root_snake = snake_case(&root);
    let _ = write!(
        source,
        "/// Reads a document of `{contract}` with its schema: the schema part of strict reading\n/// (CON-1.2, CON-1.26), on a document [`{PATH_DOCUMENT}::read_document`] accepted.\n///\n/// # Errors\n///\n/// The rejection holds every finding of the schema, sorted and capped (CON-1.19).\npub fn read_{snake}(document: &{PATH_DOCUMENT}::ReadDocument) -> Result<{root}, {PATH_DOCUMENT}::Rejection> {{\n    check::read_contract(document, &{own}, read_{root_snake})\n}}\n\n/// Writes a document of `{contract}`: the tree whose canonical form is the document (CON-1.5,\n/// CON-1.18).\n#[must_use]\npub fn write_{snake}(document: &{root}) -> {PATH_DOCUMENT}::Node {{\n    write_{root_snake}(document)\n}}\n"
    );
    Ok(source)
}

/// The source of the test schema `name` of schema `schema`: as a contract, but its reader takes
/// a tree and the positions of its places.
///
/// # Errors
///
/// A common form the generator cannot type, or two parts of the schema that would give the
/// generated code one name (CON-1.26): the second part, and the first in its reason.
pub fn write_sample(
    name: &str,
    schema: &Value,
    forms: &Map<String, Value>,
) -> Result<String, Refusal> {
    let base = format!("Sample{}", pascal_case(name));
    let snake = snake_case(&base);
    let upper = upper_name(&snake);
    let Written {
        mut source,
        own,
        root,
    } = write_schema(name, &base, &upper, schema, forms)?;
    let root_snake = snake_case(&root);
    let _ = write!(
        source,
        "/// Reads a tree with the test schema `{name}`; `position_of` gives the position of each place.\n///\n/// # Errors\n///\n/// The rejection holds every finding of the schema, sorted and capped (CON-1.19).\npub fn read_{snake}(tree: &{PATH_DOCUMENT}::Node, position_of: &dyn Fn(&{PATH_DOCUMENT}::JsonPointer) -> {PATH_DOCUMENT}::DocumentPosition) -> Result<{root}, {PATH_DOCUMENT}::Rejection> {{\n    check::read_tree(tree, position_of, &{own}, read_{root_snake})\n}}\n\n/// Writes a tree of the test schema `{name}`.\n#[must_use]\npub fn write_{snake}(document: &{root}) -> {PATH_DOCUMENT}::Node {{\n    write_{root_snake}(document)\n}}\n"
    );
    Ok(source)
}

/// The source of the public `read_and_write`, which chooses the reader and the writer of a
/// document by its contract (CON-1.18, CON-1.26): one arm for each of `contracts`, in their
/// order, and `None` for a contract without a schema.
pub fn write_dispatch(contracts: &[&str]) -> String {
    let mut source = format!(
        "/// Reads `document` with the schema of its contract and writes it again (CON-1.18): `None` when\n/// its contract has no schema.\n#[must_use]\npub fn read_and_write(document: &{PATH_DOCUMENT}::ReadDocument) -> Option<Result<{PATH_DOCUMENT}::Node, {PATH_DOCUMENT}::Rejection>> {{\n    match document.contract().as_str() {{\n"
    );
    for contract in contracts {
        let short = contract.strip_prefix(CONTRACT_PREFIX).unwrap_or(contract);
        let snake = snake_case(&pascal_case(short));
        let _ = writeln!(
            source,
            "        \"{contract}\" => Some(read_{snake}(document).map(|read| write_{snake}(&read))),"
        );
    }
    source.push_str("        _ => None,\n    }\n}\n");
    source
}
