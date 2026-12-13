//! The address of the client (ADM-8.3): the peer, or what a trusted proxy states; no other
//! source of that address is believed.

use std::net::IpAddr;

use super::head;
use super::serving::{send, start};
use crate::{TlsVersions, TrustedProxies};

/// The address `text`.
fn address(text: &str) -> IpAddr {
    text.parse().unwrap()
}

/// The client of a request from `peer` with the header lines `lines`, for `proxies`.
fn client(proxies: &TrustedProxies, peer: &str, lines: &[(&str, &str)]) -> IpAddr {
    proxies.client_address(address(peer), &head("GET", "/", lines))
}

#[test]
fn adm_8_3_a_client_address_sent_by_an_untrusted_peer_is_ignored() {
    let proxies = TrustedProxies::new(["10.0.0.0/8"]).unwrap();
    let forwarded = [("X-Forwarded-For", "198.51.100.7")];
    assert_eq!(
        client(&proxies, "192.0.2.1", &forwarded),
        address("192.0.2.1")
    );
    let none = TrustedProxies::default();
    assert_eq!(client(&none, "10.0.0.1", &forwarded), address("10.0.0.1"));
    for (name, value) in [
        ("Forwarded", "for=198.51.100.7"),
        ("X-Real-IP", "198.51.100.7"),
        ("True-Client-IP", "198.51.100.7"),
    ] {
        assert_eq!(
            client(&proxies, "10.0.0.1", &[(name, value)]),
            address("10.0.0.1")
        );
    }
}

#[test]
fn adm_8_3_a_trusted_proxy_states_the_client_address_read_from_the_right() {
    let proxies = TrustedProxies::new(["10.0.0.0/8", "2001:db8::/32"]).unwrap();
    let cases = [
        ("10.0.0.1", "198.51.100.7", "198.51.100.7"),
        ("10.0.0.1", "203.0.113.9, 198.51.100.7", "198.51.100.7"),
        (
            "10.0.0.1",
            "203.0.113.9, 198.51.100.7, 10.1.2.3",
            "198.51.100.7",
        ),
        ("10.0.0.1", "10.9.9.9, 10.1.2.3", "10.9.9.9"),
        (
            "10.0.0.1",
            "198.51.100.7, not-an-address, 10.1.2.3",
            "10.1.2.3",
        ),
        ("10.0.0.1", "", "10.0.0.1"),
        ("2001:db8::5", "2001:db9::7", "2001:db9::7"),
        ("::ffff:10.0.0.1", "198.51.100.7", "198.51.100.7"),
    ];
    for (peer, forwarded, expected) in cases {
        let lines = [("X-Forwarded-For", forwarded)];
        assert_eq!(
            client(&proxies, peer, &lines),
            address(expected),
            "{forwarded}"
        );
    }
    assert_eq!(client(&proxies, "10.0.0.1", &[]), address("10.0.0.1"));
    let lines = [
        ("x-forwarded-for", "203.0.113.9"),
        ("X-Forwarded-For", "198.51.100.7"),
    ];
    assert_eq!(
        client(&proxies, "10.0.0.1", &lines),
        address("198.51.100.7")
    );
}

#[test]
fn adm_8_3_the_trusted_proxies_are_networks() {
    assert!(TrustedProxies::new(["10.0.0.0/33"]).is_err());
    assert!(TrustedProxies::new(["proxy.example"]).is_err());
    let everyone = TrustedProxies::new(["0.0.0.0/0"]).unwrap();
    assert_eq!(
        client(
            &everyone,
            "192.0.2.1",
            &[("X-Forwarded-For", "198.51.100.7")]
        ),
        address("198.51.100.7")
    );
    let one = TrustedProxies::new(["192.0.2.1"]).unwrap();
    assert_eq!(
        client(&one, "192.0.2.2", &[("X-Forwarded-For", "198.51.100.7")]),
        address("192.0.2.2")
    );
}

#[tokio::test]
async fn adm_8_3_the_handler_receives_the_client_address() {
    let lines = [("X-Forwarded-For", "198.51.100.7")];
    let untrusted = start(TlsVersions::Only1_3, TrustedProxies::default()).await;
    send(untrusted.address, "GET", "/healthz", &lines, b"").await;
    let trusted = start(
        TlsVersions::Only1_3,
        TrustedProxies::new(["127.0.0.0/8"]).unwrap(),
    )
    .await;
    send(trusted.address, "GET", "/healthz", &lines, b"").await;
    assert_eq!(
        *untrusted.handler.clients.lock().unwrap(),
        [address("127.0.0.1")]
    );
    assert_eq!(
        *trusted.handler.clients.lock().unwrap(),
        [address("198.51.100.7")]
    );
}
