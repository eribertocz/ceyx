//! The address of the provider's sign-out and the answer of `POST /signout` (SGN-7.1,
//! CON-45.6).

use ceyx_contracts::error::Failure;
use ceyx_http_server::{CookieName, RedirectAddress, Reply, ReplyBody, SetCookie, Status};

use super::super::{SignOutSettings, SignedOut, provider_sign_out_address, sign_out_reply};
use crate::attempt::{GroupsSource, ProviderMetadata};

/// The issuer of the discovery documents.
const ISSUER: &str = "https://id.example.test/realms/ceyx";

/// The provider's sign-out endpoint.
const END_SESSION: &str = "https://id.example.test/realms/ceyx/logout";

/// The settings of the tests: the provider accepts `logout_hint` when `accepts` is true.
fn settings(accepts: bool) -> SignOutSettings {
    SignOutSettings {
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

/// The answer that redirects to `address` and clears the session cookie.
fn redirect(address: &str) -> Reply {
    let address = RedirectAddress::new(address.to_owned()).unwrap();
    Reply::new(Status::ToProviderSignOut(address), ReplyBody::Empty)
        .with_cookie(SetCookie::Clear(CookieName::Session))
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
        address.as_str(),
        "https://id.example.test/realms/ceyx/logout?client_id=ceyx-web\
         &post_logout_redirect_uri=https%3A%2F%2Fceyx.example.com%2F\
         &logout_hint=provider-session-1"
    );
    assert!(!address.as_str().contains("id_token_hint"));
}

#[test]
fn sgn_7_1_logout_hint_only_when_the_provider_accepts_it() {
    let address =
        provider_sign_out_address(END_SESSION, &settings(false), Some("provider-session-1"))
            .unwrap();
    assert!(!address.as_str().contains("logout_hint"));
    let with_query = provider_sign_out_address(
        "https://id.example.test/logout?realm=ceyx",
        &settings(true),
        None,
    )
    .unwrap();
    assert_eq!(
        with_query.as_str(),
        "https://id.example.test/logout?realm=ceyx&client_id=ceyx-web\
         &post_logout_redirect_uri=https%3A%2F%2Fceyx.example.com%2F"
    );
}

#[test]
fn con_45_6_a_valid_session_answers_303_with_logout_hint_and_clears_the_cookie() {
    let ended = SignedOut::Ended {
        sid: Some("provider-session-1".to_owned()),
    };
    let reply = sign_out_reply(Ok(ended), Some(&with_end_session()), &settings(true));
    assert_eq!(
        reply,
        redirect(
            "https://id.example.test/realms/ceyx/logout?client_id=ceyx-web\
             &post_logout_redirect_uri=https%3A%2F%2Fceyx.example.com%2F\
             &logout_hint=provider-session-1"
        )
    );
}

#[test]
fn con_45_6_an_ended_session_answers_303_without_logout_hint_and_clears_the_cookie() {
    let reply = sign_out_reply(
        Ok(SignedOut::NoSession),
        Some(&with_end_session()),
        &settings(true),
    );
    assert_eq!(
        reply,
        redirect(
            "https://id.example.test/realms/ceyx/logout?client_id=ceyx-web\
             &post_logout_redirect_uri=https%3A%2F%2Fceyx.example.com%2F"
        )
    );
}

#[test]
fn con_45_6_without_end_session_endpoint_or_discovery_it_answers_204() {
    let without = metadata(&document("")).unwrap();
    let no_content = Reply::new(Status::NoContent, ReplyBody::Empty)
        .with_cookie(SetCookie::Clear(CookieName::Session));
    let ended = || {
        Ok(SignedOut::Ended {
            sid: Some("provider-session-1".to_owned()),
        })
    };
    assert_eq!(
        sign_out_reply(ended(), Some(&without), &settings(true)),
        no_content
    );
    assert_eq!(sign_out_reply(ended(), None, &settings(true)), no_content);
    let failed = sign_out_reply(
        Err(Failure::internal()),
        Some(&with_end_session()),
        &settings(true),
    );
    assert_eq!(
        failed,
        Reply::failure(Failure::internal()).with_cookie(SetCookie::Clear(CookieName::Session))
    );
}
