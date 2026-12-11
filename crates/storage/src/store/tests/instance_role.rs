//! The source `instance` (STO-4.21).

use super::credentials_rig::{
    IN_ONE_HOUR, credentials_rig, instance_role, role_answer, signed_key, token_folder,
};
use super::s3_neighbor::{Neighbor, found, status, yield_a_few_times};
use super::{code_and_wait, name};
use crate::store::role_address::is_allowed_container_address;
use crate::store::{CredentialSource, InstanceRole, ObjectStore};

/// Starts a store whose role endpoint is `endpoint` with the variables `pairs`, then reads one
/// object; gives the key identifier the read was signed with.
async fn key_after_start(endpoint: &Neighbor, pairs: Vec<(&'static str, String)>) -> String {
    let mut store = Neighbor::start(vec![found(&[1])]).await;
    let rig = credentials_rig(&store, instance_role(endpoint, pairs));
    rig.store.obtain_first_credentials().await.unwrap();
    rig.store.read(&name("a"), 16).await.unwrap();
    signed_key(&store.next_request().await)
}

#[tokio::test]
async fn sto_4_21_the_relative_address_is_used_before_the_full_one() {
    let mut endpoint = Neighbor::start(vec![found(&role_answer("AKIDROLE", IN_ONE_HOUR))]).await;
    let pairs = vec![
        (
            "AWS_CONTAINER_CREDENTIALS_RELATIVE_URI",
            "/v2/credentials/relative".to_owned(),
        ),
        (
            "AWS_CONTAINER_CREDENTIALS_FULL_URI",
            format!("{}/full", endpoint.endpoint()),
        ),
    ];
    assert_eq!(key_after_start(&endpoint, pairs).await, "AKIDROLE");
    let request = endpoint.next_request().await;
    assert_eq!(
        (request.method.as_str(), request.path.as_str()),
        ("GET", "/v2/credentials/relative")
    );
}

#[tokio::test]
async fn sto_4_21_a_full_address_on_another_host_fails_without_a_call() {
    let pairs = vec![(
        "AWS_CONTAINER_CREDENTIALS_FULL_URI",
        "http://192.0.2.1/creds".to_owned(),
    )];
    let source = InstanceRole::from_environment(&super::credentials_rig::variables(pairs));
    let store = Neighbor::start(Vec::new()).await;
    let rig = credentials_rig(&store, CredentialSource::InstanceRole(source));
    let failure = rig.store.obtain_first_credentials().await.err().unwrap();
    assert_eq!(code_and_wait(&failure), ("CYX_STO_UNAVAILABLE", Some(5)));
    for refused in [
        "http://192.0.2.1/creds",
        "http://user@127.0.0.1/",
        "creds",
        "ftp://127.0.0.1/",
    ] {
        assert!(!is_allowed_container_address(refused), "{refused}");
    }
    for allowed in [
        "http://127.0.0.1:8080/creds",
        "http://127.1.2.3/",
        "http://localhost/",
        "http://[::1]:80/",
        "http://169.254.170.2/v2",
        "http://169.254.170.23/v1/credentials",
        "http://[fd00:ec2::23]/v1/credentials",
    ] {
        assert!(is_allowed_container_address(allowed), "{allowed}");
    }
}

#[tokio::test]
async fn sto_4_21_the_authorization_comes_from_the_file_then_the_variable() {
    let (_folder, path) = token_folder(120, "from-file\n");
    let answers = vec![found(&role_answer("AKIDROLE", IN_ONE_HOUR)); 3];
    let mut endpoint = Neighbor::start(answers).await;
    let full = (
        "AWS_CONTAINER_CREDENTIALS_FULL_URI",
        format!("{}/creds", endpoint.endpoint()),
    );
    let variable = (
        "AWS_CONTAINER_AUTHORIZATION_TOKEN",
        "from-variable".to_owned(),
    );
    let file = (
        "AWS_CONTAINER_AUTHORIZATION_TOKEN_FILE",
        path.display().to_string(),
    );
    key_after_start(&endpoint, vec![full.clone(), file, variable.clone()]).await;
    key_after_start(&endpoint, vec![full.clone(), variable]).await;
    key_after_start(&endpoint, vec![full]).await;
    let headers: Vec<Option<String>> = endpoint
        .received()
        .iter()
        .map(|request| request.header("authorization").map(str::to_owned))
        .collect();
    assert_eq!(
        headers,
        [
            Some("from-file".to_owned()),
            Some("from-variable".to_owned()),
            None
        ]
    );
}

#[tokio::test]
async fn sto_4_21_the_three_calls_of_the_instance_metadata_service() {
    let answers = vec![
        found(b"metadata-token"),
        found(b"reader\r\nother\n"),
        found(&role_answer("AKIDINSTANCE", IN_ONE_HOUR)),
    ];
    let mut endpoint = Neighbor::start(answers).await;
    assert_eq!(key_after_start(&endpoint, Vec::new()).await, "AKIDINSTANCE");
    let requests = endpoint.received();
    let calls: Vec<(&str, &str)> = requests
        .iter()
        .map(|request| (request.method.as_str(), request.path.as_str()))
        .collect();
    assert_eq!(
        calls,
        [
            ("PUT", "/latest/api/token"),
            ("GET", "/latest/meta-data/iam/security-credentials/"),
            ("GET", "/latest/meta-data/iam/security-credentials/reader"),
        ]
    );
    assert_eq!(
        requests[0].header("x-aws-ec2-metadata-token-ttl-seconds"),
        Some("21600")
    );
    assert_eq!(requests[0].header("x-aws-ec2-metadata-token"), None);
    for request in &requests[1..] {
        assert_eq!(
            request.header("x-aws-ec2-metadata-token"),
            Some("metadata-token")
        );
    }
}

#[tokio::test]
async fn sto_4_21_a_refused_token_put_ends_the_attempt_without_a_get() {
    let mut endpoint = Neighbor::start(vec![status(403), found(b"reader")]).await;
    let store = Neighbor::start(Vec::new()).await;
    let rig = credentials_rig(&store, instance_role(&endpoint, Vec::new()));
    let failure = rig.store.obtain_first_credentials().await.err().unwrap();
    assert_eq!(code_and_wait(&failure), ("CYX_STO_UNAVAILABLE", Some(5)));
    yield_a_few_times().await;
    let methods: Vec<String> = endpoint
        .received()
        .into_iter()
        .map(|request| request.method)
        .collect();
    assert_eq!(methods, ["PUT"]);
}
