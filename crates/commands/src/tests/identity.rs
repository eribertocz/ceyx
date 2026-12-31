//! The step `identity.discovery` of `ceyx check` (ADM-2.3, ADM-7.6, SGN-2.2, SGN-2.12), its
//! calls to the provider made by a fake port: no test reaches the network.

use std::sync::{Arc, Mutex};

use ceyx_http_client::OutboundFailure;
use ceyx_sign_in::attempt::{ProviderCalls, ProviderFuture, ProviderReply, ProviderRequest};

use super::{
    FOLDER_PASSES, MemorySource, file, folder_line, registry_0_2_0, run_check_with_provider,
};
use crate::ExitStatus;

/// The configured issuer.
const ISSUER: &str = "https://issuer.example";

/// The address of its discovery document.
const DISCOVERY: &str = "https://issuer.example/.well-known/openid-configuration";

/// An invented Ed25519 key in PKCS #8, as PEM, which signs `EdDSA`.
const ED25519_KEY: &str = "-----BEGIN PRIVATE KEY-----\n\
                           MC4CAQAwBQYDK2VwBCIEIAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8g\n\
                           -----END PRIVATE KEY-----\n";

/// A provider that gives one answer to every request, and keeps the addresses asked.
pub(super) struct FakeProvider {
    /// The answer.
    answer: Result<ProviderReply, OutboundFailure>,
    /// The addresses of the requests received, in order.
    addresses: Mutex<Vec<String>>,
}

impl FakeProvider {
    /// A provider answering `status` with `body`.
    fn answering(status: u16, body: &str) -> Arc<Self> {
        Arc::new(Self {
            answer: Ok(ProviderReply {
                status,
                body: body.as_bytes().to_vec(),
            }),
            addresses: Mutex::new(Vec::new()),
        })
    }

    /// A provider whose discovery document passes SGN-2.2.
    pub(super) fn valid() -> Arc<Self> {
        Self::answering(200, &document(""))
    }

    /// A provider ending every request without an answer, as `failure`.
    fn failing(failure: OutboundFailure) -> Arc<Self> {
        Arc::new(Self {
            answer: Err(failure),
            addresses: Mutex::new(Vec::new()),
        })
    }
}

impl ProviderCalls for FakeProvider {
    fn call(&self, request: ProviderRequest) -> ProviderFuture<'_> {
        self.addresses.lock().unwrap().push(request.address);
        let answer = self.answer.clone();
        Box::pin(async move { Ok(answer) })
    }
}

/// The calls to `provider`.
fn calls(provider: &Arc<FakeProvider>) -> Arc<dyn ProviderCalls> {
    Arc::clone(provider) as _
}

/// A discovery document of `ISSUER` that passes SGN-2.2, with the members `more` added.
fn document(more: &str) -> String {
    format!(
        "{{\"issuer\":\"{ISSUER}\",\"authorization_endpoint\":\"{ISSUER}/authorize\",\
         \"token_endpoint\":\"{ISSUER}/token\",\"jwks_uri\":\"{ISSUER}/keys\"{more}}}"
    )
}

/// A configuration of the store folder `name` and one issuer entry proved by `proof`.
fn configuration(name: &str, proof: &str) -> std::path::PathBuf {
    let text = format!(
        "[storage]\n{}\n[[identity.issuers]]\nid = \"people\"\nissuer = \"{ISSUER}\"\n\
         client_id = \"ceyx\"\n{proof}\n",
        folder_line(name)
    );
    file(&format!("{name}.toml"), &text)
}

/// The proof by a client key read from the variable `CLIENT_KEY`.
const KEY_PROOF: &str = "client_key = { env = \"CLIENT_KEY\" }";

/// The source holding the Ed25519 key in `CLIENT_KEY`.
fn key_source() -> MemorySource {
    MemorySource::with_variable("CLIENT_KEY", ED25519_KEY)
}

