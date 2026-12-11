//! Generates the contracts from `contracts/schemas/` (CON-1.11, CON-1.26): reads every schema in
//! byte order of the file names, checks it against the closed subset of JSON Schema, and writes
//! `$OUT_DIR/contracts.rs` with the type, the reader and the writer of each contract. A schema
//! the check refuses fails the build with `<file>: <JSON Pointer>: <what is refused>`.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use serde_json::{Map, Value};

use super::check::{COMMON_FILE, FORM_REFERENCE, Known, SCHEMA_SUFFIX, check_schema, form_types};
use super::rust_items::{Items, pascal_case, snake_case};
use super::rust_types::Contract;
use super::schema_static::{
    IDENTIFIER_FORM, pattern_function, write_contract_static, write_form_static,
};

/// The folder of the schemas, from the folder of this crate.
const SCHEMAS_PATH: &str = "../../contracts/schemas";

/// The file of the closed list of contract names (CON-1.21).
const CONTRACT_NAMES_PATH: &str = "src/document/contract_name.rs";

/// The start of the name of every contract Ceyx owns.
const CONTRACT_PREFIX: &str = "ceyx.";

/// Reads the schemas from the crate at `manifest` and writes `contracts.rs` in `output`.
///
/// # Errors
///
/// One line: the file, the JSON Pointer of the keyword and what is refused.
pub fn generate(manifest: &Path, output: &Path) -> Result<(), String> {
    let folder = manifest.join(SCHEMAS_PATH);
    println!("cargo:rerun-if-changed={SCHEMAS_PATH}");
    println!("cargo:rerun-if-changed={CONTRACT_NAMES_PATH}");
    let names_text = read(&manifest.join(CONTRACT_NAMES_PATH))?;
    let mut files: Vec<String> = fs::read_dir(&folder)
        .map_err(|error| format!("{SCHEMAS_PATH}: : {error}"))?
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .filter(|name| name.ends_with(SCHEMA_SUFFIX))
        .collect();
    files.sort();
    for file in &files {
        println!("cargo:rerun-if-changed={SCHEMAS_PATH}/{file}");
    }
    let mut known = Known {
        contracts: contract_names(&names_text),
        forms: std::collections::BTreeMap::new(),
    };
    let common = checked(&folder, COMMON_FILE, &known)?;
    known.forms = form_types(&common);
    let mut contracts = Vec::new();
    for file in files.iter().filter(|file| *file != COMMON_FILE) {
        contracts.push((file.clone(), checked(&folder, file, &known)?));
    }
    let source = write_source(&common, &contracts)?;
    let target = output.join("contracts.rs");
    fs::write(&target, source).map_err(|error| format!("contracts.rs: : {error}"))
}

/// The text of the file at `path`.
fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|error| format!("{}: : {error}", path.display()))
}

/// The schema of the file `file` of `folder`, checked against CON-1.26.
fn checked(folder: &Path, file: &str, known: &Known) -> Result<Value, String> {
    let text = read(&folder.join(file))?;
    check_schema(file, &text, known)
        .map_err(|refusal| format!("{file}: {}: {}", refusal.pointer, refusal.reason))
}

/// The names of the closed list of `ContractName`, read from its source `text`: the texts of
/// its lines `Variant => "ceyx.<name>",`.
fn contract_names(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|line| {
            let (_, name) = line.trim().split_once(" => \"")?;
            let name = name.strip_suffix("\",")?;
            name.starts_with(CONTRACT_PREFIX).then(|| name.to_owned())
        })
        .collect()
}

