//! `ceyx restore` (ADM-7.4, ADM-7.12, STO-11.18), on stores built in a local folder (issue
//! #184).

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use super::backup::{BACKUP_PASSES, backup};
use super::store_cases::TestStore;
use super::{absent_file, command_arguments, file, folder_store, run_installation};
use crate::ExitStatus;

/// The lines of a restore up to `storage.folder`, on a local folder.
const BEFORE_EMPTY: &str = "ok configuration\nok secrets\nok archive.read\nok storage.folder\n";

/// Runs `ceyx restore` of `archive` on `configuration`, with `--confirm` when `confirm`.
fn restore(configuration: &Path, archive: &Path, confirm: bool) -> super::Outcome {
    let (option, confirmation): (&OsStr, &OsStr) = ("--archive".as_ref(), "--confirm".as_ref());
    let mut more = vec![option, archive.as_os_str()];
    if confirm {
        more.push(confirmation);
    }
    run_installation(&command_arguments(&["restore"], configuration, &more))
}

/// A store that a backup keeps whole, backed up to the archive `name`: the archive and the
/// objects of the store.
fn backed_up(name: &str) -> (PathBuf, Vec<(String, Vec<u8>)>) {
    let (folder, configuration) = folder_store(&format!("{name}-source"));
    let store = TestStore::open(&folder, 0);
    store.kept();
    let archive = absent_file(&format!("{name}.zip"));
    assert_eq!(backup(&configuration, &archive).output, BACKUP_PASSES);
    (archive, store.contents())
}

#[test]
fn adm_7_4_adm_7_12_test_case_15_restore_without_confirm_then_with_it_then_again() {
    let (archive, source) = backed_up("restore-15");
    let (folder, configuration) = folder_store("restore-15-target");
    let target = TestStore::open(&folder, 0);
    let outcome = restore(&configuration, &archive, false);
    assert_eq!(
        outcome.output,
        format!("{BEFORE_EMPTY}ok storage.empty\nskip restore.write\nfailed\n")
    );
    assert_eq!(outcome.status, ExitStatus::Failed);
    assert_eq!(outcome.status.code(), 1);
    assert!(target.names().is_empty());
    let outcome = restore(&configuration, &archive, true);
    assert_eq!(
        outcome.output,
        format!("{BEFORE_EMPTY}ok storage.empty\nok restore.write\npassed\n")
    );
    assert_eq!(outcome.status, ExitStatus::Passed);
    assert_eq!(target.contents(), source);
    let outcome = restore(&configuration, &archive, true);
    assert_eq!(
        outcome.output,
        format!("{BEFORE_EMPTY}FAIL storage.empty CYX_STO_NOT_EMPTY\nskip restore.write\nfailed\n")
    );
    assert_eq!(outcome.status, ExitStatus::Failed);
    assert_eq!(target.contents(), source);
}

#[test]
fn adm_7_12_a_backup_of_the_restored_store_has_the_same_bytes() {
    let (archive, _) = backed_up("restore-again");
    let (_, configuration) = folder_store("restore-again-target");
    assert_eq!(
        restore(&configuration, &archive, true).status,
        ExitStatus::Passed
    );
    let second = absent_file("restore-again-second.zip");
    assert_eq!(backup(&configuration, &second).output, BACKUP_PASSES);
    assert_eq!(
        std::fs::read(&second).unwrap(),
        std::fs::read(&archive).unwrap()
    );
}

/// The lines after a failed `archive.read`.
const AFTER_ARCHIVE: &str = "skip storage.folder\nskip storage.empty\nskip restore.write\nfailed\n";

#[test]
fn adm_7_12_sto_11_18_a_file_that_is_not_an_archive_fails_archive_read() {
    let archive = file("restore-not-zip.zip", "this is not a ZIP file");
    let (folder, configuration) = folder_store("restore-not-zip-target");
    let outcome = restore(&configuration, &archive, true);
    assert_eq!(
        outcome.output,
        format!(
            "ok configuration\nok secrets\nFAIL archive.read CYX_STO_ARCHIVE_INVALID\n\
             {AFTER_ARCHIVE}"
        )
    );
    assert_eq!(outcome.status, ExitStatus::Failed);
    assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 0);
}

#[test]
fn adm_7_12_sto_11_18_a_damaged_entry_fails_archive_read_with_its_name() {
    let (archive, source) = backed_up("restore-damaged");
    let (content, bytes) = source
        .iter()
        .find(|(name, _)| name.starts_with("content/"))
        .unwrap();
    let mut archived = std::fs::read(&archive).unwrap();
    let at = archived
        .windows(bytes.len())
        .position(|window| window == bytes.as_slice())
        .unwrap();
    archived[at] ^= 0x01;
    std::fs::write(&archive, archived).unwrap();
    let (folder, configuration) = folder_store("restore-damaged-target");
    let outcome = restore(&configuration, &archive, true);
    assert_eq!(
        outcome.output,
        format!(
            "ok configuration\nok secrets\nFAIL archive.read CYX_STO_ARCHIVE_INVALID {content}\n\
             {AFTER_ARCHIVE}"
        )
    );
    assert_eq!(outcome.status, ExitStatus::Failed);
    assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 0);
}

#[test]
fn adm_7_6_adm_7_12_a_configuration_that_fails_does_not_run() {
    let (archive, _) = backed_up("restore-broken");
    let configuration = file("restore-broken.toml", "[storage\n");
    let outcome = restore(&configuration, &archive, true);
    assert_eq!(
        outcome.output,
        "FAIL configuration CYX_ADM_CONFIG_INVALID\nnot run\n"
    );
    assert_eq!(outcome.status, ExitStatus::CouldNotRun);
}
