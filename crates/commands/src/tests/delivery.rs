//! The configuration of 0.4.0 through the commands: what an installer writes (REL-2.4, REL-3).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ceyx_configuration::{Registry, SecretSource};
use ceyx_sign_in::attempt::ProviderCalls;

use super::identity::FakeProvider;
use super::serve::{configuration_text, secrets};
use super::{file, messages, ports, store_folder, words};
use crate::{ExitStatus, run};

/// A text no output may hold.
const MARK: &str = "MARKED-PRIVATE-KEY";

/// The secrets of the configuration of the tests of `serve`, and files.
struct Files(BTreeMap<PathBuf, String>);

impl SecretSource for Files {
    fn read_file(&self, path: &Path) -> Option<Vec<u8>> {
        self.0.get(path).map(|text| text.clone().into_bytes())
    }

    fn read_variable(&self, name: &str) -> Option<String> {
        secrets().read_variable(name)
    }
}

/// Runs `command` with the words `more` on the configuration at `path`, its files those of
/// `files` and its provider one whose discovery document is valid; gives the output, or the
/// messages of the records of `serve`, and the status.
fn run_on(command: &str, path: &Path, more: &[&str], files: &Files) -> (String, ExitStatus) {
    let mut arguments = words(&[command, "--config"]);
    arguments.push(path.as_os_str().to_owned());
    arguments.extend(words(more));
    let no_variable = |_: &str| None;
    let mut ports = ports(&no_variable);
    let provider: Arc<dyn ProviderCalls> = FakeProvider::valid();
    let door = move |_| Arc::clone(&provider);
    ports.identity_provider = &door;
    let mut output = Vec::new();
    let status = run(
        arguments,
        &Registry::installation_0_4_0(),
        |_: &str| None,
        files,
        &ports,
        &mut output,
    );
    let output = String::from_utf8(output).unwrap();
    if command == "serve" {
        return (messages(&output), status);
    }
    (output, status)
}

/// The configuration `name` of 0.4.0 with `from` written as `to`.
fn changed(name: &str, from: &str, to: &str) -> PathBuf {
    let text = configuration_text(&store_folder(name), "");
    assert!(text.contains(from), "{from}");
    file(&format!("{name}.toml"), &text.replace(from, to))
}

/// No file.
fn no_file() -> Files {
    Files(BTreeMap::new())
}

#[test]
fn rel_2_4_a_file_with_only_the_keys_an_installer_binds_passes_the_check() {
    let path = changed("delivery-minimal", "[storage]", "[storage]");
    let (output, status) = run_on("check", &path, &[], &no_file());
    assert!(
        output.ends_with("ok identity.discovery\npassed\n"),
        "{output}"
    );
    assert_eq!(status, ExitStatus::Passed);
}

#[test]
fn rel_3_2_test_case_8_the_text_of_a_key_as_tls_key_is_refused_and_in_no_output() {
    let key = format!(
        "tls_key = \"\"\"-----BEGIN PRIVATE KEY-----\n{MARK}\n-----END PRIVATE KEY-----\"\"\""
    );
    let path = changed("delivery-key-text", "tls_key = { env = \"TLS_KEY\" }", &key);
    let refused = "FAIL configuration CYX_ADM_CONFIG_INVALID /server/tls_key accepted env file\n";
    let (checked, _) = run_on("check", &path, &["--print"], &no_file());
    assert!(checked.starts_with(refused), "{checked}");
    let (served, status) = run_on("serve", &path, &[], &no_file());
    assert_eq!(served, format!("{refused}not run\n"));
    assert_eq!(status, ExitStatus::CouldNotRun);
    for output in [checked, served] {
        assert!(!output.contains(MARK), "{output}");
        assert!(!output.contains("BEGIN"), "{output}");
    }
}

#[test]
fn rel_3_2_the_effective_configuration_shows_a_path_as_the_file_of_a_secret() {
    let key = file("delivery-tls-key.pem", "");
    let path = changed(
        "delivery-key-path",
        "{ env = \"TLS_KEY\" }",
        &format!("'{}'", key.display()),
    );
    let tls_key = secrets().read_variable("TLS_KEY").unwrap();
    let files = Files(BTreeMap::from([(key.clone(), tls_key)]));
    let (output, status) = run_on("check", &path, &["--print"], &files);
    assert_eq!(status, ExitStatus::Passed, "{output}");
    let (_, effective) = output.split_once("passed\n").unwrap();
    let line = effective
        .lines()
        .find(|line| line.starts_with("tls_key = "))
        .unwrap();
    assert!(line.starts_with("tls_key = { file = "), "{line}");
}

