//! Starting an attempt (SGN-1.1, SGN-3.1 to SGN-3.4, SGN-5.1).

use ceyx_crypto::ClientKey;
use ceyx_http_client::Method;
use ceyx_http_server::{CookieName, SetCookie};
use ceyx_storage::session::AttemptState;

use super::{
    AUTHORIZATION, CLIENT_ID, CLIENT_SECRET, OTHER_KEY, PUSHED, Setup, TOKEN, address, keys,
    parameter, parameters, query_of,
};
use crate::attempt::encoding::base64;
use crate::attempt::{
    ClientIdentity, ClientProof, KeptPlace, ResourceIndicator, SCOPE, SecretText,
};

/// The members of a discovery document that offers pushed authorization requests.
fn pushed() -> String {
    format!(r#","pushed_authorization_request_endpoint":"{PUSHED}""#)
}

#[tokio::test]
async fn sgn_3_1_the_request_asks_for_a_code_with_pkce_s256() {
    let setup = Setup::new("");
    let started = setup.start("/").await;
    let address = started.address.as_str();
    assert!(address.starts_with(&format!("{AUTHORIZATION}?")));
    let query = query_of(address);
    assert_eq!(parameter(&query, "response_type"), Some("code"));
    assert_eq!(parameter(&query, "code_challenge_method"), Some("S256"));
    assert_eq!(parameter(&query, "code_challenge").unwrap().len(), 43);
    assert_eq!(parameter(&query, "client_id"), Some(CLIENT_ID));
    assert!(setup.provider.requests().is_empty());
}

#[tokio::test]
async fn sgn_5_1_test_case_56_the_scopes_are_openid_and_those_of_accipiter_and_no_more() {
    let setup = Setup::new("");
    let started = setup.start("/").await;
    let query = query_of(started.address.as_str());
    assert_eq!(SCOPE, "openid accipiter:discover accipiter:query");
    assert_eq!(parameter(&query, "scope"), Some(SCOPE));
    assert_eq!(parameter(&query, "audience"), None);
}

/// The `resource` of the request of a sign-in while `accipiter.resource` is `text`, or while the
/// table `accipiter` is not written.
async fn resource_sent(text: Option<&str>) -> Option<String> {
    let mut setup = Setup::new("");
    setup.settings.resource = text.and_then(ResourceIndicator::new);
    let started = setup.start("/").await;
    parameter(&query_of(started.address.as_str()), "resource").map(str::to_owned)
}

#[tokio::test]
async fn sgn_5_1_test_case_56_the_resource_is_sent_only_when_it_is_an_address() {
    let address = "https://accipiter.example.com/api?part=a%20b";
    assert_eq!(resource_sent(Some(address)).await.as_deref(), Some(address));
    assert_eq!(resource_sent(Some("accipiter")).await, None);
    assert_eq!(resource_sent(None).await, None);
}

#[tokio::test]
async fn sgn_5_1_the_resource_is_in_the_pushed_request() {
    let mut setup = Setup::new(&pushed());
    setup.settings.resource = ResourceIndicator::new("https://accipiter.example.com");
    setup.provider.answer(
        PUSHED,
        201,
        r#"{"request_uri":"urn:invented","expires_in":60}"#,
    );
    let started = setup.start("/").await;
    let query = query_of(started.address.as_str());
    assert_eq!(parameter(&query, "resource"), None);
    let requests = setup.provider.requests();
    let body = parameters(std::str::from_utf8(&requests[0].body).unwrap());
    assert_eq!(
        parameter(&body, "resource"),
        Some("https://accipiter.example.com")
    );
}

#[test]
fn sgn_5_1_a_resource_is_an_absolute_uri_without_a_fragment() {
    for text in [
        "https://accipiter.example.com",
        "https://[2001:db8::1]:8443/a",
        "urn:example:accipiter",
        "a+b-c.d1:e",
    ] {
        let resource = ResourceIndicator::new(text);
        assert_eq!(resource.as_ref().map(ResourceIndicator::as_str), Some(text));
    }
    for text in [
        "",
        "accipiter",
        "accipiter.example.com/api",
        "//accipiter.example.com",
        ":accipiter",
        "1a:b",
        "a_b:c",
        "https://accipiter.example.com#part",
        "https://accipiter.example.com/#",
        "https://accipiter.example.com/a b",
        "https://accipiter.example.com/a\nb",
        "https://accipiter.example.com/ñ",
        "https://accipiter.example.com/\"",
        "https://accipiter.example.com/%2",
        "https://accipiter.example.com/%zz",
        "https://accipiter.example.com/[a]",
        "urn:[a]",
    ] {
        assert_eq!(ResourceIndicator::new(text), None, "{text}");
    }
}

#[tokio::test]
async fn sgn_3_3_the_request_names_the_fixed_return_address() {
    let setup = Setup::new("");
    let started = setup.start("/dashboards/sales").await;
    let query = query_of(started.address.as_str());
    assert_eq!(
        parameter(&query, "redirect_uri"),
        Some("https://ceyx.example.test/signin/return")
    );
    assert!(!started.address.as_str().contains("dashboards"));
}

#[tokio::test]
async fn sgn_3_2_each_attempt_has_its_own_values_cookie_and_sealed_step() {
    let setup = Setup::new("");
    let first = setup.start("/").await;
    let second = setup.start("/").await;
    let (first_query, second_query) = (
        query_of(first.address.as_str()),
        query_of(second.address.as_str()),
    );
    for name in ["state", "nonce", "code_challenge"] {
        let value = parameter(&first_query, name).unwrap();
        assert_eq!(value.len(), 43, "{name}");
        assert_ne!(Some(value), parameter(&second_query, name), "{name}");
    }
    let SetCookie::Set(CookieName::SignInAttempt, first_cookie) = &first.cookie else {
        panic!("no attempt cookie");
    };
    let SetCookie::Set(CookieName::SignInAttempt, second_cookie) = &second.cookie else {
        panic!("no attempt cookie");
    };
    assert_ne!(first_cookie.bits(), second_cookie.bits());
    let state = parameter(&first_query, "state").unwrap();
    let sequence = AttemptState::from_bytes(state.as_bytes().to_vec())
        .sequence()
        .unwrap();
    let step = format!("{}/", sequence.as_str());
    let objects = setup.store.objects();
    let (_, sealed) = objects
        .iter()
        .find(|(name, _)| name.starts_with(&step))
        .unwrap();
    let nonce = parameter(&first_query, "nonce").unwrap();
    let contains = |text: &str| {
        sealed
            .windows(text.len())
            .any(|bytes| bytes == text.as_bytes())
    };
    assert!(!contains(state) && !contains(nonce) && !contains("/dashboards"));
    assert_eq!(setup.store.names().len(), 2);
}

#[tokio::test]
async fn sgn_3_4_the_request_is_pushed_when_the_provider_offers_it() {
    let setup = Setup::new(&pushed());
    let request_uri = "urn:ietf:params:oauth:request_uri:6esc_11ACC5bwc014ltc14eY22c";
    setup.provider.answer(
        PUSHED,
        201,
        &format!(r#"{{"request_uri":"{request_uri}","expires_in":60}}"#),
    );
    let started = setup.start("/").await;
    let query = query_of(started.address.as_str());
    assert_eq!(query.len(), 2);
    assert_eq!(parameter(&query, "client_id"), Some(CLIENT_ID));
    assert_eq!(parameter(&query, "request_uri"), Some(request_uri));
    let requests = setup.provider.requests();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].method, Method::Post);
    assert_eq!(requests[0].address, PUSHED);
    let pushed = parameters(std::str::from_utf8(&requests[0].body).unwrap());
    assert_eq!(parameter(&pushed, "response_type"), Some("code"));
    assert_eq!(parameter(&pushed, "code_challenge_method"), Some("S256"));
    assert_eq!(parameter(&pushed, "scope"), Some(SCOPE));
    assert!(parameter(&pushed, "state").is_some() && parameter(&pushed, "nonce").is_some());
    assert_eq!(setup.store.names().len(), 1);
}

