//! The cookies Ceyx sets, with their attributes, and no other (ADM-8.5).

use ceyx_clock_and_randomness::ScriptedRandomness;

use super::head;
use super::serving::{send, start};
use crate::{CookieName, CookieValue, SetCookie, TlsVersions, TrustedProxies, request_cookie};

/// The text of a value of 32 bytes of 7.
const SEVENS: &str = "0707070707070707070707070707070707070707070707070707070707070707";

/// A value of 32 random bytes `byte`.
fn value_of(byte: u8) -> CookieValue {
    CookieValue::new(&ScriptedRandomness::new(vec![byte; 32])).unwrap()
}

#[test]
fn adm_8_5_the_session_cookie_is_secure_http_only_strict_on_the_root_without_domain() {
    let line = SetCookie::Set(CookieName::Session, value_of(7)).header_value();
    assert_eq!(
        line,
        format!("__Host-Http-ceyx-session={SEVENS}; Path=/; Secure; HttpOnly; SameSite=Strict")
    );
    assert!(!line.contains("Domain"));
}

#[test]
fn adm_8_5_the_sign_in_cookie_is_lax_and_lives_10_minutes() {
    let line = SetCookie::Set(CookieName::SignInAttempt, value_of(7)).header_value();
    assert_eq!(
        line,
        format!("__Host-ceyx-signin={SEVENS}; Path=/; Secure; HttpOnly; SameSite=Lax; Max-Age=600")
    );
}

#[test]
fn adm_8_5_a_cleared_cookie_is_empty_with_a_life_of_0() {
    assert_eq!(
        SetCookie::Clear(CookieName::Session).header_value(),
        "__Host-Http-ceyx-session=; Path=/; Secure; HttpOnly; SameSite=Strict; Max-Age=0"
    );
    assert_eq!(
        SetCookie::Clear(CookieName::SignInAttempt).header_value(),
        "__Host-ceyx-signin=; Path=/; Secure; HttpOnly; SameSite=Lax; Max-Age=0"
    );
}

#[test]
fn adm_8_5_a_value_is_256_random_bits_and_is_never_printed() {
    let randomness = ScriptedRandomness::new((0..32).collect());
    let value = CookieValue::new(&randomness).unwrap();
    let expected: Vec<u8> = (0..32).collect();
    assert_eq!(value.bits().as_slice(), expected.as_slice());
    assert_eq!(format!("{value:?}"), "CookieValue(..)");
    assert!(CookieValue::new(&ScriptedRandomness::new(vec![1; 31])).is_err());
}

#[test]
fn adm_8_5_only_a_value_ceyx_could_have_set_is_read_from_a_request() {
    let session = CookieName::Session;
    let line = format!("other=1; __Host-Http-ceyx-session={SEVENS}");
    let found = request_cookie(&head("GET", "/", &[("Cookie", &line)]), session);
    assert_eq!(found, Some(value_of(7)));
    let lines = [
        ("cookie", "a=b"),
        ("cookie", &format!("__Host-ceyx-signin={SEVENS}")),
    ];
    let found = request_cookie(&head("GET", "/", &lines), CookieName::SignInAttempt);
    assert_eq!(found, Some(value_of(7)));
    let upper = SEVENS.replace('7', "A");
    for line in [
        String::new(),
        "__Host-Http-ceyx-session=".to_owned(),
        format!("__Host-Http-ceyx-session={}", &SEVENS[..62]),
        format!("__Host-Http-ceyx-session={upper}"),
        format!("__Host-Http-ceyx-session={SEVENS}; __Host-Http-ceyx-session={SEVENS}"),
        format!("ceyx-session={SEVENS}"),
        format!("__Host-ceyx-signin={SEVENS}"),
    ] {
        let found = request_cookie(&head("GET", "/", &[("Cookie", &line)]), session);
        assert_eq!(found, None, "{line}");
    }
}

#[tokio::test]
async fn adm_8_5_the_cookies_of_a_running_server() {
    let server = start(TlsVersions::Only1_3, TrustedProxies::default()).await;
    let received = send(server.address, "GET", "/signin", &[], b"").await;
    assert_eq!(
        received.values("set-cookie"),
        [format!(
            "__Host-ceyx-signin={SEVENS}; Path=/; Secure; HttpOnly; SameSite=Lax; Max-Age=600"
        )]
    );
    let received = send(server.address, "POST", "/signout", &[], b"").await;
    assert_eq!(
        received.values("set-cookie"),
        ["__Host-Http-ceyx-session=; Path=/; Secure; HttpOnly; SameSite=Strict; Max-Age=0"]
    );
    let received = send(server.address, "GET", "/healthz", &[], b"").await;
    assert!(received.values("set-cookie").is_empty());
}
