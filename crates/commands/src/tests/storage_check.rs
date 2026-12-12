//! `ceyx storage check` and its repair (ADM-7.4, ADM-7.6, ADM-7.9), on stores built in a local
//! folder (issue #174).

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use ceyx_configuration::Registry;

use super::store_cases::TestStore;
use super::{MemorySource, file, run_with, store_folder, words};
use crate::ExitStatus;

/// The lines of the steps before the store is read, on a local folder.
const BEFORE_CONTENTS: &str = "ok configuration\nok secrets\nok storage.folder\n";

/// The arguments `ceyx storage check --config <path>` followed by `more`.
fn storage_check_arguments(path: &Path, more: &[&str]) -> Vec<OsString> {
    let mut arguments = words(&["storage", "check", "--config"]);
    arguments.push(path.as_os_str().to_owned());
    arguments.extend(words(more));
    arguments
}

/// A new store folder `name` and the configuration that names it.
fn folder_store(name: &str) -> (PathBuf, PathBuf) {
    let folder = store_folder(name);
    let text = format!("[storage]\nfolder = '{}'\n", folder.display());
    let configuration = file(&format!("{name}.toml"), &text);
    (folder, configuration)
}

/// Runs `ceyx storage check` on `configuration` with `more`, with the registry of this
/// version.
fn storage_check(configuration: &Path, more: &[&str]) -> super::Outcome {
    run_with(
        &storage_check_arguments(configuration, more),
        &Registry::installation(),
        None,
        &MemorySource::default(),
    )
}

/// The lines of the store of case 29, from `storage.contents` to `storage.sequences`.
fn listed_lines(damaged: &str, dropped: &[String]) -> String {
    dropped.iter().fold(
        format!("FAIL storage.contents CYX_STO_CORRUPT {damaged}\n"),
        |lines, step| lines + "FAIL storage.sequences CYX_STO_CORRUPT " + step + "\n",
    )
}

/// The lines of a store where nothing is listed, without the last line.
const CLEAN: &str = "ok configuration\nok secrets\nok storage.folder\nok storage.contents\n\
                     ok storage.sequences\n";

#[test]
fn adm_7_9_test_case_11_the_store_of_storage_case_29_lists_its_damage() {
    let (folder, configuration) = folder_store("storage-check-29");
    let store = TestStore::open(&folder, 0);
    let (damaged, dropped) = store.case_29();
    let before = store.contents();
    let outcome = storage_check(&configuration, &[]);
    assert_eq!(
        outcome.output,
        format!(
            "{BEFORE_CONTENTS}{}failed\n",
            listed_lines(&damaged, &dropped)
        )
    );
    assert_eq!(outcome.status, ExitStatus::Failed);
    assert_eq!(outcome.status.code(), 1);
    assert_eq!(store.contents(), before);
}

#[test]
fn adm_7_4_adm_7_9_test_case_12_repair_without_confirm_skips_and_deletes_nothing() {
    let (folder, configuration) = folder_store("storage-check-unconfirmed");
    let store = TestStore::open(&folder, 0);
    let (damaged, dropped) = store.case_29();
    let before = store.contents();
    let outcome = storage_check(&configuration, &["--repair"]);
    assert_eq!(
        outcome.output,
        format!(
            "{BEFORE_CONTENTS}{}skip storage.repair\nfailed\n",
            listed_lines(&damaged, &dropped)
        )
    );
    assert_eq!(outcome.status, ExitStatus::Failed);
    assert_eq!(store.contents(), before);
}

#[test]
fn adm_7_4_adm_7_9_test_case_12_repair_with_confirm_then_a_third_run_passes() {
    let (folder, configuration) = folder_store("storage-check-confirmed");
    let store = TestStore::open(&folder, 0);
    let (damaged, dropped) = store.case_29();
    let outcome = storage_check(&configuration, &["--confirm", "--repair"]);
    assert_eq!(
        outcome.output,
        format!(
            "{BEFORE_CONTENTS}{}ok storage.repair\nfailed\n",
            listed_lines(&damaged, &dropped)
        )
    );
    assert_eq!(outcome.status, ExitStatus::Failed);
    let names = store.names();
    assert!(!names.contains(&damaged));
    assert!(dropped.iter().all(|step| !names.contains(step)));
    let outcome = storage_check(&configuration, &[]);
    assert_eq!(outcome.output, format!("{CLEAN}passed\n"));
    assert_eq!(outcome.status, ExitStatus::Passed);
    assert_eq!(outcome.status.code(), 0);
}

