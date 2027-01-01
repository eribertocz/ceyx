//! The storage steps of `ceyx check` and their lines (ADM-2.3, ADM-7.6).

use std::io::ErrorKind;
use std::net::TcpListener;

use ceyx_configuration::Registry;

use super::{
    MemorySource, check_arguments, file, folder_line, registry, run_with, run_with_variables,
    store_folder,
};
use crate::ExitStatus;

/// Runs `ceyx check` on the file `name` holding `text`, with the registry of this version.
fn check_installation(name: &str, text: &str) -> super::Outcome {
    let path = file(name, text);
    run_with(
        &check_arguments(&path, &[]),
        &Registry::installation(),
        None,
        &MemorySource::default(),
    )
}

#[test]
fn adm_2_3_adm_7_6_test_case_5_a_valid_local_folder_passes_without_a_clock_line() {
    let text = format!("[storage]\n{}", folder_line("storage-valid"));
    let outcome = check_installation("storage-valid.toml", &text);
    assert_eq!(
        outcome.output,
        "ok configuration\nok secrets\nok storage.folder\nok storage.proof\nok storage.layout\n\
         passed\n"
    );
    assert!(!outcome.output.contains("storage.clock"));
    assert_eq!(outcome.status, ExitStatus::Passed);
    assert_eq!(outcome.status.code(), 0);
}

#[test]
fn adm_2_3_adm_7_6_a_folder_naming_a_file_fails_and_skips_the_proof() {
    let folder = store_folder("storage-file");
    let named = folder.join("a-file");
    std::fs::write(&named, "not a folder").unwrap();
    let text = format!("[storage]\nfolder = '{}'\n", named.display());
    let outcome = check_installation("storage-file.toml", &text);
    assert_eq!(
        outcome.output,
        "ok configuration\nok secrets\nFAIL storage.folder CYX_STO_FOLDER_UNSUPPORTED\n\
         skip storage.proof\nskip storage.layout\nfailed\n"
    );
    assert!(!outcome.output.contains("a-file"));
    assert_eq!(outcome.status, ExitStatus::Failed);
    assert_eq!(outcome.status.code(), 1);
}

#[test]
fn adm_2_3_adm_7_6_test_case_4_a_region_with_a_space_skips_every_later_step() {
    let text = "[storage]\nendpoint = \"https://objects.example.com\"\nbucket = \"ceyx\"\n\
                region = \"EU West\"\n";
    let outcome = check_installation("storage-region.toml", text);
    assert_eq!(
        outcome.output,
        "FAIL configuration CYX_ADM_CONFIG_INVALID /storage/region accepted 1 63\n\
         skip secrets\nskip storage.folder\nskip storage.proof\nskip storage.clock\n\
         skip storage.layout\nskip identity.discovery\nskip brand\n\
                               skip accipiter.version\nskip accipiter.ready\nfailed\n"
    );
    assert_eq!(outcome.status, ExitStatus::Failed);
    assert_eq!(outcome.status.code(), 1);
}

#[test]
fn adm_2_3_adm_7_6_object_storage_without_its_keys_fails_the_proof_and_sends_nothing() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let endpoint = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());
    let text = format!(
        "[storage]\nendpoint = \"{endpoint}\"\nbucket = \"ceyx\"\ncredentials = \"environment\"\n"
    );
    let path = file("storage-object.toml", &text);
    let outcome = run_with_variables(
        &check_arguments(&path, &[]),
        &Registry::installation(),
        None,
        &MemorySource::default(),
        &|name: &str| (name == "AWS_SECRET_ACCESS_KEY").then(|| "secret-key".to_owned()),
    );
    assert_eq!(
        outcome.output,
        "ok configuration\nok secrets\nFAIL storage.proof CYX_STO_UNAVAILABLE\n\
         skip storage.clock\nskip storage.layout\nfailed\n"
    );
    assert!(!outcome.output.contains("127.0.0.1"));
    assert!(!outcome.output.contains("ok storage.proof"));
    assert_eq!(
        listener.accept().map(|_| ()).unwrap_err().kind(),
        ErrorKind::WouldBlock
    );
    assert_eq!(outcome.status, ExitStatus::Failed);
}

#[test]
fn adm_2_3_adm_7_6_a_store_that_cannot_be_named_fails_the_proof_as_internal() {
    let path = file("storage-unnamed.toml", "[storage]\nregion = \"eu-west\"\n");
    let outcome = run_with(
        &check_arguments(&path, &[]),
        &registry(),
        None,
        &MemorySource::default(),
    );
    assert_eq!(
        outcome.output,
        "ok configuration\nok secrets\nFAIL storage.proof CYX_INTERNAL\nskip storage.layout\nfailed\n"
    );
    assert_eq!(outcome.status, ExitStatus::Failed);
}
