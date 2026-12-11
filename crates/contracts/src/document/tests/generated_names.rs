//! The generated names of a schema (CON-1.26): two parts of one schema that would give the
//! generated code one name fail the build, with the file and both JSON Pointers. The generator
//! is the files the build script runs, with no I/O.

#[path = "../../../build/check.rs"]
mod check;
#[path = "../../../build/contracts.rs"]
#[expect(
    dead_code,
    reason = "the build script alone calls `generate`; the test uses the line of a refusal"
)]
mod contracts;
#[path = "../../../build/names.rs"]
mod names;
#[path = "../../../build/references.rs"]
mod references;
#[path = "../../../build/rust_items.rs"]
#[expect(
    dead_code,
    reason = "the newtypes of the common forms are written only by the build script"
)]
mod rust_items;
#[path = "../../../build/rust_shapes.rs"]
mod rust_shapes;
#[path = "../../../build/rust_types.rs"]
mod rust_types;
#[path = "../../../build/schema_static.rs"]
#[expect(
    dead_code,
    reason = "the statics of the common forms are written only by the build script"
)]
mod schema_static;
#[path = "../../../build/source.rs"]
#[expect(
    dead_code,
    reason = "the common forms, the limits and the dispatch are written only by the build script"
)]
mod source;

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value};

use check::{COMMON_FILE, Known, SCHEMA_SUFFIX, check_sample, check_schema, form_types};
use contracts::refused;
use source::{write_contract, write_sample};

use crate::document::ContractName;
use crate::error::{ErrorClass, ErrorCode};

/// The folder of the schemas.
fn schemas_folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contracts/schemas")
}

/// The schema of `common.schema.json`, checked.
fn common() -> Value {
    let text = fs::read_to_string(schemas_folder().join(COMMON_FILE)).unwrap();
    let empty = Known {
        contracts: Vec::new(),
        schemas: Vec::new(),
        forms: std::collections::BTreeMap::new(),
        codes: Vec::new(),
    };
    accepted(COMMON_FILE, check_schema(COMMON_FILE, &text, &empty))
}

/// The schema of `file` the check accepted, which the test knows it accepts.
fn accepted(file: &str, checked: Result<Value, check::Refusal>) -> Value {
    checked.unwrap_or_else(|refusal| panic!("{}", refused(file, &refusal)))
}

/// The schema files of `contracts/schemas/`, sorted.
fn schema_files() -> Vec<String> {
    let mut files: Vec<String> = fs::read_dir(schemas_folder())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_str().unwrap().to_owned())
        .filter(|name| name.ends_with(SCHEMA_SUFFIX))
        .collect();
    files.sort();
    files
}

/// What the check knows: the contracts, their schemas, the common forms and the codes.
fn known() -> Known {
    Known {
        contracts: ContractName::ALL
            .iter()
            .map(|contract| contract.as_str().to_owned())
            .collect(),
        schemas: schema_files()
            .iter()
            .filter(|file| *file != COMMON_FILE)
            .filter_map(|file| file.strip_suffix(SCHEMA_SUFFIX).map(str::to_owned))
            .collect(),
        forms: form_types(&common()),
        codes: ErrorCode::ALL
            .iter()
            .filter(|code| code.class() == ErrorClass::InvalidDocument)
            .map(|code| code.as_str().to_owned())
            .collect(),
    }
}

/// The common forms, by name.
fn forms() -> Map<String, Value> {
    common()["$defs"].as_object().unwrap().clone()
}

/// The source of the test schema `sample.schema.json` of text `text`, or the line of its
/// refusal, as the build script prints it.
fn generated(text: &str) -> Result<String, String> {
    let file = "sample.schema.json";
    let schema = accepted(file, check_sample(text, &known()));
    write_sample("sample", &schema, &forms()).map_err(|refusal| refused(file, &refusal))
}

/// The `$defs` entry `drill` and the map `drill` at the root, the first draft of
/// `ceyx.view_state`.
const DRILL_TWICE: &str = r##"{
  "type": "object",
  "additionalProperties": false,
  "properties": {
    "drill": {
      "type": "object",
      "propertyNames": {"$ref": "common.schema.json#/$defs/id"},
      "additionalProperties": {"$ref": "#/$defs/drill"}
    }
  },
  "$defs": {
    "drill": {
      "type": "object",
      "additionalProperties": false,
      "properties": {"path": {"type": "string"}}
    }
  }
}"##;

#[test]
fn con_1_26_a_defs_entry_and_a_map_of_one_name_are_refused() {
    assert_eq!(
        generated(DRILL_TWICE).unwrap_err(),
        "sample.schema.json: /properties/drill: the generated name `SampleSampleDrill` is also that of /$defs/drill"
    );
}

#[test]
fn con_1_26_a_defs_entry_and_an_inline_object_of_one_name_are_refused() {
    let schema = r##"{
      "type": "object",
      "additionalProperties": false,
      "properties": {
        "other": {"$ref": "#/$defs/tab"},
        "tab": {
          "type": "object",
          "additionalProperties": false,
          "properties": {"name": {"type": "string"}}
        }
      },
      "$defs": {
        "tab": {
          "type": "object",
          "additionalProperties": false,
          "properties": {"id": {"type": "string"}}
        }
      }
    }"##;
    assert_eq!(
        generated(schema).unwrap_err(),
        "sample.schema.json: /properties/tab: the generated name `SampleSampleTab` is also that of /$defs/tab"
    );
}

#[test]
fn con_1_26_a_defs_entry_of_another_name_is_accepted() {
    let schema = DRILL_TWICE
        .replace(r##""#/$defs/drill""##, r##""#/$defs/panel_drill""##)
        .replace(r#""drill": {"#, r#""panel_drill": {"#)
        .replacen(r#""panel_drill": {"#, r#""drill": {"#, 1);
    let source = generated(&schema).unwrap();
    assert_eq!(
        source
            .matches("pub struct SampleSamplePanelDrill {")
            .count(),
        1
    );
    assert_eq!(source.matches("pub struct ").count(), 2);
    assert_eq!(source.matches("fn read_sample_sample_drill(").count(), 1);
}

#[test]
fn con_1_26_a_reference_to_a_defs_entry_of_the_same_name_is_accepted() {
    let schema = r##"{
      "type": "object",
      "additionalProperties": false,
      "properties": {"tab": {"$ref": "#/$defs/tab"}},
      "$defs": {
        "tab": {
          "type": "object",
          "additionalProperties": false,
          "properties": {"id": {"type": "string"}}
        }
      }
    }"##;
    let source = generated(schema).unwrap();
    assert_eq!(source.matches("pub struct SampleSampleTab {").count(), 1);
}

#[test]
fn con_1_26_every_schema_of_the_repository_has_distinct_generated_names() {
    let (known, forms) = (known(), forms());
    let files: Vec<String> = schema_files()
        .into_iter()
        .filter(|file| file != COMMON_FILE)
        .collect();
    assert!(files.len() >= 2);
    for file in files {
        let text = fs::read_to_string(schemas_folder().join(&file)).unwrap();
        let schema = accepted(&file, check_schema(&file, &text, &known));
        let contract = file.strip_suffix(SCHEMA_SUFFIX).unwrap();
        if let Err(refusal) = write_contract(contract, &schema, &forms) {
            panic!("{}", refused(&file, &refusal));
        }
    }
}
