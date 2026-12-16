//! The readers and writers generated from the schemas: the examples, the test kits and the
//! findings of each keyword (CON-1.13, CON-1.16, CON-1.18, CON-1.26).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::schema_check::check::{Known, check_schema};
use super::{codes_and_places, every_text_is_nfc, limits, version};
use crate::document::patterns::{is_brand_path, is_color, is_sha256_hex};
use crate::document::{
    AcceptedValue, ContractName, Finding, LimitName, Node, ReadDocument, Rejection,
    canonical_bytes, read_document,
};
use crate::generated::read_and_write;

/// The folder `contracts/<part>` of the repository.
fn contracts_folder(part: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../contracts")
        .join(part)
}

/// The JSON files of `folder`, in byte order of their names, as (name, bytes).
fn files_of(folder: &Path) -> Vec<(String, Vec<u8>)> {
    let mut files: Vec<(String, Vec<u8>)> = fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        })
        .map(|path| {
            let name = path.file_name().unwrap().to_str().unwrap().to_owned();
            (name, fs::read(&path).unwrap())
        })
        .collect();
    files.sort();
    files
}

/// Reads `bytes` as a document of `contract` without its schema.
fn read_envelope(bytes: &[u8], contract: ContractName) -> Result<ReadDocument, Rejection> {
    read_document(
        bytes,
        contract,
        &[version("1.0.0")],
        limits(5_000_000, 32),
        &every_text_is_nfc,
    )
}

/// Reads `bytes` as `contract`, with strict reading and then the generated reader chosen by its
/// contract, and writes the document again; a contract without a generated reader fails the
/// test, naming the contract.
fn read_and_write_bytes(
    bytes: &[u8],
    contract: ContractName,
) -> Result<(ReadDocument, Node), Rejection> {
    let document = read_envelope(bytes, contract)?;
    let written = read_and_write(&document)
        .unwrap_or_else(|| panic!("no generated reader for {}", contract.as_str()))?;
    Ok((document, written))
}

/// The findings of `bytes` read as `contract`, which the test knows to be refused.
fn findings_of(bytes: &[u8], contract: ContractName) -> Vec<Finding> {
    match read_and_write_bytes(bytes, contract) {
        Ok(_) => panic!("the document was accepted"),
        Err(rejection) => rejection.findings().as_slice().to_vec(),
    }
}

/// The findings of `text` read as `contract`, as (code, place).
fn codes_of(text: &str, contract: ContractName) -> Vec<(&'static str, String)> {
    match read_and_write_bytes(text.as_bytes(), contract) {
        Ok(_) => Vec::new(),
        Err(rejection) => codes_and_places(rejection.findings()),
    }
}

/// The example `name` of `ceyx.<contract>` as a JSON value.
fn example(contract: &str, name: &str) -> Value {
    let path = contracts_folder("examples").join(contract).join(name);
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

/// The `ceyx.error` example `internal.json` with `field` set to `value`.
fn error_with(field: &str, value: Value) -> String {
    let mut document = example("ceyx.error", "internal.json");
    document[field] = value;
    document.to_string()
}

/// The `ceyx.step` example `void_of_a_claim.json`, changed by `change`.
fn step_with(change: impl FnOnce(&mut serde_json::Map<String, Value>)) -> String {
    let mut document = example("ceyx.step", "void_of_a_claim.json");
    change(document.as_object_mut().unwrap());
    document.to_string()
}

#[test]
fn con_1_18_every_example_is_read_and_written_to_the_same_canonical_bytes() {
    let mut read_count = 0;
    for folder in folders_of("examples") {
        let contract = contract_of(&folder);
        let name = contract.as_str();
        for (file, bytes) in files_of(&folder) {
            let result = read_and_write_bytes(&bytes, contract);
            let (document, written) = result.unwrap_or_else(|rejection| {
                panic!(
                    "{name}/{file}: {:?}",
                    codes_and_places(rejection.findings())
                )
            });
            assert_eq!(
                canonical_bytes(&written),
                canonical_bytes(document.tree()),
                "{name}/{file}"
            );
            read_count += 1;
        }
    }
    assert!(read_count >= 7, "{read_count}");
}

/// The folders of `contracts/<part>`, sorted.
fn folders_of(part: &str) -> Vec<PathBuf> {
    let mut folders: Vec<PathBuf> = fs::read_dir(contracts_folder(part))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.is_dir())
        .collect();
    folders.sort();
    folders
}

