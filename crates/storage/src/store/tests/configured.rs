//! The store a configuration names and its checks (ADM-2.3, STO-4.2, STO-4.3, STO-4.5,
//! STO-4.7, STO-4.10, STO-4.17, STO-4.19).

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, ManualClock, WallTime};
use ceyx_configuration::{Configuration, Registry, read};
use ceyx_contracts::error::Failure;
use ceyx_http_client::HttpClient;

use super::s3_neighbor::{Neighbor, START, Script, status};
use super::{TestFolder, code_and_wait, open, randomness};
use crate::store::{FolderUse, NamedStore, StoreOpening, named_store};

/// The key identifier of the tests.
const KEY_IDENTIFIER: &str = "AKIDCONFIGURED";

/// The secret key of the tests.
const SECRET_KEY: &str = "configured-secret";

/// The date of the store at [`START`].
const DATE: &str = "Thu, 10 Dec 2026 09:00:00 GMT";

/// The configuration of `text`, checked by the registry of 0.1.0.
fn configuration(text: &str) -> Configuration {
    read(text, &Registry::installation()).unwrap()
}

/// The configuration of a local folder at `path`.
fn folder_configuration(path: &Path) -> Configuration {
    configuration(&format!("[storage]\nfolder = '{}'\n", path.display()))
}

/// The configuration of object storage at `neighbor`, with `extra` lines.
fn object_configuration(neighbor: &Neighbor, extra: &str) -> Configuration {
    configuration(&format!(
        "[storage]\nendpoint = \"{}\"\nbucket = \"ceyx\"\n{extra}\n",
        neighbor.endpoint()
    ))
}

/// The line of credentials from the file at `path`.
fn file_credentials(path: &Path) -> String {
    format!("credentials = {{ file = '{}' }}", path.display())
}

/// The opening of `configuration` at [`START`].
fn opening(configuration: &Configuration) -> StoreOpening {
    let clock = ManualClock::new(WallTime::from_unix_nanoseconds(START));
    let clock: Arc<dyn Clock> = Arc::new(clock);
    let random = randomness();
    let http = Arc::new(HttpClient::new(Arc::clone(&clock)).unwrap());
    let named = named_store(configuration).unwrap();
    StoreOpening::new(named, clock, random, Some(http))
}

/// The scripts of a proof that passes, then of a clock check at [`DATE`].
fn passing_scripts() -> Vec<Script> {
    vec![
        status(200),
        status(412),
        Script::EchoFirstPut,
        status(404),
        Script::Answer(404, vec![("date", DATE)], Vec::new()),
    ]
}

/// No lookup value.
fn no_variable(_: &str) -> Option<String> {
    None
}

/// The text and the `Debug` of `failure`, which must hold none of `secrets`.
fn assert_holds_none(failure: &Failure, secrets: &[&str]) {
    let shown = format!("{failure} {failure:?}");
    for secret in secrets {
        assert!(!shown.contains(secret), "{shown} holds {secret}");
    }
}

#[test]
fn sto_4_10_a_configured_folder_is_named_by_its_path() {
    let folder = TestFolder::new(1_570);
    let named = named_store(&folder_configuration(folder.path())).unwrap();
    match named {
        NamedStore::Folder(path) => assert_eq!(path, folder.path()),
        NamedStore::ObjectStorage(_) => panic!("a folder was named"),
    }
}

#[test]
fn adm_2_3_a_configuration_naming_no_store_is_internal() {
    let registry = Registry::new(Vec::new(), Vec::new()).unwrap();
    let empty = read("", &registry).unwrap();
    let failure = named_store(&empty).err().unwrap();
    assert_eq!(failure.code_text(), "CYX_INTERNAL");
}

#[tokio::test]
async fn adm_2_3_sto_4_3_sto_4_10_a_folder_opens_for_a_command_without_a_lock() {
    let folder = TestFolder::new(1_571);
    let mut opening = opening(&folder_configuration(folder.path()));
    assert!(opening.open_folder(FolderUse::Command).unwrap().is_ok());
    assert!(opening.prove(&no_variable).await.is_ok());
    assert!(opening.check_clock().await.is_none());
    assert!(opening.store().is_some());
    let server = open(folder.path(), FolderUse::Server);
    drop(server);
}

