//! The built executable `ceyx`, run as a process (ADM-7.2, ADM-7.6).

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

#[cfg(test)]
#[path = "invented/installation.rs"]
mod installation;

use installation::{configuration_of, with_secrets};

/// Runs the built executable with `arguments`, without `CEYX_CONFIG`, with the secrets of
/// [`configuration_of`] in its variables.
fn ceyx(arguments: &[&std::ffi::OsStr]) -> std::io::Result<Output> {
    with_secrets(Command::new(env!("CARGO_BIN_EXE_ceyx")).args(arguments)).output()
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
         skip brand\nskip accipiter.version\nskip accipiter.ready\nfailed\n"
    );
}

#[test]
fn adm_2_3_adm_7_6_the_executable_check_of_a_valid_local_folder_fails_only_what_is_not_there() {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("ceyx-check-folder");
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("ceyx-check-folder.toml");
    std::fs::write(&path, configuration_of(&folder)).unwrap();
    let output = ceyx(&["check".as_ref(), "--config".as_ref(), path.as_os_str()]).unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "ok configuration\nok secrets\nok storage.folder\nok storage.proof\n\
         ok storage.layout\nFAIL identity.discovery CYX_SIGN_PROVIDER_UNAVAILABLE \
         /identity/issuers/0/issuer\nFAIL accipiter.ready CYX_ADM_NEIGHBOR_UNAVAILABLE \
         /accipiter/address\nfailed\n"
    );
}

#[test]
fn adm_7_9_the_executable_storage_check_of_a_clean_folder_passed() {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("ceyx-storage-check-folder");
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("ceyx-storage-check-folder.toml");
    std::fs::write(&path, configuration_of(&folder)).unwrap();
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
    std::fs::write(&path, configuration_of(&folder))?;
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

#[test]
fn rel_4_1_test_case_14_the_executable_says_its_version() {
    let output = ceyx(&["version".as_ref()]).unwrap();
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(output.stdout, b"ceyx 0.5.0\n");
    assert!(output.stderr.is_empty());
}

#[test]
fn rel_4_2_test_case_15_the_executable_probe_without_a_server_or_a_configuration_failed() {
    let configuration = folder_configuration("ceyx-probe").unwrap();
    // A port nothing listens on: it was free a moment ago.
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let text = std::fs::read_to_string(&configuration).unwrap();
    let text = text.replace("listen_port = 8443", &format!("listen_port = {port}"));
    std::fs::write(&configuration, text).unwrap();
    let absent = configuration.with_extension("absent");
    let cases: [&[&OsStr]; 3] = [
        &["probe".as_ref()],
        &["probe".as_ref(), "--config".as_ref(), absent.as_ref()],
        &[
            "probe".as_ref(),
            "--config".as_ref(),
            configuration.as_ref(),
        ],
    ];
    for arguments in cases {
        let output = ceyx(arguments).unwrap();
        assert_eq!(output.status.code(), Some(1), "{arguments:?}");
        assert_eq!(output.stdout, b"failed\n", "{arguments:?}");
        assert!(output.stderr.is_empty());
    }
}

#[test]
fn rel_4_7_test_case_20_the_executable_serve_that_fails_writes_only_records() {
    let not_toml = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("ceyx-serve-not-toml.toml");
    std::fs::write(&not_toml, "this is = not = toml\n").unwrap();
    let no_issuer = folder_configuration("ceyx-serve-no-issuer").unwrap();
    let cases: [(&[&OsStr], i32, &str, &str); 3] = [
        (
            &["serve".as_ref()],
            2,
            "FAIL arguments CYX_ADM_ARGUMENTS_INVALID",
            "not run",
        ),
        (
            &["serve".as_ref(), "--config".as_ref(), not_toml.as_ref()],
            2,
            "FAIL configuration CYX_ADM_CONFIG_INVALID",
            "not run",
        ),
        (
            &["serve".as_ref(), "--config".as_ref(), no_issuer.as_ref()],
            1,
            "FAIL identity.discovery CYX_SIGN_PROVIDER_UNAVAILABLE /identity/issuers/0/issuer",
            "failed",
        ),
    ];
    for (arguments, code, problem, last) in cases {
        let output = ceyx(arguments).unwrap();
        assert_eq!(output.status.code(), Some(code), "{arguments:?}");
        assert!(output.stderr.is_empty(), "{arguments:?}");
        let text = String::from_utf8(output.stdout).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        for line in &lines {
            assert!(line.starts_with("{\"timestamp\":\"2"), "{line}");
            assert!(line.ends_with("\"}"), "{line}");
        }
        let record = |message: &str| format!("\"level\":\"error\",\"message\":\"{message}\"}}");
        assert!(
            lines.iter().any(|line| line.ends_with(&record(problem))),
            "{text}"
        );
        assert!(lines.last().unwrap().ends_with(&record(last)), "{text}");
    }
}