#[test]
fn rel_3_9_test_case_13_a_file_of_0_3_0_names_the_key_that_replaces_each_one() {
    let text = format!(
        "[storage]\nfolder = '{}'\n[server]\naddress = \"https://ceyx.example\"\n\
         listen = \"127.0.0.1:8443\"\ntls_certificate = {{ env = \"C\" }}\ntls_key = {{ env = \"K\" }}\n\
         [identity]\nissuer = \"https://issuer.example\"\nclient_id = \"ceyx\"\n\
         client_secret = {{ env = \"S\" }}\n\
         [keys]\nsessions = [{{ env = \"A\" }}]\nsigning = [{{ env = \"B\" }}]\n\
         [accipiter]\nresource = \"https://accipiter.example\"\n",
        store_folder("delivery-0-3-0").display()
    );
    let path = file("delivery-0-3-0.toml", &text);
    let (output, _) = run_on("serve", &path, &[], &no_file());
    let invalid = "FAIL configuration CYX_ADM_CONFIG_INVALID";
    assert_eq!(
        output,
        format!(
            "{invalid} /identity/client_id accepted /identity/issuers/0/client_id\n\
             {invalid} /identity/client_secret accepted /identity/issuers/0/client_secret\n\
             {invalid} /identity/issuer accepted /identity/issuers/0/issuer\n\
             {invalid} /server/listen accepted /server/listen_address /server/listen_port\n\
             not run\n"
        )
    );
}

/// The configuration `name` whose trusted authorities are the file at the path given with it.
fn trusting(name: &str) -> (PathBuf, PathBuf) {
    let authorities = file(&format!("{name}.pem"), "");
    let line = format!(
        "[server]\ntrusted_authorities = '{}'",
        authorities.display()
    );
    (changed(name, "[server]", &line), authorities)
}

#[test]
fn rel_3_3_the_trusted_authorities_are_checked_in_the_step_secrets() {
    let (path, authorities) = trusting("delivery-authorities");
    // One empty DER sequence: a block of the right form that is no certificate.
    let empty = "-----BEGIN CERTIFICATE-----\nMAA=\n-----END CERTIFICATE-----\n";
    let place = "/server/trusted_authorities";
    let cases = [
        (None, "CYX_ADM_SECRET_UNREADABLE"),
        (Some(MARK), "CYX_ADM_CONFIG_INVALID"),
        (Some(empty), "CYX_ADM_CONFIG_INVALID"),
    ];
    for (content, code) in cases {
        let files = || {
            let content = content.map(|text| (authorities.clone(), text.to_owned()));
            Files(content.into_iter().collect())
        };
        let refused = format!("ok configuration\nFAIL secrets {code} {place}\n");
        let (output, _) = run_on("check", &path, &[], &files());
        assert!(output.starts_with(&refused), "{output}");
        assert!(output.ends_with("skip storage.layout\nok identity.discovery\nfailed\n"));
        let (output, status) = run_on("serve", &path, &[], &files());
        assert_eq!(output, format!("{refused}not run\n"));
        assert_eq!(status, ExitStatus::CouldNotRun);
    }
    let certificate = secrets().read_variable("TLS_CERTIFICATE").unwrap();
    let files = Files(BTreeMap::from([(authorities, certificate)]));
    let (output, status) = run_on("check", &path, &[], &files);
    assert_eq!(status, ExitStatus::Passed, "{output}");
}

#[test]
fn rel_3_4_a_second_issuer_entry_is_refused_at_its_place() {
    let second = "[[identity.issuers]]\nid = \"partner\"\nissuer = \"https://partner.example\"\n\
                  client_id = \"ceyx\"\nclient_secret = { env = \"PARTNER\" }\n\n[keys]";
    let path = changed("delivery-second-issuer", "[keys]", second);
    let (output, _) = run_on("serve", &path, &[], &no_file());
    assert_eq!(
        output,
        "FAIL configuration CYX_ADM_CONFIG_INVALID /identity/issuers/1\nnot run\n"
    );
}

#[test]
fn rel_3_6_test_case_12_63_digits_as_a_signing_key_are_refused_at_its_item() {
    let digits = file("delivery-signing.key", "");
    let path = changed(
        "delivery-signing",
        "signing = { env = \"SIGNING_KEY\" }",
        &format!("signing = {{ file = '{}' }}", digits.display()),
    );
    let files = Files(BTreeMap::from([(digits, "9".repeat(63))]));
    let (output, _) = run_on("serve", &path, &[], &files);
    assert_eq!(
        output,
        "ok configuration\nFAIL secrets CYX_ADM_CONFIG_INVALID /keys/signing/0\nnot run\n"
    );
}