#[tokio::test]
async fn sto_4_3_a_folder_opened_for_the_server_takes_the_lock() {
    let folder = TestFolder::new(1_572);
    let mut opening = opening(&folder_configuration(folder.path()));
    assert!(opening.open_folder(FolderUse::Server).unwrap().is_ok());
    let second = crate::store::LocalFolder::open(folder.path(), randomness(), FolderUse::Server);
    assert_eq!(
        code_and_wait(&second.err().unwrap()),
        ("CYX_STO_FOLDER_IN_USE", Some(60))
    );
}

#[tokio::test]
async fn adm_2_3_sto_4_10_a_folder_naming_a_file_is_unsupported() {
    let folder = TestFolder::new(1_573);
    let file = folder.path().join("file");
    std::fs::write(&file, b"x").unwrap();
    let mut opening = opening(&folder_configuration(&file));
    let failure = opening
        .open_folder(FolderUse::Command)
        .unwrap()
        .err()
        .unwrap();
    assert_eq!(
        code_and_wait(&failure),
        ("CYX_STO_FOLDER_UNSUPPORTED", Some(60))
    );
    assert!(opening.store().is_none());
}

#[tokio::test]
async fn adm_2_3_sto_4_2_sto_4_5_sto_4_7_object_storage_with_a_file_of_keys() {
    let folder = TestFolder::new(1_574);
    let keys = folder.path().join("keys");
    std::fs::write(&keys, format!("{KEY_IDENTIFIER}\n{SECRET_KEY}\n")).unwrap();
    let mut neighbor = Neighbor::start(passing_scripts()).await;
    let mut opening = opening(&object_configuration(&neighbor, &file_credentials(&keys)));
    assert!(opening.open_folder(FolderUse::Command).is_none());
    assert!(opening.prove(&no_variable).await.is_ok());
    assert!(opening.check_clock().await.unwrap().is_ok());
    assert!(opening.store().is_some());
    let first = neighbor.next_request().await;
    assert!(
        first
            .header("authorization")
            .is_some_and(|value| value.contains(KEY_IDENTIFIER))
    );
}

#[tokio::test]
async fn sto_4_7_sto_4_17_a_file_of_one_line_or_missing_is_unavailable() {
    let folder = TestFolder::new(1_575);
    let one_line = folder.path().join("one-line");
    std::fs::write(&one_line, format!("{KEY_IDENTIFIER}\n")).unwrap();
    let missing = folder.path().join("missing");
    for path in [one_line, missing] {
        let mut neighbor = Neighbor::start(passing_scripts()).await;
        let mut opening = opening(&object_configuration(&neighbor, &file_credentials(&path)));
        let failure = opening.prove(&no_variable).await.err().unwrap();
        assert_eq!(code_and_wait(&failure), ("CYX_STO_UNAVAILABLE", Some(5)));
        assert_holds_none(&failure, &[KEY_IDENTIFIER, &path.display().to_string()]);
        assert!(neighbor.received().is_empty());
        assert!(opening.store().is_none());
    }
}

#[tokio::test]
async fn sto_4_7_sto_4_17_environment_keys_without_an_identifier_are_unavailable() {
    let mut neighbor = Neighbor::start(passing_scripts()).await;
    let mut opening = opening(&object_configuration(&neighbor, ""));
    let lookup = |name: &str| (name == "AWS_SECRET_ACCESS_KEY").then(|| SECRET_KEY.to_owned());
    let failure = opening.prove(&lookup).await.err().unwrap();
    assert_eq!(code_and_wait(&failure), ("CYX_STO_UNAVAILABLE", Some(5)));
    assert_holds_none(&failure, &[SECRET_KEY]);
    assert!(neighbor.received().is_empty());
}

#[tokio::test]
async fn sto_4_7_sto_4_17_environment_keys_sign_the_proof() {
    let mut neighbor = Neighbor::start(passing_scripts()).await;
    let mut opening = opening(&object_configuration(
        &neighbor,
        "credentials = \"environment\"",
    ));
    let lookup = |name: &str| match name {
        "AWS_ACCESS_KEY_ID" => Some(KEY_IDENTIFIER.to_owned()),
        "AWS_SECRET_ACCESS_KEY" => Some(SECRET_KEY.to_owned()),
        _ => None,
    };
    assert!(opening.prove(&lookup).await.is_ok());
    let first = neighbor.next_request().await;
    assert!(
        first
            .header("authorization")
            .is_some_and(|value| value.contains(KEY_IDENTIFIER))
    );
}

