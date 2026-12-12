//! The schema check of the build script (CON-1.26), on schemas written here and on every
//! schema of `contracts/schemas/`. The check is the file the build script runs, with no I/O.

#[path = "../../../build/check.rs"]
pub(super) mod check;

use std::fs;
use std::path::Path;

use check::{
    COMMON_FILE, IDENTIFIER_FAILURE_FORMS, Known, RAW_IDENTIFIER_KEYWORDS, check_sample,
    check_schema, form_types,
};

use crate::document::ContractName;
use crate::error::{ErrorClass, ErrorCode};

/// The folder of the schemas.
fn schemas_folder() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contracts/schemas")
}

/// The names of the contracts and the forms of `common.schema.json`.
fn known() -> Known {
    let text = fs::read_to_string(schemas_folder().join(COMMON_FILE)).unwrap();
    let empty = Known {
        contracts: Vec::new(),
        schemas: Vec::new(),
        forms: std::collections::BTreeMap::new(),
        codes: Vec::new(),
    };
    let common = check_schema(COMMON_FILE, &text, &empty)
        .unwrap_or_else(|refusal| panic!("{}: {}", refusal.pointer, refusal.reason));
    Known {
        contracts: ContractName::ALL
            .iter()
            .map(|contract| contract.as_str().to_owned())
            .collect(),
        schemas: contract_schemas(),
        forms: form_types(&common),
        codes: ErrorCode::ALL
            .iter()
            .filter(|code| code.class() == ErrorClass::InvalidDocument)
            .map(|code| code.as_str().to_owned())
            .collect(),
    }
}

/// The contracts that have a schema file in `contracts/schemas/`, sorted.
fn contract_schemas() -> Vec<String> {
    let mut contracts: Vec<String> = fs::read_dir(schemas_folder())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_str().unwrap().to_owned())
        .filter(|name| name != COMMON_FILE)
        .filter_map(|name| name.strip_suffix(".schema.json").map(str::to_owned))
        .collect();
    contracts.sort();
    contracts
}

