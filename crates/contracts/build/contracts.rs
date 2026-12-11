//! Generates the contracts from `contracts/schemas/` (CON-1.11, CON-1.26): reads every schema in
//! byte order of the file names, checks it against the closed subset of JSON Schema, and writes
//! `$OUT_DIR/contracts.rs` with the type, the reader and the writer of each contract, then
//! `read_and_write`, which chooses them by the contract of a document. The test schemas of
//! `build/test_schemas/` are generated the same way into `$OUT_DIR/test_contracts.rs`, with no
//! `read_and_write`. A schema the check refuses fails the build with
//! `<file>: <JSON Pointer>: <what is refused>`.

use std::fs;
use std::path::Path;

use serde_json::{Map, Value};

use super::check::{
    COMMON_FILE, Known, Refusal, SCHEMA_SUFFIX, check_sample, check_schema, form_types,
};
use super::references::CONTRACT_PREFIX;
use super::source::{
    limit_identifiers, write_contract, write_dispatch, write_form_statics, write_newtypes,
    write_sample,
};

/// The folder of the schemas, from the folder of this crate.
const SCHEMAS_PATH: &str = "../../contracts/schemas";

/// The folder of the test schemas, from the folder of this crate.
const TEST_SCHEMAS_PATH: &str = "build/test_schemas";

/// The file of the closed list of contract names (CON-1.21).
const CONTRACT_NAMES_PATH: &str = "src/document/contract_name.rs";

/// The `cfg` set when a schema of `contracts/schemas/` holds a map, which the map helpers of
/// the generated reader and writer follow (CON-1.26).
pub const MAPS_CFG: &str = "ceyx_contract_maps";

/// Reads the schemas from the crate at `manifest` and writes `contracts.rs` and
/// `test_contracts.rs` in `output`; `codes` are the codes of class `invalid_document`. Sets the
/// `cfg` [`MAPS_CFG`] when a schema of `contracts/schemas/` holds a map.
///
/// # Errors
///
/// One line: the file, the JSON Pointer of the keyword and what is refused.
pub fn generate(manifest: &Path, output: &Path, codes: Vec<String>) -> Result<(), String> {
    println!("cargo:rerun-if-changed={CONTRACT_NAMES_PATH}");
    let names_text = read(&manifest.join(CONTRACT_NAMES_PATH))?;
    let folder = manifest.join(SCHEMAS_PATH);
    let files = schema_files(&folder, SCHEMAS_PATH)?;
    let mut known = Known {
        contracts: contract_names(&names_text),
        schemas: files
            .iter()
            .filter_map(|file| file.strip_suffix(SCHEMA_SUFFIX))
            .map(str::to_owned)
            .collect(),
        forms: std::collections::BTreeMap::new(),
        codes,
    };
    let common = checked(COMMON_FILE, &read(&folder.join(COMMON_FILE))?, &known)?;
    known.forms = form_types(&common);
    let forms = common["$defs"].as_object().cloned().unwrap_or_default();
    let mut contracts = Vec::new();
    for file in files.iter().filter(|file| *file != COMMON_FILE) {
        let schema = checked(file, &read(&folder.join(file))?, &known)?;
        contracts.push((file.clone(), schema));
    }
    if holds_map(&common) || contracts.iter().any(|(_, schema)| holds_map(schema)) {
        println!("cargo::rustc-cfg={MAPS_CFG}");
    }
    write(
        output,
        "contracts.rs",
        &write_contracts(&contracts, &forms)?,
    )?;
    let test_folder = manifest.join(TEST_SCHEMAS_PATH);
    let mut samples = Vec::new();
    for file in schema_files(&test_folder, TEST_SCHEMAS_PATH)? {
        let schema = check_sample(&read(&test_folder.join(&file))?, &known)
            .map_err(|refusal| refused(&file, &refusal))?;
        samples.push((file, schema));
    }
    let source = write_all(&samples, &forms, |file, schema| {
        write_sample(
            file.strip_suffix(SCHEMA_SUFFIX).unwrap_or(file),
            schema,
            &forms,
        )
    })?;
    write(output, "test_contracts.rs", &source)
}

/// The source of `contracts.rs`: the newtypes of the common forms `forms`, the type, reader and
/// writer of each of `contracts`, then `read_and_write`, which chooses them by contract.
fn write_contracts(
    contracts: &[(String, Value)],
    forms: &Map<String, Value>,
) -> Result<String, String> {
    let source = write_all(contracts, forms, |file, schema| {
        write_contract(
            file.strip_suffix(SCHEMA_SUFFIX).unwrap_or(file),
            schema,
            forms,
        )
    })?;
    let names: Vec<&str> = contracts
        .iter()
        .map(|(file, _)| file.strip_suffix(SCHEMA_SUFFIX).unwrap_or(file))
        .collect();
    Ok(format!(
        "{}{source}{}",
        write_newtypes(forms),
        write_dispatch(&names)
    ))
}

/// The names of the schema files of `folder`, written `path`, in byte order, each announced to
/// Cargo.
fn schema_files(folder: &Path, path: &str) -> Result<Vec<String>, String> {
    println!("cargo:rerun-if-changed={path}");
    let mut files: Vec<String> = fs::read_dir(folder)
        .map_err(|error| format!("{path}: : {error}"))?
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .filter(|name| name.ends_with(SCHEMA_SUFFIX))
        .collect();
    files.sort();
    for file in &files {
        println!("cargo:rerun-if-changed={path}/{file}");
    }
    Ok(files)
}

/// The source of the statics of the forms `schemas` name, then of each schema, written by
/// `write_one`.
fn write_all(
    schemas: &[(String, Value)],
    forms: &Map<String, Value>,
    write_one: impl Fn(&str, &Value) -> Result<String, Refusal>,
) -> Result<String, String> {
    let values: Vec<&Value> = schemas.iter().map(|(_, schema)| schema).collect();
    let mut source = write_form_statics(forms, &values);
    for (file, schema) in schemas {
        limit_identifiers(schema, "", "").map_err(|pointer| {
            format!("{file}: {pointer}: the name of the limit of this field is not an identifier (CON-1.6, CON-1.13)")
        })?;
        source.push_str(&write_one(file, schema).map_err(|refusal| refused(file, &refusal))?);
    }
    Ok(source)
}

/// Whether `schema` holds a map: a schema, at any depth, whose `additionalProperties` is a
/// schema object (CON-1.26).
fn holds_map(schema: &Value) -> bool {
    match schema {
        Value::Object(object) => {
            object
                .get("additionalProperties")
                .is_some_and(Value::is_object)
                || object.values().any(holds_map)
        }
        Value::Array(items) => items.iter().any(holds_map),
        _ => false,
    }
}

/// Writes `source` in the file `name` of `output`.
fn write(output: &Path, name: &str, source: &str) -> Result<(), String> {
    fs::write(output.join(name), source).map_err(|error| format!("{name}: : {error}"))
}

/// The text of the file at `path`.
fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|error| format!("{}: : {error}", path.display()))
}

/// The schema of the file `file` whose text is `text`, checked against CON-1.26.
fn checked(file: &str, text: &str, known: &Known) -> Result<Value, String> {
    check_schema(file, text, known).map_err(|refusal| refused(file, &refusal))
}

/// The line of the refusal `refusal` of the file `file`: `<file>: <JSON Pointer>: <reason>`.
pub fn refused(file: &str, refusal: &Refusal) -> String {
    format!("{file}: {}: {}", refusal.pointer, refusal.reason)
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
