//! `ceyx schema` (ADM-7.7).

use std::ffi::OsString;

use ceyx_configuration::schema_text;
use ceyx_contracts::document::{
    DocumentLimits, MaxDepth, MaxDocumentBytes, Node, canonical_bytes, read_json_object,
};

use super::{MemorySource, registry, run_with, words};
use crate::ExitStatus;
use crate::lines::Lines;
use crate::schema::{SCHEMA_FILES, print_schemas};

/// The lines of a command that cannot run because of its arguments.
const REFUSED: &str = "FAIL arguments CYX_ADM_ARGUMENTS_INVALID\nnot run\n";

/// Limits wide enough for the whole output of `ceyx schema`.
fn limits() -> DocumentLimits {
    DocumentLimits {
        bytes: MaxDocumentBytes::new(64 * 1024 * 1024).unwrap(),
        depth: MaxDepth::new(100).unwrap(),
    }
}

/// Runs `ceyx schema` with the test registry and no `CEYX_CONFIG`.
fn schema_output() -> (ExitStatus, String) {
    let outcome = run_with(
        &words(&["schema"]),
        &registry(),
        None,
        &MemorySource::default(),
    );
    (outcome.status, outcome.output)
}

/// The members of the object `output` printed, without its line feed.
fn members(output: &str) -> Vec<(String, Node)> {
    let text = output.strip_suffix('\n').unwrap();
    match read_json_object(text.as_bytes(), limits()).unwrap() {
        Node::Object(members) => members,
        other => panic!("not an object: {other:?}"),
    }
}

#[test]
fn adm_7_7_schema_twice_prints_the_same_canonical_bytes_and_one_line_feed() {
    let (first_status, first) = schema_output();
    let (second_status, second) = schema_output();
    assert_eq!(first, second);
    assert_eq!(first_status, ExitStatus::Passed);
    assert_eq!(second_status.code(), 0);
    assert!(first.ends_with("}\n"));
    assert!(!first.ends_with("\n\n"));
    assert_eq!(first.matches('\n').count(), 1);
    let node = Node::Object(members(&first));
    assert_eq!(
        format!("{}\n", String::from_utf8(canonical_bytes(&node)).unwrap()),
        first
    );
}

#[test]
fn adm_7_7_one_member_per_file_of_contracts_schemas_and_the_configuration() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contracts/schemas");
    let mut expected: Vec<String> = std::fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    expected.push("ceyx.config.schema.json".to_owned());
    expected.sort();
    let (_, output) = schema_output();
    let names: Vec<String> = members(&output).into_iter().map(|(name, _)| name).collect();
    assert_eq!(names, expected);
}

#[test]
fn adm_7_7_each_member_of_contracts_schemas_holds_its_file() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contracts/schemas");
    let (_, output) = schema_output();
    for (name, value) in members(&output) {
        if name == "ceyx.config.schema.json" {
            continue;
        }
        let bytes = std::fs::read(folder.join(&name)).unwrap();
        assert_eq!(value, read_json_object(&bytes, limits()).unwrap(), "{name}");
    }
}

#[test]
fn adm_7_7_the_configuration_member_is_the_schema_of_the_registry() {
    let (_, output) = schema_output();
    let configuration = members(&output)
        .into_iter()
        .find_map(|(name, value)| (name == "ceyx.config.schema.json").then_some(value))
        .unwrap();
    let expected = read_json_object(schema_text(&registry()).as_bytes(), limits()).unwrap();
    assert_eq!(configuration, expected);
}

#[test]
fn adm_7_7_every_embedded_schema_reads_as_a_json_object() {
    assert!(!SCHEMA_FILES.is_empty());
    for (name, bytes) in SCHEMA_FILES {
        assert!(read_json_object(bytes, limits()).is_ok(), "{name}");
    }
}

#[test]
fn adm_7_7_a_schema_that_cannot_be_read_fails_with_internal_and_does_not_run() {
    let mut output = Vec::new();
    let status = print_schemas(
        &[("common.schema.json", b"{\"a\": null}".as_slice())],
        &registry(),
        &mut Lines::new(&mut output),
    );
    assert_eq!(status, Ok(ExitStatus::CouldNotRun));
    assert_eq!(
        String::from_utf8(output).unwrap(),
        "FAIL schema CYX_INTERNAL\nnot run\n"
    );
}

#[test]
fn adm_7_5_adm_7_7_schema_takes_no_option() {
    let config = OsString::from("a");
    for arguments in [
        words(&["schema", "--print"]),
        words(&["schema", "--config", "a"]),
        words(&["schema", "--config"]),
        words(&["schema", "extra"]),
    ] {
        let outcome = run_with(
            &arguments,
            &registry(),
            Some(&config),
            &MemorySource::default(),
        );
        assert_eq!(outcome.output, REFUSED, "{arguments:?}");
        assert_eq!(outcome.status.code(), 2);
    }
}

#[test]
fn adm_7_7_schema_reads_no_configuration_and_no_secret() {
    let source = MemorySource::default();
    let missing = OsString::from("/nonexistent/ceyx.toml");
    let outcome = run_with(&words(&["schema"]), &registry(), Some(&missing), &source);
    assert_eq!(outcome.status, ExitStatus::Passed);
    assert_eq!(source.reads.get(), 0);
}
