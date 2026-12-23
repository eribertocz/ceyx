//! What the step `secrets` reads in 0.4.0: the proof of each issuer entry (REL-3.4), the keys
//! made by an installer (REL-3.6) and the trusted authorities (REL-3.3).

use std::path::PathBuf;

use super::super::installation::absolute_path;
use super::{ENTRY, file, key, read_0_4_0};
use crate::tests::version_0_2_0::secrets::{
    ED25519, MemorySource, P384, SESSION_KEY, certificate_file, der, elliptic_curve_key, pem, pkcs8,
};
use crate::{
    ClientProofSecret, ConfigurationRefusal, Secrets, read_secrets, read_trusted_authorities,
};

/// The private key of the test vector 1 of RFC 8032, section 7.1, in hexadecimal.
const RFC_8032_KEY: &str = "9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60";

/// A text no output, log or finding may hold.
const MARK: &str = "MARKED-PRIVATE-KEY";

/// The path of the trusted authorities.
fn authorities() -> String {
    absolute_path("etc/ceyx/authorities.pem")
}

/// The change that names the trusted authorities.
fn trusting() -> (&'static str, String) {
    (
        "server",
        format!("trusted_authorities = '{}'", authorities()),
    )
}

/// The files of the minimal file, with `files` in their place or besides.
fn source(files: &[(&str, &[u8])]) -> MemorySource {
    let mut source = MemorySource::default();
    let tls_key = pem("PRIVATE KEY", &elliptic_curve_key(P384, 48));
    let certificate_path = absolute_path("run/ceyx/certificate.pem");
    let key_path = absolute_path("run/ceyx/key.pem");
    let certificate = certificate_file();
    let written: [(&str, &[u8]); 5] = [
        (&certificate_path, certificate.as_bytes()),
        (&key_path, tls_key.as_bytes()),
        ("/run/ceyx/client.secret", b"an invented secret\n"),
        ("/run/ceyx/sessions.key", SESSION_KEY.as_bytes()),
        ("/run/ceyx/signing.key", RFC_8032_KEY.as_bytes()),
    ];
    for (path, bytes) in written.iter().chain(files) {
        source.files.insert(PathBuf::from(*path), bytes.to_vec());
    }
    source
}

