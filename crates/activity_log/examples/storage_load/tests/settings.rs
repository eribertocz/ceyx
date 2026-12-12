//! The settings read from the environment (STO-12.1).

use crate::settings::{MISSING_EXIT_CODE, settings};

/// Every variable of the run but `missing`, with invented values.
fn every_variable_but(missing: &'static str) -> impl Fn(&str) -> Option<String> {
    move |name: &str| {
        let known = [
            "CEYX_LOAD_ENDPOINT",
            "CEYX_LOAD_BUCKET",
            "AWS_ACCESS_KEY_ID",
            "AWS_SECRET_ACCESS_KEY",
        ];
        let value = match name {
            "CEYX_LOAD_ENDPOINT" => "http://127.0.0.1:8333".to_owned(),
            "CEYX_LOAD_BUCKET" => "ceyx-load".to_owned(),
            _ => format!("invented-{name}"),
        };
        (name != missing && known.contains(&name)).then_some(value)
    }
}

#[test]
fn sto_12_1_a_missing_bucket_is_named_and_exits_2() {
    let variable = every_variable_but("CEYX_LOAD_BUCKET");
    let missing = settings(&variable).unwrap_err();
    assert_eq!(missing.line(), "storage-load: CEYX_LOAD_BUCKET is not set");
    assert_eq!(MISSING_EXIT_CODE, 2);
}

#[test]
fn sto_12_1_the_run_without_a_bucket_prints_one_line_and_exits_2() {
    let variable = every_variable_but("CEYX_LOAD_BUCKET");
    let ports = crate::tests::ports();
    let (lines, code) = crate::run(&ports, &variable);
    assert_eq!(lines, ["storage-load: CEYX_LOAD_BUCKET is not set"]);
    assert_eq!(code, 2);
}

#[test]
fn sto_12_1_a_missing_secret_is_named_without_any_key() {
    let variable = every_variable_but("AWS_SECRET_ACCESS_KEY");
    let line = settings(&variable).unwrap_err().line();
    assert_eq!(line, "storage-load: AWS_SECRET_ACCESS_KEY is not set");
    assert!(!line.contains("invented"));
}

#[test]
fn sto_12_1_the_configuration_names_the_store_under_the_prefix_of_the_run() {
    let variable = every_variable_but("");
    let text = settings(&variable)
        .unwrap()
        .configuration_text("load-0193a000-0000-7000-8000-000000000001");
    let configuration =
        ceyx_configuration::read(&text, &ceyx_configuration::Registry::installation()).unwrap();
    assert!(ceyx_storage::store::named_store(&configuration).is_ok());
    assert!(!text.contains("AWS"));
}
