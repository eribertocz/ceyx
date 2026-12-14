//! The built executable `ceyx`, run as a process (ADM-7.2, ADM-7.6).

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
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
         skip storage.proof\nskip storage.clock\nskip storage.layout\nskip identity.discovery\n\
         skip brand\nfailed\n"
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
        "ok configuration\nok secrets\nok storage.folder\nok storage.proof\n\
         ok storage.layout\npassed\n"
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

/// A new empty store folder `name` in the folder of the tests and the configuration that names
/// it.
fn folder_configuration(name: &str) -> std::io::Result<PathBuf> {
    let tests = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    let folder = tests.join(name);
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder)?;
    let path = tests.join(format!("{name}.toml"));
    std::fs::write(
        &path,
        format!("[storage]\nfolder = '{}'\n", folder.display()),
    )?;
    Ok(path)
}

/// The path of the archive `name` in the folder of the tests, removed if it exists.
fn archive_path(name: &str) -> PathBuf {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_file(&path);
    path
}

/// Runs `command` with `--config <configuration>` and `--archive <archive>`, then `more`.
fn with_archive(
    command: &[&str],
    configuration: &Path,
    archive: &Path,
    more: &[&str],
) -> std::io::Result<Output> {
    let mut arguments: Vec<&OsStr> = command.iter().map(OsStr::new).collect();
    arguments.extend([
        OsStr::new("--config"),
        configuration.as_os_str(),
        OsStr::new("--archive"),
        archive.as_os_str(),
    ]);
    arguments.extend(more.iter().map(OsStr::new));
    ceyx(&arguments)
}

#[test]
fn adm_7_11_adm_7_12_the_executable_backs_up_and_restores_a_local_folder() {
    let source = folder_configuration("ceyx-backup-source").unwrap();
    let archive = archive_path("ceyx-backup-source.zip");
    let output = with_archive(&["backup"], &source, &archive, &[]).unwrap();
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "ok configuration\nok secrets\nok storage.folder\nok storage.layout\nok backup.write\n\
         passed\n"
    );
    let target = folder_configuration("ceyx-backup-target").unwrap();
    let output = with_archive(&["restore"], &target, &archive, &["--confirm"]).unwrap();
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "ok configuration\nok secrets\nok archive.read\nok storage.folder\nok storage.empty\n\
         ok restore.write\npassed\n"
    );
    let second = archive_path("ceyx-backup-target.zip");
    let output = with_archive(&["backup"], &target, &second, &[]).unwrap();
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        std::fs::read(&second).unwrap(),
        std::fs::read(&archive).unwrap()
    );
}