/// The secrets of the minimal file with `changes`, read from the files of [`source`].
fn secrets(
    changes: &[(&'static str, &str)],
    files: &[(&str, &[u8])],
) -> Result<Secrets, ConfigurationRefusal> {
    read_secrets(&read_0_4_0(&file(changes)).unwrap(), &source(files))
}

/// The findings of `refused`, as (code, place); every one has `accepted` empty.
fn findings<T>(refused: Result<T, ConfigurationRefusal>) -> Vec<(String, String)> {
    let Err(refusal) = refused else {
        return Vec::new();
    };
    refusal
        .findings()
        .iter()
        .map(|finding| {
            assert!(finding.accepted().is_empty());
            let code = finding.code().as_str().to_owned();
            (code, finding.place().to_owned())
        })
        .collect()
}

/// One finding `code` at `place`.
fn one(code: &str, place: &str) -> Vec<(String, String)> {
    vec![(code.to_owned(), place.to_owned())]
}

#[test]
fn rel_2_4_the_secrets_of_the_minimal_file_are_read() {
    let secrets = secrets(&[], &[]).unwrap();
    let signing = secrets.list(&key("keys.signing")).unwrap();
    assert_eq!(signing.len(), 1);
    assert_eq!(signing[0].expose(), RFC_8032_KEY.as_bytes());
    assert_eq!(secrets.list(&key("keys.sessions")).unwrap().len(), 1);
    assert_eq!(secrets.trusted_authorities().certificates().count(), 0);
}

#[test]
fn rel_3_4_the_proof_of_an_entry_is_its_secret_or_its_key() {
    let read = secrets(&[], &[]).unwrap();
    let Some(ClientProofSecret::Secret(secret)) = read.client_proof(0) else {
        panic!("a client secret");
    };
    assert_eq!(secret.expose(), b"an invented secret");
    assert!(read.client_proof(1).is_none());
    let line = format!(
        "issuers = [{{ {} }}]",
        ENTRY.replace("client_secret", "client_key")
    );
    let client_key = pem(
        "PRIVATE KEY",
        &pkcs8(&der(0x06, ED25519), &der(0x04, &[7; 32])),
    );
    let changes = [("identity", line.as_str())];
    let path = "/run/ceyx/client.secret";
    let read = secrets(&changes, &[(path, client_key.as_bytes())]).unwrap();
    assert!(matches!(
        read.client_proof(0),
        Some(ClientProofSecret::Key(_))
    ));
    assert_eq!(
        findings(secrets(&changes, &[(path, MARK.as_bytes())])),
        one("CYX_ADM_CONFIG_INVALID", "/identity/issuers/0/client_key")
    );
}

#[test]
fn rel_3_4_a_secret_of_an_entry_that_cannot_be_read_is_told_at_its_key() {
    let line = format!(
        "issuers = [{{ {} }}]",
        ENTRY.replace("client.secret", "absent")
    );
    assert_eq!(
        findings(secrets(&[("identity", &line)], &[])),
        one(
            "CYX_ADM_SECRET_UNREADABLE",
            "/identity/issuers/0/client_secret"
        )
    );
}

#[test]
fn rel_3_6_test_case_12_a_signing_key_is_64_hexadecimal_digits_or_a_block() {
    let path = "/run/ceyx/signing.key";
    let with_line_end = format!("{RFC_8032_KEY}\n");
    assert!(findings(secrets(&[], &[(path, with_line_end.as_bytes())])).is_empty());
    let upper = RFC_8032_KEY.to_uppercase();
    let longer = format!("{RFC_8032_KEY}0");
    let not_a_digit = RFC_8032_KEY.replace('9', "g");
    for refused in [&RFC_8032_KEY[..63], &upper, &longer, &not_a_digit, ""] {
        assert_eq!(
            findings(secrets(&[], &[(path, refused.as_bytes())])),
            one("CYX_ADM_CONFIG_INVALID", "/keys/signing/0"),
        );
    }
}

#[test]
fn rel_3_6_the_digits_and_the_block_of_one_key_are_one_key() {
    let line = "signing = [{ file = \"/run/ceyx/signing.key\" }, { file = \"/run/block\" }]";
    let bytes: Vec<u8> = (0..32)
        .map(|index| u8::from_str_radix(&RFC_8032_KEY[index * 2..index * 2 + 2], 16).unwrap())
        .collect();
    let block = pem(
        "PRIVATE KEY",
        &pkcs8(&der(0x06, ED25519), &der(0x04, &bytes)),
    );
    assert_eq!(
        findings(secrets(
            &[("keys", line)],
            &[("/run/block", block.as_bytes())]
        )),
        one("CYX_ADM_CONFIG_INVALID", "/keys/signing/1")
    );
}

/// The findings of the trusted authorities whose file holds `bytes`.
fn of_authorities(bytes: &[u8]) -> Vec<(String, String)> {
    let (table, line) = trusting();
    let files = [(authorities(), bytes)];
    let files = files
        .each_ref()
        .map(|(path, bytes)| (path.as_str(), *bytes));
    findings(secrets(&[(table, &line)], &files))
}

#[test]
fn rel_3_3_the_trusted_authorities_are_1_to_200_certificates_of_at_most_1_mib() {
    let certificate = certificate_file();
    let refused = one("CYX_ADM_CONFIG_INVALID", "/server/trusted_authorities");
    assert!(of_authorities(certificate.repeat(200).as_bytes()).is_empty());
    assert_eq!(of_authorities(certificate.repeat(201).as_bytes()), refused);
    let explained = |length: usize| format!("{}\n{certificate}", "x".repeat(length));
    let most = 1_024 * 1_024 - certificate.len();
    // The final line end of the file is not of its value (CFG-1.4).
    assert!(of_authorities(explained(most).as_bytes()).is_empty());
    assert_eq!(of_authorities(explained(most + 1).as_bytes()), refused);
    let key = pem("PRIVATE KEY", &elliptic_curve_key(P384, 48));
    for wrong in [String::new(), MARK.to_owned(), certificate + &key] {
        assert_eq!(of_authorities(wrong.as_bytes()), refused);
    }
}

#[test]
fn rel_3_3_the_authorities_that_cannot_be_read_are_told_at_their_key() {
    let (table, line) = trusting();
    assert_eq!(
        findings(secrets(&[(table, &line)], &[])),
        one("CYX_ADM_SECRET_UNREADABLE", "/server/trusted_authorities")
    );
}

#[test]
fn rel_3_3_the_authorities_are_read_though_another_secret_fails() {
    let (table, line) = trusting();
    let changes = [(table, line.as_str())];
    let configuration = read_0_4_0(&file(&changes)).unwrap();
    let path = authorities();
    let certificates = certificate_file().repeat(2);
    let source = source(&[
        (&path, certificates.as_bytes()),
        ("/run/ceyx/signing.key", b""),
    ]);
    assert!(read_secrets(&configuration, &source).is_err());
    let read = read_trusted_authorities(&configuration, &source).unwrap();
    assert_eq!(read.certificates().count(), 2);
    assert!(read.certificates().all(|der| der.first() == Some(&0x30)));
    assert_eq!(format!("{read:?}"), "TrustedAuthorities(2)");
}

#[test]
fn rel_3_2_a_private_key_that_fails_its_form_is_in_no_finding() {
    let path = absolute_path("run/ceyx/key.pem");
    let marked = format!("-----BEGIN PRIVATE KEY-----\n{MARK}\n-----END PRIVATE KEY-----\n");
    let refusal = secrets(&[], &[(&path, marked.as_bytes())]).unwrap_err();
    assert_eq!(refusal.findings()[0].place(), "/server/tls_key");
    assert!(!format!("{refusal:?}").contains(MARK));
}

#[test]
fn rel_3_4_no_secret_of_an_entry_is_printed() {
    let printed = format!("{:?}", secrets(&[], &[]).unwrap());
    assert!(printed.contains("SecretValue(..)"));
    assert!(!printed.contains("invented"));
    assert!(!printed.contains(RFC_8032_KEY));
}
