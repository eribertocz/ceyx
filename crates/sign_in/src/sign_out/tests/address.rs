//! The address of the provider's sign-out and the answer of `POST /signout` (SGN-7.1,
//! CON-45.6).

use ceyx_contracts::error::Failure;
use ceyx_http_server::{CookieName, Reply, ReplyBody, SetCookie, Status};

use super::super::{SignOutSettings, SignedOut, provider_sign_out_address, sign_out_reply};
use crate::attempt::{GroupsSource, ProviderMetadata};

/// The issuer of the discovery documents.
const ISSUER: &str = "https://id.example.test/realms/ceyx";

/// The provider's sign-out endpoint.
const END_SESSION: &str = "https://id.example.test/realms/ceyx/logout";

/// The settings of the tests: the provider accepts `logout_hint` when `accepts` is true.
fn settings(accepts: bool) -> SignOutSettings {
    SignOutSettings {
        issuer: ISSUER.to_owned(),
        client_id: "ceyx-web".to_owned(),
        public_address: "https://ceyx.example.com".to_owned(),
        accepts_logout_hint: accepts,
    }
}

/// A discovery document of the provider, with `extra` members after the four it must hold.
fn document(extra: &str) -> String {
    format!(
        "{{\"issuer\":\"{ISSUER}\",\
         \"authorization_endpoint\":\"{ISSUER}/auth\",\
         \"token_endpoint\":\"{ISSUER}/token\",\
         \"jwks_uri\":\"{ISSUER}/certs\"{extra}}}"
    )
}

/// The metadata of `document`.
fn metadata(document: &str) -> Option<ProviderMetadata> {
    ProviderMetadata::read(document.as_bytes(), ISSUER, GroupsSource::IdToken)
}

/// The metadata of a provider that offers its sign-out endpoint.
fn with_end_session() -> ProviderMetadata {
    metadata(&document(&format!(
        ",\"end_session_endpoint\":\"{END_SESSION}\""
    )))
    .unwrap()
}

/// The contract version the tests answer in.
const VERSION: &str = "1.0.0";

/// The answer 200 with `ceyx.sign_out`, its `address` when given, that clears the session
/// cookie (CON-45.6, CON-45.9).
fn answered(address: Option<&str>) -> Reply {
    let address = address.map_or_else(String::new, |address| format!("\"address\":\"{address}\","));
    let document =
        format!("{{{address}\"contract\":\"ceyx.sign_out\",\"contract_version\":\"{VERSION}\"}}");
    Reply::new(Status::Ok, ReplyBody::Json(document.into_bytes()))
        .with_cookie(SetCookie::Clear(CookieName::Session))
}

/// The answer of `POST /signout` for `signed_out` with `provider`.
fn reply(signed_out: Result<SignedOut, Failure>, provider: Option<&ProviderMetadata>) -> Reply {
    let settings = settings(true);
    let provider = provider.map(|metadata| (metadata, &settings));
    sign_out_reply(signed_out, provider, VERSION)
}

#[test]
fn con_45_6_the_discovery_document_gives_end_session_endpoint_checked_as_https() {
    assert_eq!(with_end_session().end_session_endpoint(), Some(END_SESSION));
    assert_eq!(
        metadata(&document("")).unwrap().end_session_endpoint(),
        None
    );
    for refused in [
        ",\"end_session_endpoint\":\"http://id.example.test/logout\"",
        ",\"end_session_endpoint\":\"\"",
        ",\"end_session_endpoint\":7",
    ] {
        assert_eq!(metadata(&document(refused)), None, "{refused}");
    }
}

#[test]
fn sgn_7_1_the_provider_address_has_client_id_return_address_and_logout_hint_and_no_token() {
    let address =
        provider_sign_out_address(END_SESSION, &settings(true), Some("provider-session-1"))
            .unwrap();
    assert_eq!(
        address,
        "https://id.example.test/realms/ceyx/logout?client_id=ceyx-web\
         &post_logout_redirect_uri=https%3A%2F%2Fceyx.example.com%2F\
         &logout_hint=provider-session-1"
    );
    assert!(!address.contains("id_token_hint"));
}

#[test]
fn sgn_7_1_logout_hint_only_when_the_provider_accepts_it() {
    let address =
        provider_sign_out_address(END_SESSION, &settings(false), Some("provider-session-1"))
            .unwrap();
    assert!(!address.contains("logout_hint"));
    let with_query = provider_sign_out_address(
        "https://id.example.test/logout?realm=ceyx",
        &settings(true),
        None,
    )
    .unwrap();
    assert_eq!(
        with_query,
        "https://id.example.test/logout?realm=ceyx&client_id=ceyx-web\
         &post_logout_redirect_uri=https%3A%2F%2Fceyx.example.com%2F"
    );
}

#[test]
fn con_45_6_con_45_9_a_valid_session_answers_200_with_an_address_that_has_logout_hint() {
    let ended = SignedOut::Ended {
        sid: Some("provider-session-1".to_owned()),
        person: ceyx_index::session::SessionPerson::new(
            "https://id.example.test".to_owned(),
            "person-1".to_owned(),
        ),
    };
    assert_eq!(
        reply(Ok(ended), Some(&with_end_session())),
        answered(Some(
            "https://id.example.test/realms/ceyx/logout?client_id=ceyx-web\
             &post_logout_redirect_uri=https%3A%2F%2Fceyx.example.com%2F\
             &logout_hint=provider-session-1"
        ))
    );
}

#[test]
fn con_45_6_con_45_9_an_ended_session_answers_200_with_an_address_without_logout_hint() {
    assert_eq!(
        reply(Ok(SignedOut::NoSession), Some(&with_end_session())),
        answered(Some(
            "https://id.example.test/realms/ceyx/logout?client_id=ceyx-web\
             &post_logout_redirect_uri=https%3A%2F%2Fceyx.example.com%2F"
        ))
    );
}

#[test]
fn con_45_6_con_45_9_without_end_session_endpoint_or_discovery_it_answers_200_with_no_address() {
    let without = metadata(&document("")).unwrap();
    let ended = || {
        Ok(SignedOut::Ended {
            sid: Some("provider-session-1".to_owned()),
            person: ceyx_index::session::SessionPerson::new(
                "https://id.example.test".to_owned(),
                "person-1".to_owned(),
            ),
        })
    };
    assert_eq!(reply(ended(), Some(&without)), answered(None));
    assert_eq!(reply(ended(), None), answered(None));
    assert_eq!(
        reply(Err(Failure::internal()), Some(&with_end_session())),
        Reply::failure(Failure::internal()).with_cookie(SetCookie::Clear(CookieName::Session))
    );
}

#[test]
fn con_45_9_an_address_longer_than_2048_characters_is_not_an_address() {
    let endpoint = format!("{END_SESSION}?realm={}", "a".repeat(2_048));
    assert_eq!(
        provider_sign_out_address(&endpoint, &settings(true), None),
        None
    );
    let longest = provider_sign_out_address(END_SESSION, &settings(true), None).unwrap();
    let padding = 2_048 - longest.len();
    let endpoint = format!("{END_SESSION}?{}", "a".repeat(padding - 1));
    assert_eq!(
        provider_sign_out_address(&endpoint, &settings(true), None).map(|found| found.len()),
        Some(2_048)
    );
}