/// Runs `ceyx check` on `name` proved by `proof`, its secrets from `source`, the provider
/// `provider`; gives the output and the status.
fn check(
    name: &str,
    proof: &str,
    source: &MemorySource,
    provider: &Arc<FakeProvider>,
) -> (String, ExitStatus) {
    let path = configuration(name, proof);
    let outcome = run_check_with_provider(&path, &registry_0_2_0(), source, &calls(provider));
    (outcome.output, outcome.status)
}

#[test]
fn adm_2_3_sgn_2_2_a_valid_document_passes_identity_discovery_after_the_storage_steps() {
    let provider = FakeProvider::answering(200, &document(""));
    let source = MemorySource::with_variable("SECRET", "s3cr3t-value");
    let (output, status) = check(
        "identity-valid",
        "client_secret = { env = \"SECRET\" }",
        &source,
        &provider,
    );
    assert_eq!(
        output,
        format!("ok configuration\nok secrets\n{FOLDER_PASSES}ok identity.discovery\npassed\n")
    );
    assert_eq!(status, ExitStatus::Passed);
    assert_eq!(
        *provider.addresses.lock().unwrap(),
        vec![DISCOVERY.to_owned()]
    );
}

#[test]
fn adm_2_3_adm_7_6_test_case_38_an_issuer_answering_302_fails_at_the_issuer() {
    let provider = FakeProvider::answering(302, "");
    let (output, status) = check("identity-302", KEY_PROOF, &key_source(), &provider);
    assert_eq!(
        output,
        format!(
            "ok configuration\nok secrets\n{FOLDER_PASSES}\
             FAIL identity.discovery CYX_SIGN_PROVIDER_UNAVAILABLE /identity/issuers/0/issuer\nfailed\n"
        )
    );
    assert_eq!(status, ExitStatus::Failed);
    assert_eq!(status.code(), 1);
}

#[test]
fn adm_2_3_sgn_2_2_no_answer_and_an_invalid_document_fail_at_the_issuer() {
    let other_issuer = document("").replace(ISSUER, "https://other.example");
    let providers = [
        FakeProvider::failing(OutboundFailure::Unreachable),
        FakeProvider::failing(OutboundFailure::AnswerTooLarge),
        FakeProvider::answering(500, &document("")),
        FakeProvider::answering(200, "not json"),
        FakeProvider::answering(200, &other_issuer),
    ];
    for provider in &providers {
        let (output, _) = check("identity-unavailable", KEY_PROOF, &key_source(), provider);
        assert!(
            output.ends_with(
                "FAIL identity.discovery CYX_SIGN_PROVIDER_UNAVAILABLE /identity/issuers/0/issuer\n\
                 failed\n"
            ),
            "{output}"
        );
    }
}

#[test]
fn adm_2_3_sgn_2_12_test_case_38_an_algorithm_the_key_lacks_fails_at_the_client_key() {
    let provider = FakeProvider::answering(
        200,
        &document(
            ",\"token_endpoint_auth_methods_supported\":[\"private_key_jwt\"],\
             \"token_endpoint_auth_signing_alg_values_supported\":[\"RS256\",\"ES256\",\"RS256\"]",
        ),
    );
    let (output, status) = check("identity-algorithm", KEY_PROOF, &key_source(), &provider);
    assert_eq!(
        output,
        format!(
            "ok configuration\nok secrets\n{FOLDER_PASSES}\
             FAIL identity.discovery CYX_ADM_CONFIG_INVALID /identity/issuers/0/client_key \
             accepted RS256 ES256\nfailed\n"
        )
    );
    assert_eq!(status, ExitStatus::Failed);
}

#[test]
fn adm_2_3_sgn_2_12_only_the_algorithms_a_client_key_gives_are_accepted() {
    let provider = FakeProvider::answering(
        200,
        &document(
            ",\"token_endpoint_auth_signing_alg_values_supported\":\
             [\"PS256\",\"EdDSA\",\"HS256\",\"ES256\",\"EdDSA\"]",
        ),
    );
    let (output, _) = check("identity-accepted", KEY_PROOF, &key_source(), &provider);
    assert!(
        output.ends_with("ok identity.discovery\npassed\n"),
        "{output}"
    );
    let provider = FakeProvider::answering(
        200,
        &document(
            ",\"token_endpoint_auth_methods_supported\":[\"client_secret_basic\"],\
             \"token_endpoint_auth_signing_alg_values_supported\":[\"PS256\",\"ES256\",\"PS256\"]",
        ),
    );
    let (output, _) = check("identity-accepted", KEY_PROOF, &key_source(), &provider);
    assert!(
        output.ends_with(
            "FAIL identity.discovery CYX_ADM_CONFIG_INVALID /identity/issuers/0/client_key accepted ES256\n\
             failed\n"
        ),
        "{output}"
    );
}

