//! The headers of every answer (ADM-8.4) and the policy of each kind of answer (ADM-8.9),
//! read on every route of a running server and compared byte for byte.

use super::serving::{Received, send, start};
use crate::{TlsVersions, TrustedProxies};

/// The policy of the application and of every answer in JSON, as ADM-8.9 writes it.
pub(super) const APPLICATION: &str = "default-src 'none'; script-src 'self'; worker-src 'self'; style-src 'self'; style-src-attr 'unsafe-inline'; img-src 'self'; font-src 'self'; connect-src 'self'; frame-src 'self'; manifest-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'self'; object-src 'none'; require-trusted-types-for 'script'";

/// The policy of any other file, as ADM-8.9 writes it.
const FILE: &str = "default-src 'none'; frame-ancestors 'none'";

/// The six other headers of ADM-8.4, as its table writes them.
pub(super) const FIXED: [(&str, &str); 6] = [
    (
        "strict-transport-security",
        "max-age=63072000; includeSubDomains",
    ),
    ("x-content-type-options", "nosniff"),
    ("referrer-policy", "no-referrer"),
    (
        "permissions-policy",
        "accelerometer=(), camera=(), geolocation=(), gyroscope=(), magnetometer=(), microphone=(), payment=(), usb=(), fullscreen=(self), clipboard-write=(self)",
    ),
    ("cross-origin-opener-policy", "same-origin"),
    ("cross-origin-resource-policy", "same-origin"),
];

/// The headers an answer may carry besides those of ADM-8.4.
const OTHERS: [&str; 11] = [
    "connection",
    "ceyx-version",
    "ceyx-request-id",
    "cache-control",
    "ceyx-contract-version",
    "content-type",
    "content-encoding",
    "content-length",
    "location",
    "set-cookie",
    "retry-after",
];

/// Fails unless `received` carries each header of ADM-8.4 exactly once, byte for byte, with
/// the policy `policy`, and no header but those and the others an answer may carry.
fn assert_secured(received: &Received, policy: &str, case: &str) {
    assert_eq!(
        received.values("content-security-policy"),
        [policy],
        "{case}"
    );
    for (name, value) in FIXED {
        assert_eq!(received.values(name), [value], "{case}: {name}");
    }
    for (name, _) in &received.headers {
        let known = name == "content-security-policy"
            || FIXED.iter().any(|(fixed, _)| fixed == name)
            || OTHERS.contains(&name.as_str());
        assert!(known, "{case}: the header {name}");
    }
}

/// A request of the test: its method, its target, its header lines, and the policy and the
/// status of its answer.
type Case<'case> = (
    &'case str,
    &'case str,
    Vec<(&'case str, &'case str)>,
    &'case str,
    u16,
);

#[tokio::test]
async fn adm_8_4_adm_8_9_the_headers_of_every_route_byte_for_byte() {
    let server = start(TlsVersions::Only1_3, TrustedProxies::default()).await;
    let act = [("Ceyx-Request", "act")];
    let long_path = format!("/{}", "a".repeat(2_100));
    let long_header = "b".repeat(9_000);
    let cases: Vec<Case> = vec![
        ("GET", "/api/v1/document/10", act.to_vec(), APPLICATION, 200),
        (
            "GET",
            "/api/v1/document/2048",
            act.to_vec(),
            APPLICATION,
            200,
        ),
        ("GET", "/api/v1/failure", act.to_vec(), APPLICATION, 404),
        ("GET", "/api/v1/document/10", vec![], APPLICATION, 403),
        ("GET", "/assets/application.js", vec![], FILE, 200),
        ("GET", "/healthz", vec![], APPLICATION, 204),
        ("GET", "/signin", vec![], APPLICATION, 302),
        ("POST", "/signout", vec![], APPLICATION, 303),
        ("GET", "/", vec![], APPLICATION, 200),
        ("GET", "/dashboards/any", vec![], APPLICATION, 200),
        ("DELETE", "/healthz", vec![], APPLICATION, 404),
        ("GET", &long_path, vec![], APPLICATION, 414),
        (
            "GET",
            "/healthz",
            vec![("X-Long", &long_header)],
            APPLICATION,
            431,
        ),
    ];
    for (method, target, lines, policy, status) in cases {
        let received = send(server.address, method, target, &lines, b"").await;
        let case = format!("{method} {}", &target[..target.len().min(40)]);
        assert_eq!(received.status, status, "{case}");
        assert_secured(&received, policy, &case);
    }
}

/// A request that carries the version: its method, its target and its header lines.
type Carried<'case> = (&'case str, &'case str, Vec<(&'case str, &'case str)>);

#[tokio::test]
async fn adm_11_2_every_answer_of_the_api_and_the_entry_document_carry_the_version() {
    let server = start(TlsVersions::Only1_3, TrustedProxies::default()).await;
    let act = [("Ceyx-Request", "act")];
    let carried: [Carried; 6] = [
        ("GET", "/api/v1/document/10", act.to_vec()),
        ("GET", "/api/v1/failure", act.to_vec()),
        ("GET", "/api/v1/document/10", vec![]),
        ("GET", "/api/v1/nothing/here", act.to_vec()),
        ("GET", "/", vec![]),
        ("GET", "/dashboards/any", vec![]),
    ];
    for (method, target, lines) in carried {
        let received = send(server.address, method, target, &lines, b"").await;
        assert_eq!(
            received.values("ceyx-version"),
            [crate::CURRENT_VERSION.to_string()],
            "{method} {target}"
        );
    }
    for target in ["/assets/application.js", "/healthz"] {
        let received = send(server.address, "GET", target, &[], b"").await;
        assert!(received.values("ceyx-version").is_empty(), "{target}");
    }
}

#[test]
fn adm_8_9_each_kind_of_answer_has_its_policy() {
    assert_eq!(crate::ContentPolicy::Application.text(), APPLICATION);
    assert_eq!(crate::ContentPolicy::File.text(), FILE);
}
