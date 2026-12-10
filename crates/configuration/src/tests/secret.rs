//! Secrets (CFG-1.4, ADM-2.1).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::{key, only_finding, read, registry};
use crate::{SecretSource, read_secrets};

/// A source of secrets held in memory.
#[derive(Default)]
struct MemorySource {
    /// The files, by path.
    files: BTreeMap<PathBuf, Vec<u8>>,
    /// The variables, by name.
    variables: BTreeMap<String, String>,
}

impl SecretSource for MemorySource {
    fn read_file(&self, path: &Path) -> Option<Vec<u8>> {
        self.files.get(path).cloned()
    }

    fn read_variable(&self, name: &str) -> Option<String> {
        self.variables.get(name).cloned()
    }
}

#[test]
fn cfg_1_4_cfg_1_2_a_secret_written_as_a_value_is_refused_without_its_value() {
    let finding = only_finding("identity.client_secret = \"abc\"\n");
    assert_eq!(finding.place(), "/identity/client_secret");
    assert_eq!(finding.accepted(), ["env", "file"]);
    assert!(!format!("{finding:?}").contains("abc"));
    assert!(!finding.place().contains("abc"));
    assert!(
        finding
            .accepted()
            .iter()
            .all(|accepted| !accepted.contains("abc"))
    );
    assert!(!format!("{:?}", only_finding("identity.client_secret = 7\n")).contains('7'));
}

#[test]
fn cfg_1_4_a_secret_reference_has_exactly_one_valid_key() {
    for written in [
        "{ file = \"/s\", env = \"S\" }",
        "{ env = \"lower\" }",
        "{ file = \"\" }",
        "{ value = \"S\" }",
        "{}",
        "{ env = 1 }",
        "{ env = \"1A\" }",
    ] {
        let finding = only_finding(&format!("identity.client_secret = {written}\n"));
        assert_eq!(finding.place(), "/identity/client_secret", "{written}");
        assert_eq!(finding.accepted(), ["env", "file"], "{written}");
    }
    assert!(read("identity.client_secret = { env = \"_A1\" }\n", &registry()).is_ok());
}

#[test]
fn cfg_1_4_adm_2_1_a_secret_is_read_from_its_variable() {
    let configuration = read(
        "identity.client_secret = { env = \"CLIENT_SECRET\" }\n",
        &registry(),
    )
    .unwrap();
    let mut source = MemorySource::default();
    source
        .variables
        .insert("CLIENT_SECRET".to_owned(), "s3cret\n".to_owned());
    let secrets = read_secrets(&configuration, &source).unwrap();
    assert_eq!(
        secrets
            .get(&key("identity.client_secret"))
            .unwrap()
            .expose(),
        b"s3cret"
    );

    let refusal = read_secrets(&configuration, &MemorySource::default()).unwrap_err();
    assert_eq!(refusal.findings().len(), 1);
    let finding = &refusal.findings()[0];
    assert_eq!(finding.code().as_str(), "CYX_ADM_SECRET_UNREADABLE");
    assert_eq!(finding.place(), "/identity/client_secret");
    assert!(finding.accepted().is_empty());
}

#[test]
fn cfg_1_4_one_final_line_end_is_removed() {
    let configuration = read(
        "identity.client_secret = { file = \"/run/secret\" }\n",
        &registry(),
    )
    .unwrap();
    let mut source = MemorySource::default();
    source
        .files
        .insert(PathBuf::from("/run/secret"), b"a\r\n\n".to_vec());
    let secrets = read_secrets(&configuration, &source).unwrap();
    assert_eq!(
        secrets
            .get(&key("identity.client_secret"))
            .unwrap()
            .expose(),
        b"a\r\n"
    );
    source
        .files
        .insert(PathBuf::from("/run/secret"), b"a\r\n".to_vec());
    let secrets = read_secrets(&configuration, &source).unwrap();
    assert_eq!(
        secrets
            .get(&key("identity.client_secret"))
            .unwrap()
            .expose(),
        b"a"
    );
    let refusal = read_secrets(&configuration, &MemorySource::default()).unwrap_err();
    assert_eq!(
        refusal.findings()[0].code().as_str(),
        "CYX_ADM_SECRET_UNREADABLE"
    );
}

#[test]
fn cfg_1_4_a_secret_value_never_prints_its_bytes() {
    let configuration = read("identity.client_secret = { env = \"S\" }\n", &registry()).unwrap();
    let mut source = MemorySource::default();
    source.variables.insert("S".to_owned(), "s3cret".to_owned());
    let secrets = read_secrets(&configuration, &source).unwrap();
    let value = secrets.get(&key("identity.client_secret")).unwrap();
    assert_eq!(format!("{value:?}"), "SecretValue(..)");
    assert!(!format!("{secrets:?}").contains("s3cret"));
}

#[test]
fn cfg_1_4_no_reference_reads_no_secret() {
    let configuration = read("", &registry()).unwrap();
    let secrets = read_secrets(&configuration, &MemorySource::default()).unwrap();
    assert!(secrets.get(&key("identity.client_secret")).is_none());
}
