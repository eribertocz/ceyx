//! The built executable `ceyx`, run as a process (ADM-7.2, ADM-7.6).

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// An invented certificate of `ceyx.example`, signed by an invented authority: test data of
/// the secrets of the table `server` (TST-1.5).
const CERTIFICATE: &str = "\
-----BEGIN CERTIFICATE-----\n\
MIIByjCCAXCgAwIBAgIUIL6+jgoaVodMMryZlvGUgnl/olIwCgYIKoZIzj0EAwIw\n\
IjEgMB4GA1UEAwwXSW52ZW50ZWQgdGVzdCBhdXRob3JpdHkwIBcNMjYxMjEzMTg1\n\
MzM2WhgPMjEyNjExMTkxODUzMzZaMBcxFTATBgNVBAMMDGNleXguZXhhbXBsZTBZ\n\
MBMGByqGSM49AgEGCCqGSM49AwEHA0IABGlY3G+odW+EWESdZMNbUaqaKS/54Kub\n\
JMZjQiUAHm9shp1NtrfyJh3LOiNxqcKfB9+GLw6xZK2VicjlR6KGcK6jgYwwgYkw\n\
FwYDVR0RBBAwDoIMY2V5eC5leGFtcGxlMAkGA1UdEwQCMAAwEwYDVR0lBAwwCgYI\n\
KwYBBQUHAwEwDgYDVR0PAQH/BAQDAgeAMB0GA1UdDgQWBBTmTWy5nOmYGdcRQ8PC\n\
MNzfHPn7ODAfBgNVHSMEGDAWgBTEJwQdhqFMYkryMAeIwKO85Fj9WTAKBggqhkjO\n\
PQQDAgNIADBFAiAKGc8BsGIcCOEt+bJuGYGy90MT6gUk/OoyVqYqU1JtawIhAP/l\n\
BlpJ6fJTb2Xw6dJtp9Gs4jclc9Ojghgq0hqD948t\n\
-----END CERTIFICATE-----\n";

/// The invented key of [`CERTIFICATE`].
const KEY: &str = "\
-----BEGIN PRIVATE KEY-----\n\
MIGHAgEAMBMGByqGSM49AgEGCCqGSM49AwEHBG0wawIBAQQg3KS3Vop/TfReVZ5y\n\
WTnj/R1P0K7g+FhsCizQsZUf/YChRANCAARpWNxvqHVvhFhEnWTDW1Gqmikv+eCr\n\
myTGY0IlAB5vbIadTba38iYdyzojcanCnwffhi8OsWStlYnI5UeihnCu\n\
-----END PRIVATE KEY-----\n";

/// The invented key of `keys.sessions`: the bytes 0x20 to 0x3f.
const SESSION_KEY: &str = "202122232425262728292a2b2c2d2e2f303132333435363738393a3b3c3d3e3f";

/// The invented key of `keys.signing`: an Ed25519 key in PKCS #8, as PEM.
const SIGNING_KEY: &str = "\
-----BEGIN PRIVATE KEY-----\n\
MC4CAQAwBQYDK2VwBCIEIAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8g\n\
-----END PRIVATE KEY-----\n";

/// Runs the built executable with `arguments`, without `CEYX_CONFIG`, with the secrets of
/// [`configuration_of`] in its variables.
fn ceyx(arguments: &[&std::ffi::OsStr]) -> std::io::Result<Output> {
    Command::new(env!("CARGO_BIN_EXE_ceyx"))
        .args(arguments)
        .env_remove("CEYX_CONFIG")
        .env("TLS_CERTIFICATE", CERTIFICATE)
        .env("TLS_KEY", KEY)
        .env("CLIENT_SECRET", "invented-secret")
        .env("SESSION_KEY", SESSION_KEY)
        .env("SIGNING_KEY", SIGNING_KEY)
        .output()
}

/// The configuration of 0.4.0 of the store folder `folder`, with the tables 0.4.0 requires and
/// their secrets in variables; its issuer is under `.invalid`, so that no provider answers.
fn configuration_of(folder: &Path) -> String {
    format!(
        "[storage]\nfolder = '{}'\n\n\
         [server]\naddress = \"https://ceyx.example\"\nlisten_port = 8443\n\
         tls_certificate = {{ env = \"TLS_CERTIFICATE\" }}\ntls_key = {{ env = \"TLS_KEY\" }}\n\n\
         [[identity.issuers]]\nid = \"people\"\nissuer = \"https://issuer.invalid\"\nclient_id = \"ceyx\"\n\
         client_secret = {{ env = \"CLIENT_SECRET\" }}\n\n\
         [keys]\nsessions = [{{ env = \"SESSION_KEY\" }}]\n\
         signing = [{{ env = \"SIGNING_KEY\" }}]\n\n\
         [accipiter]\naddress = \"https://accipiter.example\"\n",
        folder.display()
    )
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
fn adm_2_3_adm_7_6_the_executable_check_of_a_valid_local_folder_fails_only_identity_discovery() {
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
         /identity/issuers/0/issuer\nfailed\n"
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
    assert_eq!(output.stdout, b"ceyx 0.4.0\n");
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