#[test]
fn adm_2_3_sgn_2_12_a_method_list_without_private_key_jwt_and_no_algorithm_accepts_none() {
    let provider = FakeProvider::answering(
        200,
        &document(",\"token_endpoint_auth_methods_supported\":[\"client_secret_basic\"]"),
    );
    let (output, _) = check("identity-method", KEY_PROOF, &key_source(), &provider);
    assert!(
        output.ends_with(
            "ok storage.layout\n\
             FAIL identity.discovery CYX_ADM_CONFIG_INVALID /identity/issuers/0/client_key\nfailed\n"
        ),
        "{output}"
    );
}

#[test]
fn adm_2_3_sgn_2_12_a_client_secret_is_not_compared_with_the_methods() {
    let provider = FakeProvider::answering(
        200,
        &document(
            ",\"token_endpoint_auth_methods_supported\":[\"private_key_jwt\"],\
             \"token_endpoint_auth_signing_alg_values_supported\":[\"RS256\"]",
        ),
    );
    let source = MemorySource::with_variable("SECRET", "s3cr3t-value");
    let (output, _) = check(
        "identity-secret",
        "client_secret = { env = \"SECRET\" }",
        &source,
        &provider,
    );
    assert!(
        output.ends_with("ok identity.discovery\npassed\n"),
        "{output}"
    );
}

#[test]
fn adm_2_3_test_case_39_an_unreadable_secret_compares_the_method_only() {
    let without_method = FakeProvider::answering(
        200,
        &document(
            ",\"token_endpoint_auth_methods_supported\":[\"client_secret_basic\"],\
             \"token_endpoint_auth_signing_alg_values_supported\":[\"ES256\"]",
        ),
    );
    let source = MemorySource::default();
    let (output, status) = check("identity-unreadable", KEY_PROOF, &source, &without_method);
    assert_eq!(
        output,
        "ok configuration\nFAIL secrets CYX_ADM_SECRET_UNREADABLE /identity/issuers/0/client_key\n\
         skip storage.folder\nskip storage.proof\nskip storage.layout\n\
         FAIL identity.discovery CYX_ADM_CONFIG_INVALID /identity/issuers/0/client_key accepted ES256\n\
         failed\n"
    );
    assert_eq!(status, ExitStatus::Failed);
    let with_method = FakeProvider::answering(
        200,
        &document(
            ",\"token_endpoint_auth_methods_supported\":[\"private_key_jwt\"],\
             \"token_endpoint_auth_signing_alg_values_supported\":[\"ES256\"]",
        ),
    );
    let (output, _) = check("identity-unreadable", KEY_PROOF, &source, &with_method);
    assert!(
        output.ends_with("ok identity.discovery\nfailed\n"),
        "{output}"
    );
}

#[test]
fn adm_2_3_adm_7_6_without_an_issuer_identity_discovery_prints_nothing_and_asks_nothing() {
    let provider = FakeProvider::answering(200, &document(""));
    let path = file(
        "identity-none.toml",
        &format!("[storage]\n{}", folder_line("identity-none")),
    );
    let outcome = run_check_with_provider(
        &path,
        &registry_0_2_0(),
        &MemorySource::default(),
        &calls(&provider),
    );
    assert_eq!(
        outcome.output,
        format!("ok configuration\nok secrets\n{FOLDER_PASSES}passed\n")
    );
    assert!(provider.addresses.lock().unwrap().is_empty());
}

