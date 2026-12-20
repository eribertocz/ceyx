//! The forms of the secrets of 0.2.0, read in the step `secrets` (CFG-2.14, CFG-3.24,
//! CFG-3.25, SGN-4.12) and where they come from (SGN-2.11, SGN-11.3).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::{file, read_0_2_0};
use crate::{ConfigurationRefusal, KeyPath, SecretSource, Secrets, read_secrets};

/// The identifier `rsaEncryption`.
pub(in crate::tests) const RSA: &[u8] = &[0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x01, 0x01, 0x01];
/// The identifier `id-ecPublicKey`.
pub(in crate::tests) const ELLIPTIC_CURVE: &[u8] = &[0x2A, 0x86, 0x48, 0xCE, 0x3D, 0x02, 0x01];
/// The identifier of the curve P-256.
pub(in crate::tests) const P256: &[u8] = &[0x2A, 0x86, 0x48, 0xCE, 0x3D, 0x03, 0x01, 0x07];
/// The identifier of the curve P-384.
pub(in crate::tests) const P384: &[u8] = &[0x2B, 0x81, 0x04, 0x00, 0x22];
/// The identifier `id-Ed25519`.
pub(in crate::tests) const ED25519: &[u8] = &[0x2B, 0x65, 0x70];
/// The key of SGN-4.12 test case 46: the bytes 0x20 to 0x3f.
pub(in crate::tests) const SESSION_KEY: &str =
    "202122232425262728292a2b2c2d2e2f303132333435363738393a3b3c3d3e3f";

/// A source of secrets held in memory.
#[derive(Default)]
pub(in crate::tests) struct MemorySource {
    /// The files, by path.
    pub(in crate::tests) files: BTreeMap<PathBuf, Vec<u8>>,
    /// The variables, by name.
    pub(in crate::tests) variables: BTreeMap<String, String>,
}

impl SecretSource for MemorySource {
    fn read_file(&self, path: &Path) -> Option<Vec<u8>> {
        self.files.get(path).cloned()
    }

    fn read_variable(&self, name: &str) -> Option<String> {
        self.variables.get(name).cloned()
    }
}

/// The DER element of `tag` and `content`.
pub(in crate::tests) fn der(tag: u8, content: &[u8]) -> Vec<u8> {
    let mut element = vec![tag];
    let length = content.len();
    if length < 0x80 {
        element.push(u8::try_from(length).unwrap());
    } else {
        let digits: Vec<u8> = length
            .to_be_bytes()
            .into_iter()
            .skip_while(|digit| *digit == 0)
            .collect();
        element.push(0x80 | u8::try_from(digits.len()).unwrap());
        element.extend(digits);
    }
    element.extend_from_slice(content);
    element
}

/// The PKCS #8 document of the algorithm `algorithm` and the private key `private_key`.
pub(in crate::tests) fn pkcs8(algorithm: &[u8], private_key: &[u8]) -> Vec<u8> {
    let content = [
        der(0x02, &[0]),
        der(0x30, algorithm),
        der(0x04, private_key),
    ]
    .concat();
    der(0x30, &content)
}

/// An invented RSA key whose modulus has `bits` bits.
pub(in crate::tests) fn rsa_key(bits: usize) -> Vec<u8> {
    let mut modulus = vec![0x00, 0x80];
    modulus.extend(vec![0x01; bits / 8 - 1]);
    let key = [der(0x02, &[0]), der(0x02, &modulus), der(0x02, &[1, 0, 1])].concat();
    pkcs8(&[der(0x06, RSA), der(0x05, &[])].concat(), &der(0x30, &key))
}

/// An invented ECDSA key on the curve `curve`, of `length` bytes.
pub(in crate::tests) fn elliptic_curve_key(curve: &[u8], length: usize) -> Vec<u8> {
    let key = [der(0x02, &[1]), der(0x04, &vec![0x11; length])].concat();
    pkcs8(
        &[der(0x06, ELLIPTIC_CURVE), der(0x06, curve)].concat(),
        &der(0x30, &key),
    )
}

