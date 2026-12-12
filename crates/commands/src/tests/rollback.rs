//! `ceyx storage rollback` (ADM-7.4, ADM-7.10, STO-11.15), on stores built in a local folder
//! (issue #184).

use std::ffi::OsStr;

use super::store_cases::TestStore;
use super::{command_arguments, file, folder_store, run_installation, store_folder};
use crate::ExitStatus;

/// The command words.
const ROLLBACK: &[&str] = &["storage", "rollback"];

/// The lines before `storage.layout` on a local folder.
const BEFORE_LAYOUT: &str = "ok configuration\nok secrets\nok storage.folder\n";

/// The lines of a refused rollback once the layout is read.
const REFUSED: &str = "ok storage.layout\nFAIL storage.rollback CYX_STO_ROLLBACK_REFUSED\nfailed\n";

#[test]
fn adm_7_10_test_case_13_rollback_confirmed_on_layout_1_is_refused_and_writes_nothing() {
    let (folder, configuration) = folder_store("rollback-confirmed");
    let store = TestStore::open(&folder, 0);
    store.kept();
    let before = store.contents();
    let confirm: &OsStr = "--confirm".as_ref();
    let outcome = run_installation(&command_arguments(ROLLBACK, &configuration, &[confirm]));
    assert_eq!(outcome.output, format!("{BEFORE_LAYOUT}{REFUSED}"));
    assert_eq!(outcome.status, ExitStatus::Failed);
    assert_eq!(outcome.status.code(), 1);
    assert_eq!(store.contents(), before);
}

#[test]
fn adm_7_4_adm_7_10_rollback_without_confirm_is_refused_the_same_way() {
    let (folder, configuration) = folder_store("rollback-unconfirmed");
    let store = TestStore::open(&folder, 0);
    store.layout(1);
    let before = store.contents();
    let outcome = run_installation(&command_arguments(ROLLBACK, &configuration, &[]));
    assert_eq!(outcome.output, format!("{BEFORE_LAYOUT}{REFUSED}"));
    assert_eq!(outcome.status, ExitStatus::Failed);
    assert_eq!(store.contents(), before);
}

#[test]
fn adm_7_10_rollback_on_an_empty_store_is_refused_and_writes_nothing() {
    let (folder, configuration) = folder_store("rollback-empty");
    let outcome = run_installation(&command_arguments(ROLLBACK, &configuration, &[]));
    assert_eq!(outcome.output, format!("{BEFORE_LAYOUT}{REFUSED}"));
    assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 0);
}

#[test]
fn adm_7_10_a_newer_layout_fails_storage_layout_and_skips_the_rollback() {
    let (folder, configuration) = folder_store("rollback-newer");
    TestStore::open(&folder, 0).layout(2);
    let outcome = run_installation(&command_arguments(ROLLBACK, &configuration, &[]));
    assert_eq!(
        outcome.output,
        format!(
            "{BEFORE_LAYOUT}FAIL storage.layout CYX_STO_LAYOUT_NEWER\nskip storage.rollback\n\
             failed\n"
        )
    );
    assert_eq!(outcome.status, ExitStatus::Failed);
}

#[test]
fn adm_7_10_a_folder_that_fails_skips_every_later_step() {
    let named = store_folder("rollback-file").join("a-file");
    std::fs::write(&named, "not a folder").unwrap();
    let configuration = file(
        "rollback-file.toml",
        &format!("[storage]\nfolder = '{}'\n", named.display()),
    );
    let outcome = run_installation(&command_arguments(ROLLBACK, &configuration, &[]));
    assert_eq!(
        outcome.output,
        "ok configuration\nok secrets\nFAIL storage.folder CYX_STO_FOLDER_UNSUPPORTED\n\
         skip storage.layout\nskip storage.rollback\nfailed\n"
    );
    assert_eq!(outcome.status, ExitStatus::Failed);
}

#[test]
fn adm_7_6_adm_7_10_a_configuration_that_fails_does_not_run() {
    let configuration = file("rollback-broken.toml", "[storage\n");
    let outcome = run_installation(&command_arguments(ROLLBACK, &configuration, &[]));
    assert_eq!(
        outcome.output,
        "FAIL configuration CYX_ADM_CONFIG_INVALID\nnot run\n"
    );
    assert_eq!(outcome.status, ExitStatus::CouldNotRun);
    assert_eq!(outcome.status.code(), 2);
}