/// The pointer of the refusal of the test schema `schema`.
fn sample_refused_at(schema: &str) -> String {
    match check_sample(schema, &known()) {
        Ok(_) => panic!("accepted: {schema}"),
        Err(refusal) => {
            assert!(!refusal.reason.is_empty());
            refusal.pointer
        }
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

#[test]
fn con_1_26_a_reference_to_a_missing_entry_or_schema_is_refused() {
    let missing_entry = r##"{"type":"object","properties":{"a":{"$ref":"#/$defs/missing"}},"$defs":{"present":{"type":"string"}}}"##;
    assert_eq!(sample_refused_at(missing_entry), "/properties/a/$ref");
    let schemas = contract_schemas();
    let without_schema = ContractName::ALL
        .iter()
        .map(|contract| contract.as_str())
        .find(|name| !schemas.iter().any(|schema| schema == name))
        .unwrap();
    let missing_contract = format!(
        r#"{{"type":"object","properties":{{"a":{{"$ref":"{without_schema}.schema.json"}}}}}}"#
    );
    assert_eq!(sample_refused_at(&missing_contract), "/properties/a/$ref");
    let nested = r##"{"$defs":{"a":{"type":"array","items":{"$ref":"#/$defs/b"}}}}"##;
    assert_eq!(sample_refused_at(nested), "/$defs/a/items/$ref");
}

#[test]
fn con_1_26_a_code_outside_the_registry_or_its_class_is_refused() {
    let with_code = |code: &str| {
        format!(
            r#"{{"type":"object","properties":{{"a":{{"enum":["x"],"x-ceyx-code":"{code}"}}}}}}"#
        )
    };
    let not_a_code = with_code(concat!("CYX", "_NOT_A_CODE"));
    assert_eq!(sample_refused_at(&not_a_code), "/properties/a/x-ceyx-code");
    let other_class = with_code(ErrorCode::INTERNAL.as_str());
    assert_eq!(sample_refused_at(&other_class), "/properties/a/x-ceyx-code");
    let alone = r#"{"type":"object","properties":{"a":{"type":"string","x-ceyx-code":"CYX_CON_TYPE_UNKNOWN"}}}"#;
    assert_eq!(sample_refused_at(alone), "/properties/a/x-ceyx-code");
}

#[test]
fn con_1_26_the_forms_of_the_wider_table_are_accepted_or_refused_by_their_column() {
    let on_a_list = r#"{"type":"array","maxProperties":1}"#;
    assert_eq!(sample_refused_at(on_a_list), "/maxProperties");
    let enum_of_booleans = r#"{"enum":[true]}"#;
    assert_eq!(sample_refused_at(enum_of_booleans), "/enum");
    let accepted = [
        r#"{"const":true}"#,
        r#"{"type":"array","minItems":1}"#,
        r#"{"type":"object","minProperties":1,"maxProperties":2}"#,
        r#"{"type":"object","properties":{"a":{"$ref":"ceyx.error.schema.json"}}}"#,
        r##"{"type":"object","if":{"required":["a"]},"then":{"$ref":"#/$defs/a"},"else":{"$ref":"#/$defs/b"},"$defs":{"a":{"type":"object","properties":{"a":{"type":"string"}}},"b":{"type":"object"}}}"##,
    ];
    for schema in accepted {
        if let Err(refusal) = check_sample(schema, &known()) {
            panic!("{schema}: {}: {}", refusal.pointer, refusal.reason);
        }
    }
}

#[test]
fn con_1_26_every_test_schema_is_accepted() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("build/test_schemas");
    let mut count = 0;
    for entry in fs::read_dir(folder).unwrap() {
        let text = fs::read_to_string(entry.unwrap().path()).unwrap();
        if let Err(refusal) = check_sample(&text, &known()) {
            panic!("{}: {}", refusal.pointer, refusal.reason);
        }
        count += 1;
    }
    assert!(count >= 4);
}

#[test]
fn con_1_26_one_of_and_all_of_are_lists_and_defs_an_object() {
    let one_of =
        property_refused_at(r#"{"type":"array","items":{"oneOf":{"x":{"type":"string"}}}}"#);
    assert_eq!(one_of, "/properties/a/items/oneOf");
    let all_of = r#"{"type":"object","properties":{"a":{"type":"string"}},"allOf":{"x":{"if":{"required":["a"]},"then":{"required":["a"]}}}}"#;
    assert_eq!(refused_at("ceyx.error.schema.json", all_of), "/allOf");
    assert_eq!(
        sample_refused_at(r#"{"$defs":[{"type":"string"}]}"#),
        "/$defs"
    );
}

#[test]
fn con_1_26_one_of_stands_alone() {
    let beside = r#"{"maxLength":3,"oneOf":[{"type":"string"},{"type":"integer"}]}"#;
    assert_eq!(property_refused_at(beside), "/properties/a/oneOf");
}

#[test]
fn con_1_26_a_schema_that_repeats_a_property_name_is_refused() {
    assert_eq!(
        sample_refused_at(r#"{"type":"object","type":"string"}"#),
        "/type"
    );
    let nested = r#"{"type":"object","properties":{"a":{"type":"string","type":"integer"}}}"#;
    assert_eq!(sample_refused_at(nested), "/properties/a/type");
    let field = r#"{"type":"object","properties":{"a":{"type":"string"},"a":{"type":"string"}}}"#;
    assert_eq!(sample_refused_at(field), "/properties/a");
    let in_list = r#"{"type":"object","properties":{"a":{"enum":["x"]}},"allOf":[{"if":{"required":["a"],"required":["a"]},"then":{"required":["a"]}}]}"#;
    assert_eq!(sample_refused_at(in_list), "/allOf/0/if/required");
    let escaped =
        r#"{"type":"object","properties":{"a/b":{"type":"string"},"a\/b":{"type":"string"}}}"#;
    assert_eq!(sample_refused_at(escaped), "/properties/a~1b");
}

#[test]
fn con_1_26_an_empty_if_then_or_else_is_refused() {
    let wrap = |all_of: &str| {
        format!(
            r#"{{"type":"object","properties":{{"a":{{"type":"string"}}}},"allOf":[{all_of}]}}"#
        )
    };
    let cases = [
        (r#"{"if":{},"then":{"required":["a"]}}"#, "/allOf/0/if"),
        (r#"{"if":{"required":["a"]},"then":{}}"#, "/allOf/0/then"),
        (r#"{"if":{"required":["a"]},"else":{}}"#, "/allOf/0/else"),
    ];
    for (all_of, pointer) in cases {
        assert_eq!(sample_refused_at(&wrap(all_of)), pointer, "{all_of}");
    }
}

#[test]
fn con_1_26_a_title_is_only_at_the_root() {
    let at = property_refused_at(r#"{"title":"inner","type":"string"}"#);
    assert_eq!(at, "/properties/a/title");
    assert!(check_sample(r#"{"title":"root","type":"object"}"#, &known()).is_ok());
}

#[test]
fn con_1_26_a_contract_names_itself_only_by_its_root() {
    let at = property_refused_at(r#"{"$ref":"ceyx.error.schema.json"}"#);
    assert_eq!(at, "/properties/a/$ref");
    let other = property_refused_at(r#"{"$ref":"ceyx.step.schema.json","type":"object"}"#);
    assert_eq!(other, "/properties/a/$ref");
    let schema = r#"{"type":"object","additionalProperties":false,"properties":{"a":{"$ref":"ceyx.step.schema.json"}}}"#;
    assert!(check_schema("ceyx.error.schema.json", schema, &known()).is_ok());
}

/// The object schema of a map whose keywords are `keywords`, each a JSON member.
fn map_schema(keywords: &str) -> String {
    format!(r#"{{"type":"object",{keywords}}}"#)
}

/// The `propertyNames` of a map.
const NAMES: &str = r#""propertyNames":{"$ref":"common.schema.json#/$defs/id"}"#;

/// The `additionalProperties` schema of a map.
const ENTRIES: &str = r#""additionalProperties":{"type":"integer"}"#;

#[test]
fn con_1_26_property_names_of_another_form_or_alone_is_refused() {
    let cases = [
        (
            map_schema(&format!(
                r#""propertyNames":{{"$ref":"common.schema.json#/$defs/uuid"}},{ENTRIES}"#
            )),
            "/propertyNames",
        ),
        (
            map_schema(&format!(
                r#""propertyNames":{{"$ref":"common.schema.json#/$defs/id","maxLength":3}},{ENTRIES}"#
            )),
            "/propertyNames",
        ),
        (map_schema(NAMES), "/propertyNames"),
        (
            map_schema(&format!(r#"{NAMES},"additionalProperties":false"#)),
            "/propertyNames",
        ),
    ];
    for (schema, pointer) in cases {
        assert_eq!(sample_refused_at(&schema), pointer, "{schema}");
    }
}

#[test]
fn con_1_26_an_entry_schema_outside_a_whole_map_is_refused() {
    let cases = [
        (map_schema(ENTRIES), "/additionalProperties"),
        (
            map_schema(&format!(
                r#"{NAMES},{ENTRIES},"properties":{{"a":{{"type":"string"}}}}"#
            )),
            "/additionalProperties",
        ),
        (
            map_schema(&format!(r#"{NAMES},{ENTRIES},"required":[]"#)),
            "/additionalProperties",
        ),
        (
            map_schema(&format!(r#"{NAMES},{ENTRIES},"dependentRequired":{{}}"#)),
            "/additionalProperties",
        ),
        (
            map_schema(&format!(
                r#"{NAMES},{ENTRIES},"allOf":[{{"if":{{"required":[]}},"then":{{"required":[]}}}}]"#
            )),
            "/additionalProperties",
        ),
        (
            map_schema(&format!(
                r#"{NAMES},{ENTRIES},"x-ceyx-code":"CYX_CON_PLACE_UNKNOWN""#
            )),
            "/x-ceyx-code",
        ),
        (
            map_schema(&format!(r#"{NAMES},"additionalProperties":true"#)),
            "/additionalProperties",
        ),
    ];
    for (schema, pointer) in cases {
        assert_eq!(sample_refused_at(&schema), pointer, "{schema}");
    }
}

#[test]
fn con_1_26_a_map_schema_is_accepted() {
    let text = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("build/test_schemas/maps.schema.json"),
    )
    .unwrap();
    if let Err(refusal) = check_sample(&text, &known()) {
        panic!("{}: {}", refusal.pointer, refusal.reason);
    }
    let closed =
        r#"{"type":"object","additionalProperties":false,"x-ceyx-code":"CYX_CON_PLACE_UNKNOWN"}"#;
    assert!(check_sample(closed, &known()).is_ok());
}

/// The pattern of the form `draft_id` (CON-1.23), as JSON gives it.
const DRAFT_IDENTIFIER_PATTERN: &str = r"^(\\$[1-9][0-9]{0,3}|[a-z][a-z0-9_]{1,63})$";

#[test]
fn con_1_26_the_pattern_of_draft_id_is_in_the_table() {
    let property = |pattern: &str| format!(r#"{{"type":"string","pattern":"{pattern}"}}"#);
    let schema = format!(
        r#"{{"type":"object","additionalProperties":false,"properties":{{"a":{}}}}}"#,
        property(DRAFT_IDENTIFIER_PATTERN)
    );
    if let Err(refusal) = check_schema("ceyx.error.schema.json", &schema, &known()) {
        panic!("{}: {}", refusal.pointer, refusal.reason);
    }
    let changed = DRAFT_IDENTIFIER_PATTERN.replace("{0,3}", "{0,4}");
    assert_eq!(
        property_refused_at(&property(&changed)),
        "/properties/a/pattern"
    );
}

#[test]
fn con_1_26_only_id_and_draft_id_give_the_identifier_failure() {
    assert_eq!(IDENTIFIER_FAILURE_FORMS, ["id", "draft_id"]);
    let text = fs::read_to_string(schemas_folder().join(COMMON_FILE)).unwrap();
    let common: serde_json::Value = serde_json::from_str(&text).unwrap();
    for form in common["$defs"].as_object().unwrap().keys() {
        assert_eq!(
            IDENTIFIER_FAILURE_FORMS.contains(&form.as_str()),
            form == "id" || form == "draft_id",
            "{form}"
        );
    }
}

/// The line of the build for the refusal of the test schema `schema` read as the file `file`.
fn refusal_line(file: &str, schema: &str) -> String {
    match check_sample(schema, &known()) {
        Ok(_) => panic!("accepted: {schema}"),
        Err(refusal) => format!("{file}: {}: {}", refusal.pointer, refusal.reason),
    }
}

#[test]
fn con_1_26_a_field_named_crate_self_or_super_is_refused() {
    let file = "sample.schema.json";
    let cases = [
        (
            r#"{"type":"object","properties":{"self":{"type":"string"}}}"#,
            "/properties/self",
            "self",
        ),
        (
            r##"{"type":"object","properties":{"part":{"$ref":"#/$defs/part"}},"$defs":{"part":{"type":"object","properties":{"super":{"type":"string"}}}}}"##,
            "/$defs/part/properties/super",
            "super",
        ),
        (
            r#"{"type":"object","properties":{"a":{"type":"object","properties":{"crate":{"type":"integer"}}}}}"#,
            "/properties/a/properties/crate",
            "crate",
        ),
    ];
    for (schema, pointer, name) in cases {
        let expected =
            format!("{file}: {pointer}: the field name `{name}` cannot be a Rust identifier");
        assert_eq!(refusal_line(file, schema), expected);
    }
}

#[test]
fn con_1_26_the_raw_identifiers_are_the_keywords_of_edition_2024() {
    let expected = [
        "abstract", "as", "async", "await", "become", "box", "break", "const", "continue", "do",
        "dyn", "else", "enum", "extern", "false", "final", "fn", "for", "gen", "if", "impl", "in",
        "let", "loop", "macro", "match", "mod", "move", "mut", "override", "priv", "pub", "ref",
        "return", "static", "struct", "trait", "true", "try", "type", "typeof", "unsafe",
        "unsized", "use", "virtual", "where", "while", "yield",
    ];
    assert_eq!(expected.len(), 48);
    assert_eq!(RAW_IDENTIFIER_KEYWORDS, expected);
    for refused in ["crate", "self", "super"] {
        assert!(!RAW_IDENTIFIER_KEYWORDS.contains(&refused), "{refused}");
    }
}

/// The pointer and the reason of the refusal of the test schema `schema`.
fn sample_refusal(schema: &str) -> (String, String) {
    match check_sample(schema, &known()) {
        Ok(_) => panic!("accepted: {schema}"),
        Err(refusal) => (refusal.pointer, refusal.reason),
    }
}

#[test]
fn con_1_26_con_1_27_the_keyword_of_the_values_of_accipiter_stands_alone_in_its_one_form() {
    let accepted = r#"{"type":"object","properties":{"cells":{"type":"array","items":{"x-ceyx-values":"accipiter"}},"value":{"x-ceyx-values":"accipiter"},"named":{"type":"object","propertyNames":{"$ref":"common.schema.json#/$defs/id"},"additionalProperties":{"x-ceyx-values":"accipiter"}}}}"#;
    assert!(check_sample(accepted, &known()).is_ok());
    let wrong_form = "a form of the keyword the table of CON-1.26 does not accept".to_owned();
    let pointer = "/properties/value/x-ceyx-values".to_owned();
    for value in [r#""menura""#, "true"] {
        let schema =
            format!(r#"{{"type":"object","properties":{{"value":{{"x-ceyx-values":{value}}}}}}}"#);
        assert_eq!(
            sample_refusal(&schema),
            (pointer.clone(), wrong_form.clone())
        );
    }
    let alone = "`x-ceyx-values` stands alone in its schema".to_owned();
    for beside in [r#""type":"string""#, r##""$ref":"#""##, r#""title":"t""#] {
        let schema = format!(
            r#"{{"type":"object","properties":{{"value":{{"x-ceyx-values":"accipiter",{beside}}}}}}}"#
        );
        assert_eq!(sample_refusal(&schema), (pointer.clone(), alone.clone()));
    }
    let here = "a keyword the table of CON-1.26 does not accept here".to_owned();
    let root = r#"{"x-ceyx-values":"accipiter"}"#;
    assert_eq!(sample_refusal(root), ("/x-ceyx-values".to_owned(), here));
}