/// The contract named by the last part of `folder`.
fn contract_of(folder: &Path) -> ContractName {
    let name = folder.file_name().unwrap().to_str().unwrap();
    ContractName::from_name(name).unwrap()
}

#[test]
fn con_1_16_every_invalid_file_of_every_test_kit_gives_its_place_and_code() {
    let mut kit_count = 0;
    for folder in folders_of("test-kit") {
        let contract = contract_of(&folder);
        let expected: Value =
            serde_json::from_slice(&fs::read(folder.join("expected.json")).unwrap()).unwrap();
        let files: Vec<(String, Vec<u8>)> = files_of(&folder)
            .into_iter()
            .filter(|(name, _)| name != "expected.json")
            .collect();
        assert_eq!(files.len(), expected.as_object().unwrap().len());
        for (name, bytes) in files {
            let findings = findings_of(&bytes, contract);
            let first = &findings[0];
            let wanted = &expected[name.as_str()];
            let label = format!("{}/{name}", contract.as_str());
            assert_eq!(first.place().as_str(), wanted["pointer"], "{label}");
            if contract != ContractName::Step {
                assert_eq!(first.code().as_str(), wanted["code"], "{label}");
            }
        }
        kit_count += 1;
    }
    assert!(kit_count >= 2, "{kit_count}");
}