#[tokio::test]
async fn sto_4_17_the_proof_is_under_the_prefix_with_path_addressing() {
    let folder = TestFolder::new(1_576);
    let keys = folder.path().join("keys");
    std::fs::write(&keys, format!("{KEY_IDENTIFIER}\n{SECRET_KEY}")).unwrap();
    let mut neighbor = Neighbor::start(passing_scripts()).await;
    let extra = format!(
        "prefix = \"team/ceyx\"\naddressing = \"path\"\n{}",
        file_credentials(&keys)
    );
    let mut opening = opening(&object_configuration(&neighbor, &extra));
    assert!(opening.prove(&no_variable).await.is_ok());
    let paths: Vec<String> = neighbor
        .received()
        .into_iter()
        .map(|request| request.path)
        .collect();
    assert_eq!(paths.len(), 4);
    assert!(
        paths
            .iter()
            .all(|path| path.starts_with("/ceyx/team/ceyx/proof/"))
    );
}

#[tokio::test]
async fn sto_4_19_sto_4_20_a_web_identity_without_its_role_is_unavailable_before_the_proof() {
    let mut neighbor = Neighbor::start(passing_scripts()).await;
    let mut opening = opening(&object_configuration(
        &neighbor,
        "credentials = \"web_identity\"",
    ));
    let lookup = |name: &str| {
        (name == "AWS_WEB_IDENTITY_TOKEN_FILE").then(|| "/run/token-of-the-test".to_owned())
    };
    let failure = opening.prove(&lookup).await.err().unwrap();
    assert_eq!(code_and_wait(&failure), ("CYX_STO_UNAVAILABLE", Some(5)));
    assert_holds_none(&failure, &["/run/token-of-the-test"]);
    assert!(neighbor.received().is_empty());
}

#[tokio::test]
async fn sto_4_19_sto_4_21_an_instance_role_at_a_refused_host_is_unavailable_before_the_proof() {
    let mut neighbor = Neighbor::start(passing_scripts()).await;
    let mut opening = opening(&object_configuration(
        &neighbor,
        "credentials = \"instance\"",
    ));
    let lookup = |name: &str| {
        (name == "AWS_CONTAINER_CREDENTIALS_FULL_URI")
            .then(|| "http://credentials.example.test/role".to_owned())
    };
    let failure = opening.prove(&lookup).await.err().unwrap();
    assert_eq!(code_and_wait(&failure), ("CYX_STO_UNAVAILABLE", Some(5)));
    assert_holds_none(&failure, &["credentials.example.test"]);
    assert!(neighbor.received().is_empty());
}

#[tokio::test]
async fn adm_2_3_object_storage_without_a_client_is_internal() {
    let neighbor = Neighbor::start(passing_scripts()).await;
    let clock: Arc<dyn Clock> = Arc::new(ManualClock::new(WallTime::from_unix_nanoseconds(START)));
    let named = named_store(&object_configuration(&neighbor, "")).unwrap();
    let mut opening = StoreOpening::new(named, clock, randomness(), None);
    let lookup = |name: &str| Some(format!("{name}-value"));
    let failure = opening.prove(&lookup).await.err().unwrap();
    assert_eq!(failure.code_text(), "CYX_INTERNAL");
}

#[tokio::test]
async fn adm_2_3_the_proof_of_a_folder_needs_the_folder_step() {
    let folder = TestFolder::new(1_577);
    let mut opening = opening(&folder_configuration(folder.path()));
    let failure = opening.prove(&no_variable).await.err().unwrap();
    assert_eq!(failure.code_text(), "CYX_INTERNAL");
}

#[test]
fn adm_7_9_the_credentials_of_a_local_folder_do_not_apply() {
    let folder = TestFolder::new(1_578);
    let mut opening = opening(&folder_configuration(folder.path()));
    assert!(opening.obtain_credentials(&no_variable).is_none());
    assert!(opening.store().is_none());
}

