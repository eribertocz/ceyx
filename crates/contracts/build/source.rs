//! Writes the Rust source of the schemas: the common forms, then each contract or test schema
//! with its statics, its types and its public reader and writer.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use serde_json::{Map, Value};

use super::check::{COMMON_FILE, FORM_REFERENCE, LOCAL_REFERENCE, Refusal, VALUES_KEYWORD};
use super::references::{
    CONTRACT_PREFIX, FORM_PREFIX, Target, collect_targets, contract_static, entry_static,
    reached_entries, upper_name,
};
use super::rust_items::{Items, pascal_case, snake_case};
use super::rust_types::Contract;
use super::schema_static::{IDENTIFIER_FORM, Statics, conditions_of, pattern_function};

/// The path of the module of the documents, which the public readers name.
const PATH_DOCUMENT: &str = "crate::document";

/// The type of the places a schema marks as values of Accipiter (CON-1.27).
const MARKED_PLACES: &str = "crate::document::MarkedPlaces";

/// The contract whose values are checked against their columns after its schema (CON-1.27).
const CONTRACT_OF_VALUES: &str = "ceyx.panel_result";

/// The static of the marked places of the contract `contract`.
fn contract_marks(contract: &str) -> String {
    format!(
        "{}_MARKS",
        contract_static(contract).trim_end_matches("_SCHEMA")
    )
}

/// The names of the statics of the marked places of one schema file.
struct MarkNames<'names> {
    /// The static of the whole schema.
    own: &'names str,
    /// The start of the statics of its `$defs` entries.
    prefix: &'names str,
    /// The contracts whose schemas hold `x-ceyx-values`.
    contracts: &'names BTreeSet<String>,
}

impl MarkNames<'_> {
    /// The static `name`, documented by `documentation`, of the marked places of `schema`.
    fn write(&self, name: &str, documentation: &str, schema: &Value) -> String {
        format!(
            "#[doc = {documentation:?}]\npub(crate) static {name}: {MARKED_PLACES} = {};\n",
            self.literal(schema)
        )
    }

    /// The literal of the marked places of `schema`, in the form of the schema.
    fn literal(&self, schema: &Value) -> String {
        let object = schema.as_object().cloned().unwrap_or_default();
        let properties: Vec<String> = object
            .get("properties")
            .and_then(Value::as_object)
            .into_iter()
            .flatten()
            .filter_map(|(name, inner)| Some(format!("({name:?}, {})", self.reference(inner)?)))
            .collect();
        let inner = |keyword: &str| {
            object
                .get(keyword)
                .filter(|inner| inner.is_object())
                .and_then(|inner| self.reference(inner))
                .map_or_else(|| "None".to_owned(), |found| format!("Some({found})"))
        };
        let branches = conditions_of(&object)
            .into_iter()
            .flat_map(|condition| [condition.get("then"), condition.get("else")])
            .flatten()
            .filter(|branch| branch.get("$ref").is_some());
        let also: Vec<String> = object
            .get("oneOf")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .chain(branches)
            .filter_map(|alternative| self.reference(alternative))
            .collect();
        format!(
            "{MARKED_PLACES} {{ marked: {}, properties: &[{}], items: {}, entries: {}, also: &[{}] }}",
            object.contains_key(VALUES_KEYWORD),
            properties.join(", "),
            inner("items"),
            inner("additionalProperties"),
            also.join(", "),
        )
    }

    /// A reference to the marked places of `schema`: the static of what its `$ref` names, or a
    /// literal; `None` for a common form, or a contract whose schema holds no `x-ceyx-values`.
    fn reference(&self, schema: &Value) -> Option<String> {
        let Some(target) = schema["$ref"].as_str() else {
            return Some(format!("&{}", self.literal(schema)));
        };
        match Target::of(target) {
            Target::Form(_) => None,
            Target::Local(entry) => Some(format!("&{}_MARKS", entry_static(self.prefix, entry))),
            Target::Itself => Some(format!("&{}_MARKS", self.own)),
            Target::Contract(contract) => self
                .contracts
                .contains(contract)
                .then(|| format!("&{}", contract_marks(contract))),
        }
    }
}

/// The source of the marked places of the contract `contract` of schema `schema` (CON-1.27);
/// `holding` are the contracts whose schemas hold `x-ceyx-values`.
pub fn write_contract_marks(contract: &str, schema: &Value, holding: &BTreeSet<String>) -> String {
    let upper = contract_marks(contract);
    let upper = upper.trim_end_matches("_MARKS");
    write_marks(contract, upper, schema, holding)
}