#[test]
fn adm_7_9_sto_11_14_a_server_alive_10_seconds_ago_refuses_the_repair() {
    let (folder, configuration) = folder_store("storage-check-alive");
    let store = TestStore::open(&folder, 10);
    let (damaged, dropped) = store.case_29();
    store.sign_of_life();
    let before = store.contents();
    let outcome = storage_check(&configuration, &["--repair", "--confirm"]);
    assert_eq!(
        outcome.output,
        format!(
            "{BEFORE_CONTENTS}{}FAIL storage.repair CYX_STO_STORE_IN_USE\nfailed\n",
            listed_lines(&damaged, &dropped)
        )
    );
    assert_eq!(outcome.status, ExitStatus::Failed);
    assert_eq!(store.contents(), before);
}

#[test]
fn adm_7_9_a_clean_store_passes_and_nothing_is_written() {
    let (folder, configuration) = folder_store("storage-check-clean");
    let store = TestStore::open(&folder, 0);
    let first = store.content("first version");
    store.draft(super::store_cases::GAPPED, 2, &[(1, &first)]);
    let before = store.contents();
    let outcome = storage_check(&configuration, &[]);
    assert_eq!(outcome.output, format!("{CLEAN}passed\n"));
    assert_eq!(outcome.status, ExitStatus::Passed);
    assert_eq!(outcome.status.code(), 0);
    assert_eq!(store.contents(), before);
}

#[test]
fn adm_7_9_an_empty_folder_passes() {
    let (_, configuration) = folder_store("storage-check-empty");
    let outcome = storage_check(&configuration, &[]);
    assert_eq!(outcome.output, format!("{CLEAN}passed\n"));
    assert_eq!(outcome.status, ExitStatus::Passed);
}

#[test]
fn adm_7_6_adm_7_9_test_case_8_a_configuration_without_storage_did_not_run() {
    let configuration = file("storage-check-none.toml", "");
    let outcome = storage_check(&configuration, &["--repair", "--confirm"]);
    assert_eq!(
        outcome.output,
        "FAIL configuration CYX_ADM_CONFIG_INVALID /storage accepted folder endpoint\nnot run\n"
    );
    assert_eq!(outcome.status, ExitStatus::CouldNotRun);
    assert_eq!(outcome.status.code(), 2);
}

#[test]
fn adm_7_5_adm_7_6_test_case_6_storage_check_confirm_did_not_run() {
    let (_, configuration) = folder_store("storage-check-confirm-only");
    let outcome = storage_check(&configuration, &["--confirm"]);
    assert_eq!(
        outcome.output,
        "FAIL arguments CYX_ADM_ARGUMENTS_INVALID\nnot run\n"
    );
    assert_eq!(outcome.status, ExitStatus::CouldNotRun);
}

#[test]
fn adm_7_9_a_folder_naming_a_file_fails_and_skips_every_later_step() {
    let folder = store_folder("storage-check-file");
    let named = folder.join("a-file");
    std::fs::write(&named, "not a folder").unwrap();
    let text = format!("[storage]\nfolder = '{}'\n", named.display());
    let configuration = file("storage-check-file.toml", &text);
    let outcome = storage_check(&configuration, &["--repair"]);
    assert_eq!(
        outcome.output,
        "ok configuration\nok secrets\nFAIL storage.folder CYX_STO_FOLDER_UNSUPPORTED\n\
         skip storage.contents\nskip storage.sequences\nskip storage.repair\nfailed\n"
    );
    assert_eq!(outcome.status, ExitStatus::Failed);
}

#[test]
fn adm_7_9_object_storage_without_its_keys_fails_the_credentials_and_sends_nothing() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let endpoint = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());
    let text = format!(
        "[storage]\nendpoint = \"{endpoint}\"\nbucket = \"ceyx\"\ncredentials = \"environment\"\n"
    );
    let configuration = file("storage-check-object.toml", &text);
    let outcome = storage_check(&configuration, &[]);
    assert_eq!(
        outcome.output,
        "ok configuration\nok secrets\nFAIL storage.credentials CYX_STO_UNAVAILABLE\n\
         skip storage.contents\nskip storage.sequences\nfailed\n"
    );
    assert_eq!(
        listener.accept().map(|_| ()).unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );
    assert_eq!(outcome.status, ExitStatus::Failed);
}

#[test]
fn adm_7_6_adm_7_9_a_secret_that_cannot_be_read_did_not_run() {
    let folder = store_folder("storage-check-secret");
    let text = format!(
        "[storage]\nfolder = '{}'\n[identity]\nclient_secret = {{ env = \"CLIENT_SECRET\" }}\n",
        folder.display()
    );
    let configuration = file("storage-check-secret.toml", &text);
    let outcome = run_with(
        &storage_check_arguments(&configuration, &[]),
        &super::registry(),
        None,
        &MemorySource::default(),
    );
    assert_eq!(
        outcome.output,
        "ok configuration\nFAIL secrets CYX_ADM_SECRET_UNREADABLE /identity/client_secret\n\
         not run\n"
    );
    assert_eq!(outcome.status, ExitStatus::CouldNotRun);
}
