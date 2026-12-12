//! The arguments of the commands (ADM-7.1, ADM-7.5).

use std::ffi::OsString;

use super::{MemorySource, check_arguments, file, registry, run_with, words};
use crate::ExitStatus;

/// The lines of a command that cannot run because of its arguments.
const REFUSED: &str = "FAIL arguments CYX_ADM_ARGUMENTS_INVALID\nnot run\n";

/// A valid file of the test registry.
const VALID: &str = "[storage]\nregion = \"eu-west\"\n";

/// Runs `arguments` with `CEYX_CONFIG` naming a valid file, and asserts it is refused and that
/// no secret was read.
fn assert_refused(arguments: &[OsString], ceyx_config: Option<&OsString>) {
    let source = MemorySource::default();
    let outcome = run_with(arguments, &registry(), ceyx_config, &source);
    assert_eq!(outcome.output, REFUSED, "{arguments:?}");
    assert_eq!(outcome.status, ExitStatus::CouldNotRun, "{arguments:?}");
    assert_eq!(outcome.status.code(), 2);
    assert_eq!(source.reads.get(), 0);
}

#[test]
fn adm_7_5_adm_7_6_every_refusal_of_the_arguments_prints_two_lines_and_reads_nothing() {
    let valid = file("arguments-valid.toml", VALID).into_os_string();
    let cases: Vec<Vec<OsString>> = vec![
        words(&[]),
        words(&["serve", "--print"]),
        words(&["check", "--config", "a", "--config", "b"]),
        words(&["check", "--print", "--print"]),
        words(&["check", "--config"]),
        words(&["check", "--repair"]),
        words(&["check", "--archive", "x"]),
        words(&["check", "--confirm"]),
        words(&["check", "print"]),
        words(&["check", "-print"]),
        words(&["check", "--"]),
        words(&["activity", "verify"]),
        words(&["checks"]),
        words(&["Check"]),
    ];
    for arguments in &cases {
        assert_refused(arguments, Some(&valid));
    }
}

#[test]
fn adm_7_1_a_command_of_adm_7_1_not_yet_in_the_table_is_refused() {
    let valid = file("arguments-later.toml", VALID).into_os_string();
    for command in [
        &["serve"][..],
        &["schema"],
        &["storage", "check"],
        &["storage", "rollback"],
        &["backup"],
        &["restore"],
        &["install"],
    ] {
        assert_refused(&words(command), Some(&valid));
    }
}

#[test]
fn adm_7_5_neither_config_nor_ceyx_config_is_refused() {
    assert_refused(&words(&["check"]), None);
    assert_refused(&words(&["check", "--print"]), None);
}

#[cfg(unix)]
#[test]
fn adm_7_5_an_argument_that_is_not_unicode_is_refused() {
    use std::os::unix::ffi::OsStringExt;
    let valid = file("arguments-unicode.toml", VALID).into_os_string();
    let mut arguments = words(&["check"]);
    arguments.push(OsString::from_vec(vec![b'-', b'-', 0xff]));
    assert_refused(&arguments, Some(&valid));
    let mut path = valid.into_vec();
    path.push(0xff);
    let mut arguments = words(&["check", "--config"]);
    arguments.push(OsString::from_vec(path));
    assert_refused(&arguments, None);
}

#[test]
fn adm_7_5_config_wins_over_ceyx_config() {
    let a = file("arguments-a.toml", VALID);
    let b = file("arguments-b.toml", "not toml = =\n").into_os_string();
    let outcome = run_with(
        &check_arguments(&a, &[]),
        &registry(),
        Some(&b),
        &MemorySource::default(),
    );
    assert_eq!(outcome.output, "ok configuration\nok secrets\npassed\n");
    assert_eq!(outcome.status, ExitStatus::Passed);
}

#[test]
fn adm_7_5_ceyx_config_is_read_without_config_and_options_take_any_order() {
    let valid = file("arguments-environment.toml", VALID);
    let outcome = run_with(
        &words(&["check"]),
        &registry(),
        Some(&valid.clone().into_os_string()),
        &MemorySource::default(),
    );
    assert_eq!(outcome.output, "ok configuration\nok secrets\npassed\n");
    let mut arguments = words(&["check", "--print", "--config"]);
    arguments.push(valid.into_os_string());
    let outcome = run_with(&arguments, &registry(), None, &MemorySource::default());
    assert!(
        outcome
            .output
            .starts_with("ok configuration\nok secrets\npassed\n")
    );
    assert_eq!(outcome.status, ExitStatus::Passed);
}

#[test]
fn adm_7_5_an_empty_path_is_a_path_whose_configuration_fails() {
    let expected = "FAIL configuration CYX_ADM_CONFIG_INVALID\nskip secrets\nfailed\n";
    let outcome = run_with(
        &words(&["check", "--config", ""]),
        &registry(),
        None,
        &MemorySource::default(),
    );
    assert_eq!(outcome.output, expected);
    assert_eq!(outcome.status, ExitStatus::Failed);
    let outcome = run_with(
        &words(&["check"]),
        &registry(),
        Some(&OsString::new()),
        &MemorySource::default(),
    );
    assert_eq!(outcome.output, expected);
    assert_eq!(outcome.status.code(), 1);
}