/// An invented Ed25519 key.
fn ed25519_key() -> Vec<u8> {
    pkcs8(&der(0x06, ED25519), &der(0x04, &[0x22; 32]))
}

/// An invented certificate: one `SEQUENCE` of `length` bytes of content.
fn certificate(length: usize) -> Vec<u8> {
    der(0x30, &vec![0x33; length])
}

/// The base64 of `bytes`, with padding.
fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut text = String::new();
    for group in bytes.chunks(3) {
        let mut bits = [0_u8; 3];
        bits[..group.len()].copy_from_slice(group);
        let number = u32::from_be_bytes([0, bits[0], bits[1], bits[2]]);
        for index in 0..4 {
            if index <= group.len() {
                let sextet = (number >> (18 - 6 * index)) & 0x3F;
                text.push(char::from(ALPHABET[usize::try_from(sextet).unwrap()]));
            } else {
                text.push('=');
            }
        }
    }
    text
}

/// The PEM block of `label` holding `bytes`, in lines of 64 characters.
pub(in crate::tests) fn pem(label: &str, bytes: &[u8]) -> String {
    let encoded = base64(bytes);
    let lines: Vec<&str> = encoded
        .as_bytes()
        .chunks(64)
        .map(|line| std::str::from_utf8(line).unwrap())
        .collect();
    format!(
        "-----BEGIN {label}-----\n{}\n-----END {label}-----\n",
        lines.join("\n")
    )
}

/// A valid certificate file of one certificate.
pub(in crate::tests) fn certificate_file() -> String {
    pem("CERTIFICATE", &certificate(300))
}

