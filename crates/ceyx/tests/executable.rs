//! The built executable `ceyx`, run as a process (ADM-7.2, ADM-7.6).

use std::path::PathBuf;
use std::process::{Command, Output};

/// Runs the built executable with `arguments`, without `CEYX_CONFIG`.
fn ceyx(arguments: &[&std::ffi::OsStr]) -> std::io::Result<Output> {
    Command::new(env!("CARGO_BIN_EXE_ceyx"))
        .args(arguments)
        .env_remove("CEYX_CONFIG")
        .output()
}

#[test]
fn adm_7_2_adm_7_6_the_executable_without_argument_could_not_run() {
    let output = ceyx(&[]).unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "FAIL arguments CYX_ADM_ARGUMENTS_INVALID\nnot run\n"
    );
}

#[test]
fn adm_7_2_adm_7_6_the_executable_check_of_a_file_that_is_not_toml_failed() {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("ceyx-not-toml.toml");
    std::fs::write(&path, "this is = not = toml\n").unwrap();
    let output = ceyx(&["check".as_ref(), "--config".as_ref(), path.as_os_str()]).unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "FAIL configuration CYX_ADM_CONFIG_INVALID\nskip secrets\nskip storage.folder\n\
         skip storage.proof\nskip storage.clock\nfailed\n"
    );
}

#[test]
fn adm_2_3_adm_7_6_the_executable_check_of_a_valid_local_folder_passed() {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("ceyx-check-folder");
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("ceyx-check-folder.toml");
    std::fs::write(
        &path,
        format!("[storage]\nfolder = '{}'\n", folder.display()),
    )
    .unwrap();
    let output = ceyx(&["check".as_ref(), "--config".as_ref(), path.as_os_str()]).unwrap();
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "ok configuration\nok secrets\nok storage.folder\nok storage.proof\npassed\n"
    );
}

#[test]
fn adm_7_9_the_executable_storage_check_of_a_clean_folder_passed() {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("ceyx-storage-check-folder");
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("ceyx-storage-check-folder.toml");
    std::fs::write(
        &path,
        format!("[storage]\nfolder = '{}'\n", folder.display()),
    )
    .unwrap();
    let output = ceyx(&[
        "storage".as_ref(),
        "check".as_ref(),
        "--config".as_ref(),
        path.as_os_str(),
    ])
    .unwrap();
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "ok configuration\nok secrets\nok storage.folder\nok storage.contents\n\
         ok storage.sequences\npassed\n"
    );
    assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 0);
}
