//! The schema check of the build script (CON-1.26), on schemas written here and on every
//! schema of `contracts/schemas/`. The check is the file the build script runs, with no I/O.

#[path = "../../../build/check.rs"]
mod check;

use std::fs;
use std::path::Path;

use check::{COMMON_FILE, Known, check_schema, form_types};

use crate::document::ContractName;

/// The folder of the schemas.
fn schemas_folder() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contracts/schemas")
}

/// The names of the contracts and the forms of `common.schema.json`.
fn known() -> Known {
    let text = fs::read_to_string(schemas_folder().join(COMMON_FILE)).unwrap();
    let empty = Known {
        contracts: Vec::new(),
        forms: std::collections::BTreeMap::new(),
    };
    let common = check_schema(COMMON_FILE, &text, &empty)
        .unwrap_or_else(|refusal| panic!("{}: {}", refusal.pointer, refusal.reason));
    Known {
        contracts: ContractName::ALL
            .iter()
            .map(|contract| contract.as_str().to_owned())
            .collect(),
        forms: form_types(&common),
    }
}

/// The pointer of the refusal of `schema` read as the file `file_name`.
fn refused_at(file_name: &str, schema: &str) -> String {
    match check_schema(file_name, schema, &known()) {
        Ok(_) => panic!("accepted: {schema}"),
        Err(refusal) => {
            assert!(!refusal.reason.is_empty());
            refusal.pointer
        }
    }
}

/// The pointer of the refusal of the `ceyx.error` schema whose property `a` is `property`.
fn property_refused_at(property: &str) -> String {
    let schema = format!(
        r#"{{"type":"object","additionalProperties":false,"properties":{{"a":{property}}}}}"#
    );
    refused_at("ceyx.error.schema.json", &schema)
}

#[test]
fn con_1_26_a_keyword_outside_the_table_is_refused() {
    let at = property_refused_at(r#"{"type":"string","format":"uuid"}"#);
    assert_eq!(at, "/properties/a/format");
}

#[test]
fn con_1_26_additional_properties_true_is_refused() {
    let schema = r#"{"type":"object","additionalProperties":true}"#;
    assert_eq!(
        refused_at("ceyx.error.schema.json", schema),
        "/additionalProperties"
    );
}

#[test]
fn con_1_26_a_pattern_outside_the_table_is_refused() {
    let at = property_refused_at(r#"{"type":"string","pattern":"^[a-z]+$"}"#);
    assert_eq!(at, "/properties/a/pattern");
}

#[test]
fn con_1_26_a_reference_beside_another_keyword_is_refused() {
    let at = property_refused_at(r#"{"type":"string","$ref":"common.schema.json#/$defs/id"}"#);
    assert_eq!(at, "/properties/a/$ref");
}

#[test]
fn con_1_26_a_const_that_is_not_a_string_is_refused() {
    assert_eq!(property_refused_at(r#"{"const":1}"#), "/properties/a/const");
}

#[test]
fn con_1_26_other_forms_outside_the_table_are_refused() {
    let cases = [
        (r#"{"enum":["a",2]}"#, "/properties/a/enum"),
        (r#"{"type":"number"}"#, "/properties/a/type"),
        (
            r#"{"type":"string","maxLength":1.5}"#,
            "/properties/a/maxLength",
        ),
        (
            r#"{"$ref":"common.schema.json#/$defs/nothing"}"#,
            "/properties/a/$ref",
        ),
        (r#"{"$ref":"other.schema.json"}"#, "/properties/a/$ref"),
        (
            r#"{"type":"array","items":{"oneOf":[{"type":"string"},{"type":"string"}]}}"#,
            "/properties/a/items/oneOf",
        ),
        (r#"{"$id":"inner"}"#, "/properties/a/$id"),
        (r#"{"$defs":{}}"#, "/properties/a/$defs"),
    ];
    for (property, pointer) in cases {
        assert_eq!(property_refused_at(property), pointer, "{property}");
    }
}

#[test]
fn con_1_26_conditions_outside_the_table_are_refused() {
    let wrap = |all_of: &str| {
        format!(
            r#"{{"type":"object","properties":{{"a":{{"type":"string"}},"b":{{"type":"string"}}}},"allOf":[{all_of}]}}"#
        )
    };
    let cases = [
        (
            r#"{"if":{"required":["a"]},"then":{"not":{"required":["a","b"]}}}"#,
            "/allOf/0/then/not/required",
        ),
        (
            r#"{"if":{"properties":{"a":{"type":"string"}}},"then":{"required":["b"]}}"#,
            "/allOf/0/if/properties/a/type",
        ),
        (r#"{"then":{"required":["b"]}}"#, "/allOf/0/then"),
        (
            r#"{"if":{"required":["c"]},"then":{"required":["b"]}}"#,
            "/allOf/0/if/required",
        ),
        (
            r#"{"if":{"required":["a"]},"then":{"properties":{"b":{"maxLength":3}}}}"#,
            "/allOf/0/then/properties/b/maxLength",
        ),
        (r#"{"type":"object"}"#, "/allOf/0/type"),
    ];
    for (all_of, pointer) in cases {
        assert_eq!(
            refused_at("ceyx.error.schema.json", &wrap(all_of)),
            pointer,
            "{all_of}"
        );
    }
}

#[test]
fn con_1_26_a_file_that_is_not_json_or_names_no_contract_is_refused() {
    assert_eq!(refused_at("ceyx.error.schema.json", "{"), "");
    assert_eq!(refused_at("ceyx.unknown.schema.json", "{}"), "");
}

#[test]
fn con_1_26_every_schema_of_the_repository_is_accepted() {
    let known = known();
    let mut names: Vec<String> = fs::read_dir(schemas_folder())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_str().unwrap().to_owned())
        .filter(|name| name.ends_with(".schema.json"))
        .collect();
    names.sort();
    assert!(names.len() >= 3);
    for name in names {
        let text = fs::read_to_string(schemas_folder().join(&name)).unwrap();
        if let Err(refusal) = check_schema(&name, &text, &known) {
            panic!("{name}: {}: {}", refusal.pointer, refusal.reason);
        }
    }
}