#[test]
fn adm_2_3_adm_7_6_a_failed_configuration_skips_identity_discovery_and_asks_nothing() {
    let provider = FakeProvider::answering(200, &document(""));
    let path = file(
        "identity-broken.toml",
        &format!("[[identity.issuers]]\nissuer = \"{ISSUER}\"\nunknown = 1\n"),
    );
    let outcome = run_check_with_provider(
        &path,
        &registry_0_2_0(),
        &MemorySource::default(),
        &calls(&provider),
    );
    assert!(
        outcome.output.ends_with(
            "skip storage.layout\nskip identity.discovery\nskip brand\n\
                               skip accipiter.version\nskip accipiter.ready\nfailed\n"
        ),
        "{}",
        outcome.output
    );
    assert!(provider.addresses.lock().unwrap().is_empty());
}

#[test]
fn adm_7_6_a_line_of_identity_discovery_holds_no_value_of_the_file() {
    let provider = FakeProvider::answering(302, "");
    let (output, _) = check("identity-values", KEY_PROOF, &key_source(), &provider);
    assert!(!output.contains("issuer.example"));
    assert!(!output.contains("CLIENT_KEY"));
    assert!(!output.contains("MC4CAQAw"));
}

/// An invented P-256 key in PKCS #8, without its public key, as PEM over two lines whose base64
/// ends with padding; it signs `ES256`.
const P256_KEY: &str = "-----BEGIN PRIVATE KEY-----\r\n\
                        MEECAQAwEwYHKoZIzj0CAQYIKoZIzj0DAQcEJzAlAgEBBCABAgMEBQYHCAkKCwwN\r\n\
                        Dg8QERITFBUWFxgZGhscHR4fIA==\r\n\
                        -----END PRIVATE KEY-----\r\n";

#[test]
fn adm_2_3_sgn_2_12_the_algorithm_of_a_p256_key_is_es256() {
    let source = MemorySource::with_variable("CLIENT_KEY", P256_KEY);
    let listing = |algorithms: &str| {
        FakeProvider::answering(
            200,
            &document(&format!(
                ",\"token_endpoint_auth_signing_alg_values_supported\":[{algorithms}]"
            )),
        )
    };
    let (output, _) = check("identity-p256", KEY_PROOF, &source, &listing("\"ES256\""));
    assert!(
        output.ends_with("ok identity.discovery\npassed\n"),
        "{output}"
    );
    let (output, _) = check("identity-p256", KEY_PROOF, &source, &listing("\"EdDSA\""));
    assert!(
        output.ends_with(
            "FAIL identity.discovery CYX_ADM_CONFIG_INVALID /identity/issuers/0/client_key accepted EdDSA\n\
             failed\n"
        ),
        "{output}"
    );
}

#[test]
fn adm_2_3_sgn_3_21_groups_from_userinfo_needs_a_userinfo_endpoint() {
    let secret = "client_secret = { env = \"SECRET\" }";
    let source = MemorySource::with_variable("SECRET", "s3cr3t-value");
    let userinfo = format!("{secret}\ngroups_from = \"userinfo\"");
    let id_token = format!("{secret}\ngroups_from = \"id_token\"");
    let refused = "FAIL identity.discovery CYX_SIGN_PROVIDER_UNAVAILABLE /identity/issuers/0/issuer\n\
                   failed\n";
    let passed = "ok identity.discovery\npassed\n";
    let without = FakeProvider::answering(200, &document(""));
    let plain = FakeProvider::answering(
        200,
        &document(",\"userinfo_endpoint\":\"http://issuer.example/userinfo\""),
    );
    let with = FakeProvider::answering(
        200,
        &document(",\"userinfo_endpoint\":\"https://issuer.example/userinfo\""),
    );
    let cases = [
        (&userinfo, &without, refused),
        (&userinfo, &plain, refused),
        (&userinfo, &with, passed),
        (&id_token, &without, passed),
        (&id_token, &plain, passed),
        (&secret.to_owned(), &without, passed),
    ];
    for (proof, provider, ending) in cases {
        let path = configuration("identity-groups-from", proof);
        let output =
            run_check_with_provider(&path, &registry_0_2_0(), &source, &calls(provider)).output;
        assert!(output.ends_with(ending), "{proof}: {output}");
    }
}