/// The secrets of the minimal file with `changes`, read from the files `files` and the
/// variables of a valid client secret and session key.
fn secrets(
    changes: &[(&'static str, &str)],
    files: &[(&str, Vec<u8>)],
) -> Result<Secrets, ConfigurationRefusal> {
    let configuration = read_0_2_0(&file(changes)).unwrap();
    let mut source = MemorySource::default();
    source.files.insert(
        PathBuf::from("/run/ceyx/certificate.pem"),
        certificate_file().into_bytes(),
    );
    source.files.insert(
        PathBuf::from("/run/ceyx/key.pem"),
        pem("PRIVATE KEY", &ed25519_key()).into_bytes(),
    );
    for (path, bytes) in files {
        source.files.insert(PathBuf::from(path), bytes.clone());
    }
    source
        .variables
        .insert("CEYX_CLIENT_SECRET".to_owned(), "secret".to_owned());
    source
        .variables
        .insert("CEYX_SESSION_KEY".to_owned(), format!("{SESSION_KEY}\n"));
    read_secrets(&configuration, &source)
}

/// The findings of reading the secrets, as (code, place); every one has `accepted` empty.
fn secret_findings(
    changes: &[(&'static str, &str)],
    files: &[(&str, Vec<u8>)],
) -> Vec<(String, String)> {
    secrets(changes, files).map_or_else(
        |refusal| {
            refusal
                .findings()
                .iter()
                .map(|finding| {
                    assert!(finding.accepted().is_empty());
                    (
                        finding.code().as_str().to_owned(),
                        finding.place().to_owned(),
                    )
                })
                .collect()
        },
        |_| Vec::new(),
    )
}

/// The places of the findings when the file `path` holds `bytes`.
fn places_with(path: &str, bytes: Vec<u8>) -> Vec<String> {
    secret_findings(&[], &[(path, bytes)])
        .into_iter()
        .map(|(code, place)| {
            assert_eq!(code, "CYX_ADM_CONFIG_INVALID");
            place
        })
        .collect()
}

/// The places of the findings when the TLS key file holds the PEM of `key`.
fn tls_key_places(key: &[u8]) -> Vec<String> {
    places_with("/run/ceyx/key.pem", pem("PRIVATE KEY", key).into_bytes())
}

/// The places of the findings when the client key file holds the PEM of `key`.
fn client_key_places(key: &[u8]) -> Vec<String> {
    let changes = [
        ("identity", "-client_secret"),
        (
            "identity",
            "client_key = { file = \"/run/ceyx/client.pem\" }",
        ),
    ];
    let files = [("/run/ceyx/client.pem", pem("PRIVATE KEY", key).into_bytes())];
    secret_findings(&changes, &files)
        .into_iter()
        .map(|(_, place)| place)
        .collect()
}

#[test]
fn cfg_2_11_sgn_11_3_sgn_2_11_the_secrets_are_read_from_files_and_variables() {
    let secrets = secrets(&[], &[]).unwrap();
    let key = |text: &str| KeyPath::parse(text).unwrap();
    assert!(secrets.get(&key("server.tls_certificate")).is_some());
    assert!(secrets.get(&key("server.tls_key")).is_some());
    assert_eq!(
        secrets
            .get(&key("identity.client_secret"))
            .unwrap()
            .expose(),
        b"secret"
    );
    let sessions = secrets.list(&key("keys.sessions")).unwrap();
    assert_eq!(sessions.len(), 1);
    assert_eq!(sessions[0].expose(), SESSION_KEY.as_bytes());
    assert_eq!(format!("{:?}", sessions[0]), "SecretValue(..)");
}

#[test]
fn cfg_3_24_an_unreadable_session_key_is_unreadable_at_its_item() {
    let changes = [(
        "keys",
        "sessions = [{ env = \"CEYX_SESSION_KEY\" }, { env = \"NONE\" }]",
    )];
    assert_eq!(
        secret_findings(&changes, &[]),
        [(
            "CYX_ADM_SECRET_UNREADABLE".to_owned(),
            "/keys/sessions/1".to_owned()
        )]
    );
}

#[test]
fn cfg_3_24_sgn_4_12_test_case_47_each_session_key_is_64_lowercase_digits_once() {
    let sessions = |values: &[String]| {
        let items: Vec<String> = (0..values.len())
            .map(|index| format!("{{ file = \"/run/ceyx/session-{index}\" }}"))
            .collect();
        let files: Vec<(String, Vec<u8>)> = values
            .iter()
            .enumerate()
            .map(|(index, value)| {
                (
                    format!("/run/ceyx/session-{index}"),
                    value.clone().into_bytes(),
                )
            })
            .collect();
        let line = format!("sessions = [{}]", items.join(", "));
        let files: Vec<(&str, Vec<u8>)> = files
            .iter()
            .map(|(path, bytes)| (path.as_str(), bytes.clone()))
            .collect();
        let findings = secret_findings(&[("keys", line.as_str())], &files);
        assert!(
            findings
                .iter()
                .all(|(_, place)| !place.contains(SESSION_KEY))
        );
        findings
            .into_iter()
            .map(|(_, place)| place)
            .collect::<Vec<_>>()
    };
    let key = SESSION_KEY.to_owned();
    for wrong in [key.to_uppercase(), key[..63].to_owned(), format!("{key} ")] {
        assert_eq!(sessions(&[wrong]), ["/keys/sessions/0"]);
    }
    assert_eq!(sessions(&[key.clone(), key.clone()]), ["/keys/sessions/1"]);
    let other = "404142434445464748494a4b4c4d4e4f505152535455565758595a5b5c5d5e5f".to_owned();
    assert!(sessions(&[other, key]).is_empty());
}

#[test]
fn cfg_2_14_test_case_9g_the_tls_key_is_one_pkcs8_block_of_an_accepted_type() {
    let two = format!(
        "{}{}",
        pem("PRIVATE KEY", &ed25519_key()),
        pem("PRIVATE KEY", &ed25519_key())
    );
    assert_eq!(
        places_with("/run/ceyx/key.pem", two.into_bytes()),
        ["/server/tls_key"]
    );
    assert_eq!(tls_key_places(&rsa_key(1_024)), ["/server/tls_key"]);
    for accepted in [
        rsa_key(2_048),
        rsa_key(8_192),
        elliptic_curve_key(P256, 32),
        elliptic_curve_key(P384, 48),
        ed25519_key(),
    ] {
        assert!(tls_key_places(&accepted).is_empty());
    }
    for refused in [
        rsa_key(8_200),
        elliptic_curve_key(P256, 48),
        certificate(40),
    ] {
        assert_eq!(tls_key_places(&refused), ["/server/tls_key"]);
    }
    let other_label = pem("RSA PRIVATE KEY", &rsa_key(2_048));
    assert_eq!(
        places_with("/run/ceyx/key.pem", other_label.into_bytes()),
        ["/server/tls_key"]
    );
}

#[test]
fn cfg_2_14_a_tls_key_of_more_than_64_kib_or_not_pem_is_refused() {
    let mut large = format!("{}\n", "x".repeat(64 * 1_024));
    large.push_str(&pem("PRIVATE KEY", &ed25519_key()));
    assert_eq!(
        places_with("/run/ceyx/key.pem", large.into_bytes()),
        ["/server/tls_key"]
    );
    let explained = format!("An invented key\n{}", pem("PRIVATE KEY", &ed25519_key()));
    assert!(places_with("/run/ceyx/key.pem", explained.into_bytes()).is_empty());
    for broken in [
        "-----BEGIN PRIVATE KEY-----\nMC4CAQAwBQYDK2VwBCIEI\n-----END PRIVATE KEY-----\n"
            .to_owned(),
        "-----BEGIN PRIVATE KEY-----\n".to_owned(),
        pem("PRIVATE KEY", &ed25519_key()).replace("END PRIVATE", "END PUBLIC"),
        String::new(),
    ] {
        assert_eq!(
            places_with("/run/ceyx/key.pem", broken.into_bytes()),
            ["/server/tls_key"]
        );
    }
}

#[test]
fn cfg_2_14_test_case_9h_the_certificate_is_1_to_10_blocks_of_at_most_64_kib() {
    let path = "/run/ceyx/certificate.pem";
    let chain = |count: usize, length: usize| {
        (0..count)
            .map(|_| pem("CERTIFICATE", &certificate(length)))
            .collect::<String>()
            .into_bytes()
    };
    assert_eq!(
        places_with(path, chain(11, 300)),
        ["/server/tls_certificate"]
    );
    assert_eq!(
        places_with(path, chain(10, 6_000)),
        ["/server/tls_certificate"]
    );
    assert!(places_with(path, chain(10, 300)).is_empty());
    let with_text =
        format!("subject=CN=ceyx.example.com\r\n{}", certificate_file()).replace('\n', "\r\n");
    assert!(places_with(path, with_text.into_bytes()).is_empty());
    let with_key = format!(
        "{}{}",
        certificate_file(),
        pem("PRIVATE KEY", &ed25519_key())
    );
    assert_eq!(
        places_with(path, with_key.into_bytes()),
        ["/server/tls_certificate"]
    );
    assert_eq!(
        places_with(path, b"no block".to_vec()),
        ["/server/tls_certificate"]
    );
}

#[test]
fn cfg_3_25_test_case_9j_the_client_key_is_rsa_p256_or_ed25519() {
    assert_eq!(
        client_key_places(&elliptic_curve_key(P384, 48)),
        ["/identity/client_key"]
    );
    for accepted in [rsa_key(4_096), elliptic_curve_key(P256, 32), ed25519_key()] {
        assert!(client_key_places(&accepted).is_empty());
    }
    assert_eq!(client_key_places(&rsa_key(1_024)), ["/identity/client_key"]);
}