#[test]
fn con_1_26_every_schema_has_a_reader_and_writer() {
    let mut schemas: Vec<String> = fs::read_dir(contracts_folder("schemas"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter(|name| name != "common.schema.json")
        .collect();
    schemas.sort();
    assert!(!schemas.is_empty());
    for schema in schemas {
        let name = schema.strip_suffix(".schema.json").unwrap();
        let contract = ContractName::from_name(name).unwrap();
        let folder = contracts_folder("examples").join(name);
        let (_, bytes) = files_of(&folder).into_iter().next().unwrap();
        let document = read_envelope(&bytes, contract).unwrap();
        assert!(matches!(read_and_write(&document), Some(Ok(_))), "{name}");
    }
}

#[test]
fn con_1_26_a_contract_without_a_schema_has_no_reader() {
    let bytes = br#"{"contract": "ceyx.reference", "contract_version": "1.0.0"}"#;
    let document = read_envelope(bytes, ContractName::Reference).unwrap();
    assert!(read_and_write(&document).is_none());
}

/// Reads a document whose `contract` is `name`, finding its contract by that name alone.
fn read_by_name(name: &str) -> ReadDocument {
    let contract =
        ContractName::from_name(name).unwrap_or_else(|| panic!("not a contract name: {name}"));
    let text = format!(r#"{{"contract": "{name}", "contract_version": "1.0.0"}}"#);
    let document = read_envelope(text.as_bytes(), contract).unwrap();
    assert_eq!(document.contract().as_str(), name);
    document
}

#[test]
fn con_43_2_ceyx_installation_is_a_known_contract_name() {
    read_by_name("ceyx.installation");
}

#[test]
fn con_44_2_ceyx_sessions_is_a_known_contract_name() {
    read_by_name("ceyx.sessions");
}

#[test]
fn con_46_2_ceyx_person_change_is_a_known_contract_name() {
    read_by_name("ceyx.person_change");
}

/// A pattern of the table of CON-1.26, as JSON gives it, its function, texts the function
/// accepts and texts it refuses.
type PatternCase = (&'static str, fn(&str) -> bool, Vec<String>, Vec<String>);

/// The patterns added to the table of CON-1.26.
fn added_patterns() -> [PatternCase; 3] {
    let digits = "0123456789abcdef".repeat(4);
    let upper = digits.to_uppercase();
    [
        (
            "^[0-9a-f]{64}$",
            is_sha256_hex,
            vec![digits.clone(), "0".repeat(64)],
            vec![
                String::new(),
                digits[1..].to_owned(),
                format!("{digits}0"),
                upper.clone(),
                format!("sha256:{digits}"),
                format!("{}g", &digits[1..]),
            ],
        ),
        (
            "^#[0-9a-f]{6}$",
            is_color,
            vec![
                "#000000".to_owned(),
                "#a1b2c3".to_owned(),
                "#ffffff".to_owned(),
            ],
            [
                "", "#", "000000", "#00000", "#0000000", "#A1B2C3", "#a1b2cg", "##00000",
            ]
            .map(str::to_owned)
            .to_vec(),
        ),
        (
            "^/brand/[0-9a-f]{64}$",
            is_brand_path,
            vec![format!("/brand/{digits}")],
            vec![
                String::new(),
                "/brand/".to_owned(),
                format!("brand/{digits}"),
                format!("/brand/{}", &digits[1..]),
                format!("/brand/{digits}0"),
                format!("/brand/{upper}"),
                format!("/brand/sha256:{digits}"),
                format!("/brands/{digits}"),
                format!("/brand/{digits}/"),
            ],
        ),
    ]
}

#[test]
fn con_1_26_each_added_pattern_has_its_own_function() {
    for (pattern, matches, valid, invalid) in added_patterns() {
        for text in valid {
            assert!(matches(&text), "{pattern} refused {text:?}");
        }
        for text in invalid {
            assert!(!matches(&text), "{pattern} accepted {text:?}");
        }
    }
}

#[test]
fn con_1_26_each_added_pattern_is_accepted_by_the_build() {
    let known = Known {
        contracts: ContractName::ALL
            .iter()
            .map(|contract| contract.as_str().to_owned())
            .collect(),
        schemas: Vec::new(),
        forms: BTreeMap::new(),
        codes: Vec::new(),
    };
    for (pattern, ..) in added_patterns() {
        let schema = format!(
            r#"{{"type":"object","additionalProperties":false,"properties":{{"a":{{"type":"string","pattern":"{pattern}"}}}}}}"#
        );
        if let Err(refusal) = check_schema("ceyx.error.schema.json", &schema, &known) {
            panic!("{pattern}: {}: {}", refusal.pointer, refusal.reason);
        }
    }
}

#[test]
fn con_1_13_con_1_26_a_message_over_its_length_is_the_limit_of_its_field() {
    let text = error_with("message", Value::String("m".repeat(10_001)));
    let findings = findings_of(text.as_bytes(), ContractName::Error);
    assert_eq!(findings.len(), 1);
    let finding = &findings[0];
    assert_eq!(finding.code().as_str(), "CYX_CON_LIMIT");
    assert_eq!(finding.place().as_str(), "/message");
    assert_eq!(finding.accepted(), [AcceptedValue::Integer(10_000)]);
    let breach = finding.limit().unwrap();
    assert_eq!(breach.name().as_str(), "message_length");
    assert!(matches!(breach.name(), LimitName::Field(_)));
    assert_eq!(breach.value(), 10_000);
}

#[test]
fn con_1_13_a_message_at_its_length_counts_code_points_not_bytes() {
    let message = format!("{}{}", "\u{1f600}".repeat(5_000), "a".repeat(5_000));
    assert_eq!(message.chars().count(), 10_000);
    assert!(message.len() > 10_000);
    let text = error_with("message", Value::String(message));
    assert_eq!(codes_of(&text, ContractName::Error), []);
}

#[test]
fn con_1_13_an_item_of_a_list_over_its_length_is_the_limit_of_the_list() {
    let accepted = Value::Array(vec![Value::String("a".repeat(10_001))]);
    let text = error_with("accepted", accepted);
    let findings = findings_of(text.as_bytes(), ContractName::Error);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].place().as_str(), "/accepted/0");
    let breach = findings[0].limit().unwrap();
    assert_eq!(breach.name().as_str(), "accepted_length");
}

#[test]
fn con_1_26_a_value_of_the_wrong_type_is_one_finding() {
    let text = error_with("retry_after_seconds", Value::String("5".to_owned()));
    let expected = [("CYX_CON_VALUE_INVALID", "/retry_after_seconds".to_owned())];
    assert_eq!(codes_of(&text, ContractName::Error), expected);
}

#[test]
fn con_1_26_a_null_stops_strict_reading_before_the_schema() {
    let mut document = example("ceyx.error", "internal.json");
    document["retry_after_seconds"] = Value::String("5".to_owned());
    document["location"] = Value::Null;
    let text = document.to_string();
    let rejection = read_envelope(text.as_bytes(), ContractName::Error).unwrap_err();
    let expected = [("CYX_CON_VALUE_INVALID", "/location".to_owned())];
    assert_eq!(codes_and_places(rejection.findings()), expected);
}

#[test]
fn con_1_26_a_void_step_with_a_body_and_no_settles() {
    let text = step_with(|step| {
        step.remove("settles");
        let body = r#"{"contract":"ceyx.person","contract_version":"1.0.0"}"#;
        step.insert("body".to_owned(), serde_json::from_str(body).unwrap());
    });
    let expected = [
        ("CYX_CON_VALUE_INVALID", "/body".to_owned()),
        ("CYX_CON_FIELD_MISSING", "/settles".to_owned()),
    ];
    assert_eq!(codes_of(&text, ContractName::Step), expected);
}

#[test]
fn con_1_26_an_unknown_field_inside_settles_and_a_number_of_zero() {
    let text = step_with(|step| {
        step.insert("number".to_owned(), Value::from(0));
        let settles = step.get_mut("settles").unwrap().as_object_mut().unwrap();
        settles.insert(
            "extra".to_owned(),
            serde_json::from_str("{\"x\":1}").unwrap(),
        );
    });
    let expected = [
        ("CYX_CON_VALUE_INVALID", "/number".to_owned()),
        ("CYX_CON_UNKNOWN_FIELD", "/settles/extra".to_owned()),
    ];
    assert_eq!(codes_of(&text, ContractName::Step), expected);
}

#[test]
fn con_1_26_a_limit_that_is_not_an_identifier_is_an_invalid_identifier() {
    let mut document = example("ceyx.error", "limit_with_location.json");
    document["limit"] = Value::String("9x".to_owned());
    let expected = [("CYX_CON_ID_INVALID", "/limit".to_owned())];
    assert_eq!(
        codes_of(&document.to_string(), ContractName::Error),
        expected
    );
}

#[test]
fn con_1_26_a_kind_outside_the_list_gives_the_accepted_values_in_order() {
    let text = step_with(|step| {
        step.insert("kind".to_owned(), Value::String("other".to_owned()));
    });
    let findings = findings_of(text.as_bytes(), ContractName::Step);
    let kind = findings
        .iter()
        .find(|finding| finding.place().as_str() == "/kind")
        .unwrap();
    assert_eq!(kind.code().as_str(), "CYX_CON_VALUE_INVALID");
    let accepted = ["state", "change", "void"]
        .map(|value| AcceptedValue::Text(value.to_owned()))
        .to_vec();
    assert_eq!(kind.accepted(), accepted);
}

#[test]
fn con_1_26_a_text_over_its_length_that_breaks_its_pattern_has_both_findings() {
    let mut document = example("ceyx.error", "findings.json");
    document["findings"][0]["contract_version"] = Value::String("9".repeat(10_001));
    let expected = [
        ("CYX_CON_LIMIT", "/findings/0/contract_version".to_owned()),
        (
            "CYX_CON_VALUE_INVALID",
            "/findings/0/contract_version".to_owned(),
        ),
    ];
    assert_eq!(
        codes_of(&document.to_string(), ContractName::Error),
        expected
    );
}
