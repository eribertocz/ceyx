//! The steps `accipiter.version` and `accipiter.ready` (ADM-2.3, ADM-7.13), the second against the
//! test implementation of Accipiter (PRF-2.12), over HTTPS with an invented authority.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;

use ceyx_configuration::{Registry, SecretSource};
use ceyx_contracts::error::Failure;
use ceyx_sign_in::attempt::ProviderCalls;

use super::identity::FakeProvider;
use super::serve::{ACCIPITER_DOWN, NO_ACCIPITER, configuration_text, secrets};
use super::{file, messages, ports, store_folder, words};
use crate::{ExitStatus, ServerDoor, ServingFuture, StartedServer, run};

/// The certificate of the invented authority.
const AUTHORITY: &str = "\
-----BEGIN CERTIFICATE-----\n\
MIIBqzCCAVGgAwIBAgIUebmxUebFLEx/BNXaLE8jpVbA/3owCgYIKoZIzj0EAwIw\n\
IjEgMB4GA1UEAwwXSW52ZW50ZWQgdGVzdCBhdXRob3JpdHkwIBcNMjYxMjIzMDIz\n\
MzU2WhgPMjEyNjExMjkwMjMzNTZaMCIxIDAeBgNVBAMMF0ludmVudGVkIHRlc3Qg\n\
YXV0aG9yaXR5MFkwEwYHKoZIzj0CAQYIKoZIzj0DAQcDQgAEIiudcGbvCUol7mX1\n\
KxqVWxkHYt5NchwBtonykByFred3ctkMCxXJ5S5UPBeXMgx3aW3jS4GuiUJs1Yfe\n\
UWp5u6NjMGEwHQYDVR0OBBYEFNvRFysmeFQNGK6zPnplDFHQGDqaMB8GA1UdIwQY\n\
MBaAFNvRFysmeFQNGK6zPnplDFHQGDqaMA8GA1UdEwEB/wQFMAMBAf8wDgYDVR0P\n\
AQH/BAQDAgIEMAoGCCqGSM49BAMCA0gAMEUCIQCUa3ij7IQEeVcHJxdFCNaSmlx6\n\
13DggcRFDhQjovPkBQIgd8BgVgwrX8aPyUeeylxpLKVs/eqkqPuGz4wYI3gG/uc=\n\
-----END CERTIFICATE-----\n";

/// The certificate of `localhost` and `127.0.0.1`, signed by the authority.
const CERTIFICATE: &str = "\
-----BEGIN CERTIFICATE-----\n\
MIIByTCCAXCgAwIBAgIUF1Fcjelj0OZOYr4Kk3tQ5gOgntcwCgYIKoZIzj0EAwIw\n\
IjEgMB4GA1UEAwwXSW52ZW50ZWQgdGVzdCBhdXRob3JpdHkwIBcNMjYxMjIzMDIz\n\
MzU2WhgPMjEyNjExMjkwMjMzNTZaMBQxEjAQBgNVBAMMCWxvY2FsaG9zdDBZMBMG\n\
ByqGSM49AgEGCCqGSM49AwEHA0IABFlwNQUZoSJ5kYrs23bWxOx5r9uzx+QyMVic\n\
mjRRoDHzcQjEgZTtsmU8xknknokk4y0Sc1z+8+GzEFxxcn8FqiajgY8wgYwwGgYD\n\
VR0RBBMwEYIJbG9jYWxob3N0hwR/AAABMAkGA1UdEwQCMAAwEwYDVR0lBAwwCgYI\n\
KwYBBQUHAwEwDgYDVR0PAQH/BAQDAgeAMB0GA1UdDgQWBBQ37MMN+6B+GWmKGnRK\n\
YJ2t9Z/x4DAfBgNVHSMEGDAWgBTb0RcrJnhUDRiusz56ZQxR0Bg6mjAKBggqhkjO\n\
PQQDAgNHADBEAiBdhubrPlpaTDBAcUwkTOcQQr8uAVr8hZZqd7Oe34tZCAIgYxYT\n\
3CG9HmtdiuWIXkF2MAFsP5hEloIoZ/EKpwc0hhg=\n\
-----END CERTIFICATE-----\n";

/// The key of [`CERTIFICATE`].
const KEY: &str = "\
-----BEGIN PRIVATE KEY-----\n\
MIGHAgEAMBMGByqGSM49AgEGCCqGSM49AwEHBG0wawIBAQQg8SG2GYZ506EhzBqE\n\
RTs++czd7wqRZHlHPJlSdXoPkYKhRANCAARZcDUFGaEieZGK7Nt21sTsea/bs8fk\n\
MjFYnJo0UaAx83EIxIGU7bJlPMZJ5J6JJOMtEnNc/vPhsxBccXJ/Baom\n\
-----END PRIVATE KEY-----\n";

/// The secrets of the configuration of the tests of `serve`, and the files as they are.
struct Files;

impl SecretSource for Files {
    fn read_file(&self, path: &Path) -> Option<Vec<u8>> {
        std::fs::read(path).ok()
    }

    fn read_variable(&self, name: &str) -> Option<String> {
        secrets().read_variable(name)
    }
}

/// A server that stops at once.
struct Door;

impl ServerDoor for Door {
    fn start(&self, _: StartedServer) -> Result<ServingFuture<'_>, Failure> {
        Ok(Box::pin(std::future::ready(())))
    }
}

/// A running laboratory that serves HTTPS with [`CERTIFICATE`], which ends with the test.
struct Laboratory {
    /// Its process, whose standard input ends it when it closes.
    process: Child,
    /// The address of Accipiter.
    address: String,
    /// The host and the port of control.
    control: String,
}

impl Drop for Laboratory {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}

