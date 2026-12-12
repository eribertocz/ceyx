//! The first two steps of `ceyx check` and its lines (ADM-2.3, ADM-7.2, ADM-7.6).

use ceyx_configuration::{effective_text, read};

use super::{BrokenOutput, MemorySource, check_arguments, file, registry, run_with};
use crate::{ExitStatus, run};

#[test]
fn adm_2_3_adm_7_6_a_text_too_long_fails_configuration_and_skips_secrets() {
    let path = file(
        "check-long.toml",
        &format!("[storage]\nregion = \"{}\"\n", "a".repeat(70)),
    );
    let source = MemorySource::default();
    let outcome = run_with(&check_arguments(&path, &[]), &registry(), None, &source);
    assert_eq!(
        outcome.output,
        "FAIL configuration CYX_ADM_CONFIG_INVALID /storage/region accepted 1 63\n\
         skip secrets\nfailed\n"
    );
    assert_eq!(outcome.status, ExitStatus::Failed);
    assert_eq!(outcome.status.code(), 1);
    assert_eq!(source.reads.get(), 0);
}

#[test]
fn adm_7_6_the_problems_of_a_step_are_in_the_order_of_their_places() {
    let path = file(
        "check-two.toml",
        &format!(
            "[storage]\nregion = \"{}\"\n\n[observability]\ntraces = 3\n",
            "a".repeat(70)
        ),
    );
    let outcome = run_with(
        &check_arguments(&path, &[]),
        &registry(),
        None,
        &MemorySource::default(),
    );
    assert_eq!(
        outcome.output,
        "FAIL configuration CYX_ADM_CONFIG_INVALID /observability/traces accepted false true\n\
         FAIL configuration CYX_ADM_CONFIG_INVALID /storage/region accepted 1 63\n\
         skip secrets\nfailed\n"
    );
    assert_eq!(outcome.status, ExitStatus::Failed);
}

/// A valid file of the test registry, with a secret in a variable.
const VALID: &str = "[storage]\nregion = \"eu-west\"\n\n[observability]\ntraces = true\n\n\
                     [identity]\nclient_secret = { env = \"CLIENT_SECRET\" }\n";

#[test]
fn adm_2_3_adm_7_6_a_valid_file_passes_both_steps() {
    let path = file("check-valid.toml", VALID);
    let source = MemorySource::with_variable("CLIENT_SECRET", "s3cr3t-value");
    let outcome = run_with(&check_arguments(&path, &[]), &registry(), None, &source);
    assert_eq!(outcome.output, "ok configuration\nok secrets\npassed\n");
    assert_eq!(outcome.status, ExitStatus::Passed);
    assert_eq!(outcome.status.code(), 0);
}

#[test]
fn adm_2_3_cfg_1_6_print_follows_the_last_line_with_the_effective_text() {
    let path = file("check-print.toml", VALID);
    let source = MemorySource::with_variable("CLIENT_SECRET", "s3cr3t-value");
    let outcome = run_with(
        &check_arguments(&path, &["--print"]),
        &registry(),
        None,
        &source,
    );
    let effective = effective_text(&read(VALID, &registry()).unwrap());
    assert_eq!(
        outcome.output,
        format!("ok configuration\nok secrets\npassed\n{effective}")
    );
    assert!(!outcome.output.contains("s3cr3t-value"));
    assert_eq!(outcome.status, ExitStatus::Passed);
}

#[test]
fn adm_2_3_cfg_1_6_print_follows_a_failed_secrets_step() {
    let path = file("check-print-secret.toml", VALID);
    let outcome = run_with(
        &check_arguments(&path, &["--print"]),
        &registry(),
        None,
        &MemorySource::default(),
    );
    let effective = effective_text(&read(VALID, &registry()).unwrap());
    assert_eq!(
        outcome.output,
        format!(
            "ok configuration\n\
             FAIL secrets CYX_ADM_SECRET_UNREADABLE /identity/client_secret\nfailed\n{effective}"
        )
    );
    assert_eq!(outcome.status, ExitStatus::Failed);
}

#[test]
fn adm_2_3_print_prints_nothing_more_when_configuration_failed() {
    let path = file("check-print-broken.toml", "[storage\n");
    let outcome = run_with(
        &check_arguments(&path, &["--print"]),
        &registry(),
        None,
        &MemorySource::default(),
    );
    assert_eq!(
        outcome.output,
        "FAIL configuration CYX_ADM_CONFIG_INVALID\nskip secrets\nfailed\n"
    );
}

#[test]
fn adm_7_2_adm_7_6_a_missing_secret_fails_secrets_without_its_value() {
    let path = file("check-secret.toml", VALID);
    let source = MemorySource::with_variable("OTHER", "s3cr3t-value");
    let outcome = run_with(&check_arguments(&path, &[]), &registry(), None, &source);
    assert_eq!(
        outcome.output,
        "ok configuration\nFAIL secrets CYX_ADM_SECRET_UNREADABLE /identity/client_secret\n\
         failed\n"
    );
    assert!(!outcome.output.contains("s3cr3t-value"));
    assert!(!outcome.output.contains("CLIENT_SECRET"));
    assert_eq!(outcome.status, ExitStatus::Failed);
}

#[test]
fn adm_7_6_a_file_that_is_not_toml_fails_configuration_without_a_place() {
    let path = file("check-not-toml.toml", "this is = not = toml\n");
    let outcome = run_with(
        &check_arguments(&path, &[]),
        &registry(),
        None,
        &MemorySource::default(),
    );
    assert_eq!(
        outcome.output,
        "FAIL configuration CYX_ADM_CONFIG_INVALID\nskip secrets\nfailed\n"
    );
    assert_eq!(outcome.status, ExitStatus::Failed);
}

#[test]
fn adm_7_2_adm_7_6_a_line_never_holds_a_value_of_the_file() {
    let written = "zz-written-value-zz".repeat(4);
    let path = file(
        "check-value.toml",
        &format!("[storage]\nregion = \"{written}\"\n"),
    );
    let outcome = run_with(
        &check_arguments(&path, &[]),
        &registry(),
        None,
        &MemorySource::default(),
    );
    assert!(!outcome.output.contains("zz-written-value-zz"));
    assert!(outcome.output.is_ascii());
}

#[test]
fn adm_7_6_a_write_that_fails_stops_the_command_with_exit_code_2() {
    let path = file("check-broken-output.toml", VALID);
    let source = MemorySource::with_variable("CLIENT_SECRET", "s3cr3t-value");
    let mut output = BrokenOutput::default();
    let status = run(
        check_arguments(&path, &[]),
        &registry(),
        |_: &str| None,
        &source,
        &mut output,
    );
    assert_eq!(status, ExitStatus::CouldNotRun);
    assert_eq!(status.code(), 2);
    assert_eq!(output.writes, 1);
    assert_eq!(source.reads.get(), 0);
    let mut output = BrokenOutput::default();
    let status = run(
        Vec::new(),
        &registry(),
        |_: &str| None,
        &source,
        &mut output,
    );
    assert_eq!(status, ExitStatus::CouldNotRun);
    assert_eq!(output.writes, 1);
}