/// The Rust source of every contract of `contracts`, with the common forms of `common`.
fn write_source(common: &Value, contracts: &[(String, Value)]) -> Result<String, String> {
    let forms = common["$defs"].as_object().cloned().unwrap_or_default();
    let mut referenced = BTreeSet::new();
    for (_, schema) in contracts {
        collect_forms(schema, &mut referenced);
    }
    let mut source = String::new();
    let mut items = Items::default();
    for (form, schema) in &forms {
        if form != IDENTIFIER_FORM && schema["type"] == "string" {
            let documentation = schema["title"].as_str().map_or_else(
                || format!("The common form `{form}` of `{COMMON_FILE}` (CON-1.23)."),
                |title| format!("{title}."),
            );
            items.newtype(&pascal_case(form), &documentation, &form_condition(schema));
        }
        if referenced.contains(form) {
            source.push_str(&write_form_static(form, schema));
        }
    }
    source.push_str(&items.source);
    for (file, schema) in contracts {
        let contract = file.strip_suffix(SCHEMA_SUFFIX).unwrap_or(file);
        limit_identifiers(schema, "", "").map_err(|pointer| {
            format!("{file}: {pointer}: the name of the limit of this field is not an identifier (CON-1.6, CON-1.13)")
        })?;
        source.push_str(
            &write_contract(contract, schema, &forms)
                .map_err(|reason| format!("{file}: : {reason}"))?,
        );
    }
    Ok(source)
}

/// Adds to `forms` every common form `schema` names in a `$ref`.
fn collect_forms(schema: &Value, forms: &mut BTreeSet<String>) {
    match schema {
        Value::Object(object) => {
            if let Some(form) = object
                .get("$ref")
                .and_then(Value::as_str)
                .and_then(|target| target.strip_prefix(FORM_REFERENCE))
            {
                forms.insert(form.to_owned());
            }
            object
                .values()
                .for_each(|inner| collect_forms(inner, forms));
        }
        Value::Array(list) => list.iter().for_each(|inner| collect_forms(inner, forms)),
        _ => {}
    }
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
/// `field`, names its limit with an identifier: `<field>_length` or `<field>_items`.
///
/// # Errors
///
/// The pointer of the first that does not.
fn limit_identifiers(schema: &Value, field: &str, pointer: &str) -> Result<(), String> {
    for (keyword, suffix) in [("maxLength", "_length"), ("maxItems", "_items")] {
        if schema.get(keyword).is_some() && !is_identifier(&format!("{field}{suffix}")) {
            return Err(format!("{pointer}/{keyword}"));
        }
    }
    if let Some(properties) = schema["properties"].as_object() {
        for (name, property) in properties {
            limit_identifiers(property, name, &format!("{pointer}/properties/{name}"))?;
        }
    }
    if let Some(items) = schema.get("items") {
        limit_identifiers(items, field, &format!("{pointer}/items"))?;
    }
    for (index, alternative) in schema["oneOf"].as_array().into_iter().flatten().enumerate() {
        limit_identifiers(alternative, field, &format!("{pointer}/oneOf/{index}"))?;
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

/// The source of the contract `contract` of schema `schema`: its static schema, its types and
/// its public reader and writer.
fn write_contract(
    contract: &str,
    schema: &Value,
    forms: &Map<String, Value>,
) -> Result<String, String> {
    let short = contract.strip_prefix(CONTRACT_PREFIX).unwrap_or(contract);
    let base = pascal_case(short);
    let snake = snake_case(&base);
    let static_name = format!("{}_SCHEMA", snake.to_uppercase());
    let mut types = Contract::new(contract, &base, forms);
    types.write_root(schema, &base)?;
    let root = types.root_type().to_owned();
    let root_snake = snake_case(&root);
    let mut source = write_contract_static(contract, &static_name, schema);
    source.push_str(&types.items.source);
    let _ = write!(
        source,
        "/// Reads a document of `{contract}` with its schema: the schema part of strict reading\n/// (CON-1.2, CON-1.26), on a document [`crate::document::read_document`] accepted.\n///\n/// # Errors\n///\n/// The rejection holds every finding of the schema, sorted and capped (CON-1.19).\npub fn read_{snake}(document: &crate::document::ReadDocument) -> Result<{root}, crate::document::Rejection> {{\n    check::read_contract(document, &{static_name}, read_{root_snake})\n}}\n\n/// Writes a document of `{contract}`: the tree whose canonical form is the document (CON-1.5,\n/// CON-1.18).\n#[must_use]\npub fn write_{snake}(document: &{root}) -> crate::document::Node {{\n    write_{root_snake}(document)\n}}\n"
    );
    Ok(source)
}