#[tokio::test]
async fn sgn_1_1_ceyx_proves_itself_as_a_confidential_client() {
    let setup = Setup::new(&pushed());
    setup
        .provider
        .answer(PUSHED, 201, r#"{"request_uri":"urn:example:1"}"#);
    setup.start("/").await;
    let request = &setup.provider.requests()[0];
    let header = |name: &str| {
        request
            .headers
            .iter()
            .find(|(found, _)| found == name)
            .map(|(_, value)| value.clone())
    };
    let expected = format!("Basic {}", base64(b"ceyx-client:s3cret+value"));
    assert_eq!(header("Authorization"), Some(expected.into_bytes()));
    assert_eq!(
        header("Content-Type"),
        Some(b"application/x-www-form-urlencoded".to_vec())
    );
    assert!(!format!("{request:?}").contains("Basic"));
    assert!(TOKEN.starts_with("https://"));
}

#[tokio::test]
async fn sgn_3_4_a_failed_pushed_request_stores_nothing() {
    for (status, body) in [
        (400, r#"{"error":"invalid_request"}"#),
        (201, "{}"),
        (302, ""),
    ] {
        let setup = Setup::new(&pushed());
        setup.provider.answer(PUSHED, status, body);
        let failure = setup
            .attempts()
            .start(address(1), KeptPlace::start())
            .await
            .unwrap_err();
        assert_eq!(failure.code_text(), "CYX_SIGN_PROVIDER_UNAVAILABLE");
        assert!(setup.store.names().is_empty());
    }
}

#[tokio::test]
async fn sgn_3_2_a_state_another_server_stored_first_is_an_internal_failure() {
    let other = Setup::new("");
    let other_keys = keys(OTHER_KEY);
    other
        .attempts_with(&other_keys)
        .start(address(1), KeptPlace::start())
        .await
        .unwrap();
    let setup = Setup::new("");
    setup.store.taken_first(other.store.objects());
    let failure = setup
        .attempts()
        .start(address(1), KeptPlace::start())
        .await
        .unwrap_err();
    assert_eq!(failure.code_text(), "CYX_INTERNAL");
}

#[tokio::test]
async fn sgn_2_12_a_client_with_a_key_sends_a_new_assertion_and_no_secret() {
    let mut setup = Setup::new(&pushed());
    let key = ClientKey::from_pkcs8(&from_hex(ED25519_PKCS8)).unwrap();
    setup.client = ClientIdentity::new(CLIENT_ID.to_owned(), ClientProof::Key(key));
    setup
        .provider
        .answer(PUSHED, 201, r#"{"request_uri":"urn:example:1"}"#);
    setup.start("/").await;
    let request = &setup.provider.requests()[0];
    assert!(
        request
            .headers
            .iter()
            .all(|(name, _)| name != "Authorization")
    );
    let form = parameters(std::str::from_utf8(&request.body).unwrap());
    assert_eq!(
        parameter(&form, "client_assertion_type"),
        Some("urn:ietf:params:oauth:client-assertion-type:jwt-bearer")
    );
    let assertion = parameter(&form, "client_assertion").unwrap();
    assert_eq!(assertion.split('.').count(), 3);
}

#[test]
fn sgn_1_3_the_proof_of_the_client_shows_only_which_it_is_when_printed() {
    let secret = ClientProof::Secret(SecretText::new(CLIENT_SECRET.to_owned()));
    assert_eq!(format!("{secret:?}"), "ClientProof::Secret(..)");
    let key = ClientKey::from_pkcs8(&from_hex(ED25519_PKCS8)).unwrap();
    assert_eq!(
        format!("{:?}", ClientProof::Key(key)),
        "ClientProof::Key(..)"
    );
}

/// The PKCS #8 document of the private key of RFC 8037, appendix A.1.
const ED25519_PKCS8: &str = "302e020100300506032b6570042204209d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60";

/// The bytes written by the hexadecimal digits `digits`.
fn from_hex(digits: &str) -> Vec<u8> {
    (0..digits.len())
        .step_by(2)
        .map(|start| u8::from_str_radix(&digits[start..start + 2], 16).unwrap())
        .collect()
}