/// The source of the marked places of the test schema `name` of schema `schema` (CON-1.27);
/// `holding` are the contracts whose schemas hold `x-ceyx-values`.
pub fn write_sample_marks(name: &str, schema: &Value, holding: &BTreeSet<String>) -> String {
    let upper = upper_name(&snake_case(&format!("Sample{}", pascal_case(name))));
    write_marks(name, &upper, schema, holding)
}

/// The source of the marked places of the schema `schema` of `name`, whose statics start with
/// `upper`, as those of its schema and its `$defs` entries do.
fn write_marks(name: &str, upper: &str, schema: &Value, holding: &BTreeSet<String>) -> String {
    let prefix = format!("{upper}_DEF");
    let prefix = prefix.as_str();
    let names = MarkNames {
        own: upper,
        prefix,
        contracts: holding,
    };
    let documentation = format!("The places the schema of `{name}` marks (CON-1.27).");
    let mut source = names.write(&format!("{upper}_MARKS"), &documentation, schema);
    for entry in reached_entries(schema, LOCAL_REFERENCE) {
        let documentation =
            format!("The places the entry `{entry}` of the `$defs` of `{name}` marks (CON-1.27).");
        let static_name = format!("{}_MARKS", entry_static(prefix, &entry));
        source.push_str(&names.write(&static_name, &documentation, &schema["$defs"][&entry]));
    }
    source
}

/// The source of the lookup of the marked places of each contract (CON-1.27): one row for each
/// of `contracts` whose schema holds `x-ceyx-values`.
pub fn write_marked_lookup(contracts: &[&str], holding: &BTreeSet<String>) -> String {
    let rows: Vec<String> = contracts
        .iter()
        .filter(|contract| holding.contains(**contract))
        .map(|contract| format!("({contract:?}, &{})", contract_marks(contract)))
        .collect();
    format!(
        "/// The places each contract marks as values of Accipiter (CON-1.27).\nstatic MARKED_PLACES: [(&str, &{MARKED_PLACES}); {}] = [{}];\n",
        rows.len(),
        rows.join(", ")
    )
}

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
    let then = if contract == CONTRACT_OF_VALUES {
        ".and_then(|read| result_cells::check(document).map(|()| read))"
    } else {
        ""
    };
    let _ = write!(
        source,
        "/// Reads a document of `{contract}` with its schema: the schema part of strict reading\n/// (CON-1.2, CON-1.26), on a document [`{PATH_DOCUMENT}::read_document`] accepted.\n///\n/// # Errors\n///\n/// The rejection holds every finding of the schema, sorted and capped (CON-1.19).\npub fn read_{snake}(document: &{PATH_DOCUMENT}::ReadDocument) -> Result<{root}, {PATH_DOCUMENT}::Rejection> {{\n    check::read_contract(document, &{own}, read_{root_snake}){then}\n}}\n\n/// Writes a document of `{contract}`: the tree whose canonical form is the document (CON-1.5,\n/// CON-1.18).\n#[must_use]\npub fn write_{snake}(document: &{root}) -> {PATH_DOCUMENT}::Node {{\n    write_{root_snake}(document)\n}}\n"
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
/// document by its contract (CON-1.18, CON-1.26): a table with one row for each of `contracts`,
/// in their order, and a lookup in it that gives `None` for a contract without a schema. The
/// table keeps the size of the function the same however many contracts have a schema (ENG-3.5).
pub fn write_dispatch(contracts: &[&str]) -> String {
    let rows: Vec<String> = contracts
        .iter()
        .map(|contract| {
            let short = contract.strip_prefix(CONTRACT_PREFIX).unwrap_or(contract);
            let snake = snake_case(&pascal_case(short));
            format!("    ({contract:?}, |document| read_{snake}(document).map(|read| write_{snake}(&read))),\n")
        })
        .collect();
    format!(
        "/// Reads a document with the schema of its contract and writes it again (CON-1.18).\ntype ReadAndWrite = fn(&{PATH_DOCUMENT}::ReadDocument) -> Result<{PATH_DOCUMENT}::Node, {PATH_DOCUMENT}::Rejection>;\n\n/// The reader and writer of each contract that has a schema (CON-1.18, CON-1.26).\nstatic READ_AND_WRITE: [(&str, ReadAndWrite); {count}] = [\n{rows}];\n\n/// Reads `document` with the schema of its contract and writes it again (CON-1.18): `None` when\n/// its contract has no schema.\n#[must_use]\npub fn read_and_write(document: &{PATH_DOCUMENT}::ReadDocument) -> Option<Result<{PATH_DOCUMENT}::Node, {PATH_DOCUMENT}::Rejection>> {{\n    let contract = document.contract();\n    READ_AND_WRITE\n        .iter()\n        .find(|(name, _)| *name == contract.as_str())\n        .map(|(_, read_and_write)| read_and_write(document))\n}}\n",
        count = rows.len(),
        rows = rows.concat(),
    )
}
