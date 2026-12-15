//! The discovery document (SGN-1.4, SGN-2.2, SGN-3.1, SGN-3.4).

use ceyx_http_client::{Method, OutboundFailure};

use ceyx_clock_and_randomness::{ManualClock, WallTime};

use super::fakes::FakeProvider;
use super::{
    AUTHORIZATION, ISSUER, KEYS_ADDRESS, PUSHED, START_NANOSECONDS, TOKEN, discovery_document,
};
use crate::attempt::{GroupsSource, MOST_ANSWER_BYTES, ProviderKeys, ProviderMetadata, discover};

/// The address of the discovery document of the issuer.
const DISCOVERY: &str = "https://id.example.test/realms/ceyx/.well-known/openid-configuration";

/// The code of the failure of `discover` on a provider that answers `prepare`.
async fn failure_code(prepare: impl Fn(&FakeProvider)) -> &'static str {
    let provider = FakeProvider::default();
    prepare(&provider);
    discover(&provider, ISSUER, GroupsSource::IdToken)
        .await
        .unwrap_err()
        .code_text()
}

#[tokio::test]
async fn sgn_2_2_the_addresses_come_from_the_discovery_document() {
    let provider = FakeProvider::default();
    provider.answer(DISCOVERY, 200, &discovery_document(""));
    let metadata = discover(&provider, ISSUER, GroupsSource::IdToken)
        .await
        .unwrap();
    assert_eq!(metadata.issuer(), ISSUER);
    assert_eq!(metadata.authorization_endpoint(), AUTHORIZATION);
    assert_eq!(metadata.token_endpoint(), TOKEN);
    assert_eq!(metadata.jwks_uri(), KEYS_ADDRESS);
    assert_eq!(metadata.pushed_authorization_request_endpoint(), None);
    assert!(!metadata.states_issuer_in_answer());
    let requests = provider.requests();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].method, Method::Get);
    assert_eq!(requests[0].address, DISCOVERY);
}