impl Laboratory {
    /// Starts it.
    fn start() -> Self {
        let program = std::env::var_os("CEYX_LABORATORY")
            .expect("CEYX_LABORATORY names the program `just laboratory` builds");
        let mut process = Command::new(program)
            .args(["--with-parent", "--fixtures", "dashboard_a"])
            .arg("--certificate")
            .arg(file("accipiter-certificate.pem", CERTIFICATE))
            .arg("--key")
            .arg(file("accipiter-key.pem", KEY))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .expect("the laboratory starts");
        let mut line = String::new();
        BufReader::new(process.stdout.take().unwrap())
            .read_line(&mut line)
            .unwrap();
        // {"address":"https://localhost:1","control":"http://localhost:2"}
        let texts: Vec<&str> = line.split('"').collect();
        Self {
            address: texts[3].to_owned(),
            control: texts[7].strip_prefix("http://").unwrap().to_owned(),
            process,
        }
    }

    /// Asks the case `case`.
    fn case(&self, case: &str) {
        let mut stream = TcpStream::connect(&self.control).unwrap();
        let length = case.len();
        write!(
            stream,
            "PUT /case HTTP/1.1\r\nhost: localhost\r\nconnection: close\r\n\
             content-length: {length}\r\n\r\n{case}"
        )
        .unwrap();
        let mut answer = String::new();
        stream.read_to_string(&mut answer).unwrap();
        assert!(answer.starts_with("HTTP/1.1 204"), "{answer}");
    }
}

/// The configuration `name` whose Accipiter is at `address`, with the lines `more` in its table, and
/// which trusts [`AUTHORITY`], in a file of its own: the tests run at once.
fn configuration(name: &str, address: &str, more: &str) -> PathBuf {
    let authority = file(&format!("{name}-authority.pem"), AUTHORITY);
    let trusting = format!("[server]\ntrusted_authorities = '{}'", authority.display());
    let text = configuration_text(&store_folder(name), more)
        .replace("[server]", &trusting)
        .replace(NO_ACCIPITER, address);
    file(&format!("{name}.toml"), &text)
}

/// Runs `ceyx <command>` on the configuration at `path`: its lines after `ok identity.discovery`,
/// those of `serve` the messages of its records, and the status.
fn run_on(command: &str, path: &Path) -> (String, ExitStatus) {
    let mut arguments = words(&[command, "--config"]);
    arguments.push(path.as_os_str().to_owned());
    let no_variable = |_: &str| None;
    let mut ports = ports(&no_variable);
    let provider: Arc<dyn ProviderCalls> = FakeProvider::valid();
    let door = move |_| Arc::clone(&provider);
    ports.identity_provider = &door;
    ports.server = Some(&Door);
    let mut output = Vec::new();
    let status = run(
        arguments,
        &Registry::installation_0_5_0(),
        |_: &str| None,
        &Files,
        &ports,
        &mut output,
    );
    let mut output = String::from_utf8(output).unwrap();
    if command == "serve" {
        output = messages(&output);
    }
    let Some((_, lines)) = output.split_once("ok identity.discovery\n") else {
        panic!("{output}");
    };
    (lines.to_owned(), status)
}

#[test]
fn adm_2_3_adm_4_1_check_passes_when_accipiter_is_ready_and_its_version_was_tested() {
    let laboratory = Laboratory::start();
    let version = "version = \"0.9.3\"\n";
    let path = configuration("accipiter-ready", &laboratory.address, version);
    let (output, status) = run_on("check", &path);
    assert_eq!(output, "ok accipiter.version\nok accipiter.ready\npassed\n");
    assert_eq!(status, ExitStatus::Passed);
    laboratory.case(r#"{"not_ready":true}"#);
    let (output, status) = run_on("check", &path);
    let expected = format!("ok accipiter.version\n{ACCIPITER_DOWN}failed\n");
    assert_eq!(output, expected);
    assert_eq!(status, ExitStatus::Failed);
}

#[test]
fn adm_2_3_adm_7_6_without_a_version_only_accipiter_ready_is_printed() {
    let path = configuration("accipiter-no-version", NO_ACCIPITER, "");
    let (output, _) = run_on("check", &path);
    assert_eq!(output, format!("{ACCIPITER_DOWN}failed\n"));
}

#[test]
fn cin_5_1_adm_4_1_test_case_18_a_version_out_of_the_matrix_is_refused_by_check_and_by_serve() {
    let refused = "FAIL accipiter.version CYX_ADM_ACCIPITER_UNSUPPORTED /accipiter/version \
                   accepted 0.9.0 0.9.0\n";
    for (name, version) in [
        ("accipiter-old", "0.8.0"),
        ("accipiter-new", "0.10.0"),
        ("accipiter-major", "1.8.0"),
    ] {
        let version = format!("version = \"{version}\"\n");
        let path = configuration(name, NO_ACCIPITER, &version);
        let (output, _) = run_on("check", &path);
        assert_eq!(output, format!("{refused}{ACCIPITER_DOWN}failed\n"));
        let (output, status) = run_on("serve", &path);
        let skipped = "skip server.register\nskip server.listen\nfailed\n";
        assert_eq!(output, format!("{refused}{skipped}"));
        assert_eq!(status, ExitStatus::Failed);
    }
}

#[test]
fn adm_7_13_adm_4_3_a_server_starts_with_accipiter_down() {
    let version = "version = \"0.9.0\"\n";
    let path = configuration("accipiter-down", NO_ACCIPITER, version);
    let (output, status) = run_on("serve", &path);
    assert_eq!(
        output,
        "ok accipiter.version\nok server.register\nok server.listen\npassed\n"
    );
    assert_eq!(status, ExitStatus::Passed);
}
