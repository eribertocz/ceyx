//! The arguments of the commands (ADM-7.1, ADM-7.5).

use std::ffi::OsString;

use super::{
    FOLDER_PASSES, MemorySource, check_arguments, file, folder_line, messages, registry, run_with,
    words,
};
use crate::ExitStatus;

/// The lines of a command that cannot run because of its arguments.
const REFUSED: &str = "FAIL arguments CYX_ADM_ARGUMENTS_INVALID\nnot run\n";

/// The text of a valid file of the test registry, with the store folder `name`.
fn valid_text(name: &str) -> String {
    format!("[storage]\nregion = \"eu-west\"\n{}", folder_line(name))
}

/// Runs `arguments` with `CEYX_CONFIG` naming a valid file, and asserts it is refused and that
/// no secret was read.
fn assert_refused(arguments: &[OsString], ceyx_config: Option<&OsString>) {
    let source = MemorySource::default();
    let outcome = run_with(arguments, &registry(), ceyx_config, &source);
    let output = if arguments.first().is_some_and(|first| first == "serve") {
        messages(&outcome.output)
    } else {
        outcome.output
    };
    assert_eq!(output, REFUSED, "{arguments:?}");
    assert_eq!(outcome.status, ExitStatus::CouldNotRun, "{arguments:?}");
    assert_eq!(outcome.status.code(), 2);
    assert_eq!(source.reads.get(), 0);
}

#[test]
fn adm_7_5_adm_7_6_every_refusal_of_the_arguments_prints_two_lines_and_reads_nothing() {
    let valid = file("arguments-valid.toml", &valid_text("arguments-valid")).into_os_string();
    let cases: Vec<Vec<OsString>> = vec![
        words(&[]),
        words(&["serve", "--print"]),
        words(&["serve", "serve"]),
        words(&["serve", "--config"]),
        words(&["serve", "--config", "a", "--config", "b"]),
        words(&["check", "--config", "a", "--config", "b"]),
        words(&["check", "--print", "--print"]),
        words(&["check", "--config"]),
        words(&["check", "--repair"]),
        words(&["check", "--archive", "x"]),
        words(&["check", "--confirm"]),
        words(&["check", "print"]),
        words(&["check", "-print"]),
        words(&["check", "--"]),
        words(&["activity"]),
        words(&["storage", "clean", "--confirm"]),
        words(&["activity", "verify", "--confirm"]),
        words(&["check", "--from", "2026-12-01"]),
        words(&["checks"]),
        words(&["Check"]),
        words(&["storage", "check", "--confirm"]),
        words(&["storage", "check", "--repair", "--repair"]),
        words(&["storage", "check", "--print"]),
        words(&["storage"]),
        words(&["backup"]),
        words(&["backup", "--archive"]),
        words(&["backup", "--confirm", "--archive", "a.zip"]),
        words(&["backup", "--archive", "a.zip", "--archive", "b.zip"]),
        words(&["restore"]),
        words(&["restore", "--confirm"]),
        words(&["restore", "--repair", "--archive", "a.zip"]),
        words(&["storage", "rollback", "--archive", "a.zip"]),
        words(&["storage", "rollback", "--confirm", "--confirm"]),
        words(&["storage", "rollback", "--print"]),
    ];
    for arguments in &cases {
        assert_refused(arguments, Some(&valid));
    }
}

#[test]
fn adm_7_1_a_command_of_adm_7_1_not_yet_in_the_table_is_refused() {
    let valid = file("arguments-later.toml", &valid_text("arguments-later")).into_os_string();
    assert_refused(&words(&["install"]), Some(&valid));
}

#[test]
fn adm_7_5_neither_config_nor_ceyx_config_is_refused() {
    assert_refused(&words(&["check"]), None);
    assert_refused(&words(&["check", "--print"]), None);
    assert_refused(&words(&["storage", "check", "--repair"]), None);
}

#[test]
fn adm_7_4_adm_7_5_test_case_6_storage_check_confirm_without_repair_is_refused() {
    let valid = file("arguments-confirm.toml", &valid_text("arguments-confirm")).into_os_string();
    let mut arguments = words(&["storage", "check", "--confirm", "--config"]);
    arguments.push(valid.clone());
    assert_refused(&arguments, None);
    assert_refused(&words(&["storage", "check", "--confirm"]), Some(&valid));
}

#[cfg(unix)]
#[test]
fn adm_7_5_an_argument_that_is_not_unicode_is_refused() {
    use std::os::unix::ffi::OsStringExt;
    let valid = file("arguments-unicode.toml", &valid_text("arguments-unicode")).into_os_string();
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
    let a = file("arguments-a.toml", &valid_text("arguments-a"));
    let b = file("arguments-b.toml", "not toml = =\n").into_os_string();
    let outcome = run_with(
        &check_arguments(&a, &[]),
        &registry(),
        Some(&b),
        &MemorySource::default(),
    );
    assert_eq!(
        outcome.output,
        format!("ok configuration\nok secrets\n{FOLDER_PASSES}passed\n")
    );
    assert_eq!(outcome.status, ExitStatus::Passed);
}

#[test]
fn adm_7_5_ceyx_config_is_read_without_config_and_options_take_any_order() {
    let valid = file(
        "arguments-environment.toml",
        &valid_text("arguments-environment"),
    );
    let outcome = run_with(
        &words(&["check"]),
        &registry(),
        Some(&valid.into_os_string()),
        &MemorySource::default(),
    );
    assert_eq!(
        outcome.output,
        format!("ok configuration\nok secrets\n{FOLDER_PASSES}passed\n")
    );
    let later = file(
        "arguments-environment-later.toml",
        &valid_text("arguments-environment-later"),
    );
    let mut arguments = words(&["check", "--print", "--config"]);
    arguments.push(later.into_os_string());
    let outcome = run_with(&arguments, &registry(), None, &MemorySource::default());
    assert!(outcome.output.starts_with(&format!(
        "ok configuration\nok secrets\n{FOLDER_PASSES}passed\n"
    )));
    assert_eq!(outcome.status, ExitStatus::Passed);
}

#[test]
fn adm_7_5_an_empty_path_is_a_path_whose_configuration_fails() {
    let expected = "FAIL configuration CYX_ADM_CONFIG_INVALID\nskip secrets\n\
                    skip storage.folder\nskip storage.proof\nskip storage.clock\n\
                    skip storage.layout\nskip identity.discovery\nskip brand\n\
                               skip accipiter.version\nskip accipiter.ready\nfailed\n";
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

#[test]
fn adm_7_5_adm_7_6_test_case_6_backup_without_archive_and_confirm_without_repair() {
    let valid = file("arguments-case-6.toml", &valid_text("arguments-case-6")).into_os_string();
    for command in [
        &["backup"][..],
        &["restore", "--confirm"],
        &["storage", "check", "--confirm"],
    ] {
        assert_refused(&words(command), Some(&valid));
    }
}