#[tokio::test]
async fn sgn_2_2_the_document_is_found_under_an_issuer_with_a_final_slash() {
    let provider = FakeProvider::default();
    let issuer = format!("{ISSUER}/");
    let document = discovery_document("").replace(
        &format!(r#""issuer":"{ISSUER}""#),
        &format!(r#""issuer":"{issuer}""#),
    );
    provider.answer(DISCOVERY, 200, &document);
    assert_eq!(
        discover(&provider, &issuer, GroupsSource::IdToken)
            .await
            .unwrap()
            .issuer(),
        issuer
    );
}

#[tokio::test]
async fn sgn_2_2_a_redirect_is_not_followed() {
    let code = failure_code(|provider| provider.answer(DISCOVERY, 302, "")).await;
    assert_eq!(code, "CYX_SIGN_PROVIDER_UNAVAILABLE");
}

#[tokio::test]
async fn sgn_2_2_a_provider_without_an_answer_is_unavailable() {
    for failure in [
        OutboundFailure::Unreachable,
        OutboundFailure::TimedOut,
        OutboundFailure::Broken,
        OutboundFailure::AnswerTooLarge,
    ] {
        let code = failure_code(|provider| provider.fail(DISCOVERY, failure)).await;
        assert_eq!(code, "CYX_SIGN_PROVIDER_UNAVAILABLE");
    }
    let provider = FakeProvider::default();
    provider.answer(DISCOVERY, 500, &discovery_document(""));
    let failure = discover(&provider, ISSUER, GroupsSource::IdToken)
        .await
        .unwrap_err();
    assert_eq!(failure.retry_after_seconds().unwrap().get(), 30);
}

#[test]
fn sgn_2_2_an_answer_holds_at_most_1_mib() {
    assert_eq!(MOST_ANSWER_BYTES, 1_048_576);
}

#[test]
fn sgn_1_4_the_issuer_is_compared_by_exact_text() {
    let others = [
        format!("{ISSUER}/"),
        ISSUER.to_uppercase(),
        ISSUER.replace("https", "http"),
    ];
    for other in others {
        assert!(
            ProviderMetadata::read(
                discovery_document("").as_bytes(),
                &other,
                GroupsSource::IdToken
            )
            .is_none()
        );
    }
    assert!(
        ProviderMetadata::read(
            discovery_document("").as_bytes(),
            ISSUER,
            GroupsSource::IdToken
        )
        .is_some()
    );
}

#[test]
fn sgn_2_2_a_document_ceyx_cannot_use_is_refused() {
    let base = discovery_document("");
    let refused = [
        base.replace(TOKEN, "http://id.example.test/token"),
        base.replace(&format!(r#","jwks_uri":"{KEYS_ADDRESS}""#), ""),
        base.replace(r#""plain","S256""#, r#""plain""#),
        base.replace(r#"["plain","S256"]"#, r#""S256""#),
        base.replace(r#"["plain","S256"]"#, r#"["S256",1]"#),
        discovery_document(
            r#","pushed_authorization_request_endpoint":"http://id.example.test/par""#,
        ),
        discovery_document(r#","authorization_response_iss_parameter_supported":"yes""#),
        "[]".to_owned(),
        "not json".to_owned(),
    ];
    for document in refused {
        assert!(
            ProviderMetadata::read(document.as_bytes(), ISSUER, GroupsSource::IdToken).is_none(),
            "{document}"
        );
    }
    let without_methods = base.replace(
        r#","code_challenge_methods_supported":["plain","S256"]"#,
        "",
    );
    assert!(
        ProviderMetadata::read(without_methods.as_bytes(), ISSUER, GroupsSource::IdToken).is_some()
    );
}

#[test]
fn sgn_3_4_the_document_says_whether_pushed_requests_and_iss_are_offered() {
    let document = discovery_document(&format!(
        r#","pushed_authorization_request_endpoint":"{PUSHED}","authorization_response_iss_parameter_supported":true"#
    ));
    let metadata =
        ProviderMetadata::read(document.as_bytes(), ISSUER, GroupsSource::IdToken).unwrap();
    assert_eq!(
        metadata.pushed_authorization_request_endpoint(),
        Some(PUSHED)
    );
    assert!(metadata.states_issuer_in_answer());
}

#[tokio::test]
async fn sgn_2_2_test_case_53_a_redirect_or_an_issuer_with_a_final_slash_is_unavailable() {
    let with_slash = discovery_document("").replace(
        &format!(r#""issuer":"{ISSUER}""#),
        &format!(r#""issuer":"{ISSUER}/""#),
    );
    for (status, document) in [(302, discovery_document("")), (200, with_slash)] {
        let provider = FakeProvider::default();
        provider.answer(DISCOVERY, status, &document);
        let failure = discover(&provider, ISSUER, GroupsSource::IdToken)
            .await
            .unwrap_err();
        assert_eq!(failure.code_text(), "CYX_SIGN_PROVIDER_UNAVAILABLE");
        assert_eq!(failure.retry_after_seconds().unwrap().get(), 30);
    }
}

#[tokio::test]
async fn sgn_2_2_the_document_is_read_again_with_the_keys() {
    let provider = FakeProvider::default();
    let clock = ManualClock::new(WallTime::from_unix_nanoseconds(START_NANOSECONDS));
    for _ in 0..2 {
        provider.answer(DISCOVERY, 200, &discovery_document(""));
        provider.answer(KEYS_ADDRESS, 200, r#"{"keys":[]}"#);
        let (metadata, _) =
            ProviderKeys::read_provider(&provider, ISSUER, GroupsSource::IdToken, &clock)
                .await
                .unwrap();
        assert_eq!(metadata.jwks_uri(), KEYS_ADDRESS);
    }
    let addresses: Vec<String> = provider
        .requests()
        .into_iter()
        .map(|request| request.address)
        .collect();
    assert_eq!(
        addresses,
        [DISCOVERY, KEYS_ADDRESS, DISCOVERY, KEYS_ADDRESS]
    );
    provider.answer(DISCOVERY, 302, "");
    assert!(
        ProviderKeys::read_provider(&provider, ISSUER, GroupsSource::IdToken, &clock)
            .await
            .is_err()
    );
}
