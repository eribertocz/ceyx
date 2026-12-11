//! What the tests of temporary credentials share (STO-4.19 to STO-4.21): the answers of the
//! token service and of the role endpoint, the variables, and a store with its source.

use std::path::PathBuf;

use super::TestFolder;
use super::s3_neighbor::{Neighbor, Recorded, Rig, START, rig_with_source};
use crate::store::{CredentialSource, InstanceRole, TokenServiceAddress, WebIdentity};

/// The expiry one hour after [`START`].
pub(super) const IN_ONE_HOUR: &str = "2026-12-10T10:00:00Z";

/// The answer of the token service with the key identifier `key` and the expiry `expiry`, with
/// elements around the credentials.
pub(super) fn token_service_answer(key: &str, expiry: &str) -> Vec<u8> {
    format!(
        "<?xml version=\"1.0\"?>\
         <AssumeRoleWithWebIdentityResponse xmlns=\"https://sts.amazonaws.com/doc/2011-06-15/\">\
         <AssumeRoleWithWebIdentityResult>\
         <SubjectFromWebIdentityToken>system:serviceaccount:ceyx</SubjectFromWebIdentityToken>\
         <AssumedRoleUser><Arn>arn:aws:sts::123456789012:assumed-role/reader/ceyx</Arn>\
         </AssumedRoleUser>\
         <Credentials><SessionToken>session-{key}</SessionToken>\
         <SecretAccessKey>secret-{key}</SecretAccessKey>\
         <Expiration>{expiry}</Expiration><AccessKeyId>{key}</AccessKeyId></Credentials>\
         <Audience>sts.amazonaws.com</Audience>\
         </AssumeRoleWithWebIdentityResult>\
         <ResponseMetadata><RequestId>c6104cbe</RequestId></ResponseMetadata>\
         </AssumeRoleWithWebIdentityResponse>"
    )
    .into_bytes()
}

/// The answer of the role endpoint with the key identifier `key` and the expiry `expiry`, with
/// members beside the four.
pub(super) fn role_answer(key: &str, expiry: &str) -> Vec<u8> {
    format!(
        r#"{{"Code":"Success","LastUpdated":"2026-12-10T08:00:00Z","Type":"AWS-HMAC","AccessKeyId":"{key}","SecretAccessKey":"secret-{key}","Token":"session-{key}","Expiration":"{expiry}","RoleArn":{{"Name":"reader"}}}}"#
    )
    .into_bytes()
}

/// The variables `pairs`, read through a function as a running server reads its environment.
pub(super) fn variables(pairs: Vec<(&'static str, String)>) -> impl Fn(&str) -> Option<String> {
    move |name| {
        pairs
            .iter()
            .find(|(found, _)| *found == name)
            .map(|(_, value)| value.clone())
    }
}

/// A folder of the test numbered `number` that holds the token file `token`.
pub(super) fn token_folder(number: u32, token: &str) -> (TestFolder, PathBuf) {
    let folder = TestFolder::new(number);
    let path = folder.path().join("token");
    std::fs::write(&path, token).unwrap();
    (folder, path)
}

/// The source `web_identity` of `pairs`, calling the token service `service`.
pub(super) fn web_identity(
    service: &Neighbor,
    pairs: Vec<(&'static str, String)>,
) -> CredentialSource {
    let address = TokenServiceAddress::plain_for_tests(&service.endpoint()).unwrap();
    CredentialSource::WebIdentity(WebIdentity::from_environment(address, &variables(pairs)))
}

/// The variables of a web identity with the token file `path` and a role.
pub(super) fn web_identity_variables(path: &std::path::Path) -> Vec<(&'static str, String)> {
    vec![
        ("AWS_WEB_IDENTITY_TOKEN_FILE", path.display().to_string()),
        (
            "AWS_ROLE_ARN",
            "arn:aws:iam::123456789012:role/reader".to_owned(),
        ),
    ]
}

/// The source `instance` of `pairs`, whose container endpoint and instance metadata service
/// are `endpoint`.
pub(super) fn instance_role(
    endpoint: &Neighbor,
    pairs: Vec<(&'static str, String)>,
) -> CredentialSource {
    let base = endpoint.endpoint();
    CredentialSource::InstanceRole(InstanceRole::for_tests(&variables(pairs), &base, &base))
}

/// A store on `store` with the credentials of `source`, at [`START`].
pub(super) fn credentials_rig(store: &Neighbor, source: CredentialSource) -> Rig {
    rig_with_source(store, source, vec![0; 64], START)
}

/// The key identifier `request` was signed with.
pub(super) fn signed_key(request: &Recorded) -> String {
    let authorization = request.header("authorization").unwrap();
    let after = authorization.split_once("Credential=").unwrap().1;
    after.split('/').next().unwrap().to_owned()
}