#[tokio::test]
async fn adm_7_9_sto_4_19_environment_credentials_without_a_key_are_unavailable() {
    let mut neighbor = Neighbor::start(passing_scripts()).await;
    let mut opening = opening(&object_configuration(
        &neighbor,
        "credentials = \"environment\"",
    ));
    let failure = opening
        .obtain_credentials(&no_variable)
        .unwrap()
        .await
        .err()
        .unwrap();
    assert_eq!(code_and_wait(&failure), ("CYX_STO_UNAVAILABLE", Some(5)));
    assert!(neighbor.received().is_empty());
    assert!(opening.store().is_none());
}

#[tokio::test]
async fn adm_7_9_sto_4_19_credentials_obtained_open_the_store_and_write_nothing() {
    let mut neighbor = Neighbor::start(passing_scripts()).await;
    let mut opening = opening(&object_configuration(
        &neighbor,
        "credentials = \"environment\"",
    ));
    let lookup = |name: &str| match name {
        "AWS_ACCESS_KEY_ID" => Some(KEY_IDENTIFIER.to_owned()),
        "AWS_SECRET_ACCESS_KEY" => Some(SECRET_KEY.to_owned()),
        _ => None,
    };
    assert!(opening.obtain_credentials(&lookup).unwrap().await.is_ok());
    assert!(neighbor.received().is_empty());
    assert!(opening.store().is_some());
}

/// The answers of a proof that passes until the clock, whose `date` is `date`.
fn proof_dated(date: &'static str) -> Vec<Script> {
    let mut scripts = passing_scripts();
    scripts.pop();
    scripts.push(Script::Answer(404, vec![("date", date)], Vec::new()));
    scripts
}

#[tokio::test]
async fn sto_4_2_a_running_server_proves_object_storage_again_once_it_is_open() {
    let folder = TestFolder::new(1_577);
    let keys = folder.path().join("keys");
    std::fs::write(&keys, format!("{KEY_IDENTIFIER}\n{SECRET_KEY}\n")).unwrap();
    let mut scripts = passing_scripts();
    scripts.pop();
    // The echo of the second proof is the body of the first: other bytes, against STO-4.1.
    scripts.extend(proof_dated("Thu, 10 Dec 2026 09:00:04 GMT"));
    let neighbor = Neighbor::start(scripts).await;
    let mut opening = opening(&object_configuration(&neighbor, &file_credentials(&keys)));
    assert!(opening.running_proof().is_none());
    assert!(opening.prove(&no_variable).await.is_ok());
    let proved = opening.running_proof().unwrap().prove().await;
    assert_eq!(proved.clock_offset, None);
    let code = proved.outcome.unwrap_err().code_text();
    assert_eq!(code, "CYX_STO_NOT_SUPPORTED");
}

#[tokio::test]
async fn sto_4_5_adm_6_6_the_proof_of_a_running_server_gives_the_difference_of_the_clocks() {
    let folder = TestFolder::new(1_578);
    let keys = folder.path().join("keys");
    std::fs::write(&keys, format!("{KEY_IDENTIFIER}\n{SECRET_KEY}\n")).unwrap();
    for (date, seconds, code) in [
        ("Thu, 10 Dec 2026 09:00:04 GMT", Some(4), None),
        (
            "Thu, 10 Dec 2026 09:00:06 GMT",
            Some(6),
            Some("CYX_STO_CLOCK_SKEW"),
        ),
        ("no date", None, Some("CYX_STO_NOT_SUPPORTED")),
    ] {
        let neighbor = Neighbor::start(proof_dated(date)).await;
        let mut opening = opening(&object_configuration(&neighbor, &file_credentials(&keys)));
        opening
            .obtain_credentials(&no_variable)
            .unwrap()
            .await
            .unwrap();
        let proved = opening.running_proof().unwrap().prove().await;
        assert_eq!(proved.clock_offset, seconds.map(Duration::from_secs));
        assert_eq!(
            proved.outcome.err().map(|failure| failure.code_text()),
            code
        );
    }
}

#[tokio::test]
async fn sto_4_2_sto_4_5_a_running_server_proves_its_folder_again_without_a_clock() {
    let folder = TestFolder::new(1_579);
    let mut opening = opening(&folder_configuration(folder.path()));
    opening.open_folder(FolderUse::Command).unwrap().unwrap();
    let proof = opening.running_proof().unwrap();
    for _ in 0..2 {
        let proved = proof.prove().await;
        assert_eq!((proved.outcome, proved.clock_offset), (Ok(()), None));
    }
}
