//! `ceyx backup` (ADM-7.11, STO-11.17), on stores built in a local folder (issue #184).

use std::ffi::OsStr;
use std::path::Path;

use super::store_cases::TestStore;
use super::{absent_file, command_arguments, file, folder_store, run_installation};
use crate::ExitStatus;

/// The lines of a backup that passes, on a local folder.
pub(super) const BACKUP_PASSES: &str = "ok configuration\nok secrets\nok storage.folder\n\
                                        ok storage.layout\nok backup.write\npassed\n";

/// Runs `ceyx backup` on `configuration` to the archive `archive`.
pub(super) fn backup(configuration: &Path, archive: &Path) -> super::Outcome {
    let option: &OsStr = "--archive".as_ref();
    run_installation(&command_arguments(
        &["backup"],
        configuration,
        &[option, archive.as_os_str()],
    ))
}

#[test]
fn adm_7_11_test_case_14_a_backup_of_a_valid_local_folder_passes() {
    let (folder, configuration) = folder_store("backup-valid");
    let store = TestStore::open(&folder, 0);
    store.kept();
    let before = store.contents();
    let archive = absent_file("backup-valid.zip");
    let outcome = backup(&configuration, &archive);
    assert_eq!(outcome.output, BACKUP_PASSES);
    assert_eq!(outcome.status, ExitStatus::Passed);
    assert_eq!(outcome.status.code(), 0);
    assert!(archive.is_file());
    assert_eq!(store.contents(), before);
}

#[test]
fn adm_7_11_sto_11_17_a_backup_to_an_existing_file_fails_and_keeps_the_file() {
    let (folder, configuration) = folder_store("backup-exists");
    TestStore::open(&folder, 0).kept();
    let archive = file("backup-exists.zip", "already here");
    let outcome = backup(&configuration, &archive);
    assert_eq!(
        outcome.output,
        "ok configuration\nok secrets\nok storage.folder\nok storage.layout\n\
         FAIL backup.write CYX_STO_ARCHIVE_EXISTS\nfailed\n"
    );
    assert_eq!(outcome.status, ExitStatus::Failed);
    assert_eq!(outcome.status.code(), 1);
    assert_eq!(std::fs::read(&archive).unwrap(), b"already here");
}

#[test]
fn adm_7_11_a_newer_layout_fails_storage_layout_and_writes_no_archive() {
    let (folder, configuration) = folder_store("backup-newer");
    TestStore::open(&folder, 0).layout(2);
    let archive = absent_file("backup-newer.zip");
    let outcome = backup(&configuration, &archive);
    assert_eq!(
        outcome.output,
        "ok configuration\nok secrets\nok storage.folder\n\
         FAIL storage.layout CYX_STO_LAYOUT_NEWER\nskip backup.write\nfailed\n"
    );
    assert_eq!(outcome.status, ExitStatus::Failed);
    assert!(!archive.exists());
}

#[test]
fn adm_7_6_adm_7_11_a_configuration_that_fails_does_not_run() {
    let archive = absent_file("backup-broken.zip");
    let configuration = file("backup-broken.toml", "[storage\n");
    let outcome = backup(&configuration, &archive);
    assert_eq!(
        outcome.output,
        "FAIL configuration CYX_ADM_CONFIG_INVALID\nnot run\n"
    );
    assert_eq!(outcome.status, ExitStatus::CouldNotRun);
    assert!(!archive.exists());
}
