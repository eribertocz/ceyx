//! Compression (CON-29.8, ADM-8.12): gzip of a JSON answer of 1 KiB or more when the caller
//! accepts it, and a file in the coding of the build the caller prefers.

use std::io::Read;

use flate2::read::GzDecoder;

use super::head;
use super::serving::{FILE_BROTLI, FILE_BYTES, FILE_GZIP, document_of, send, start};
use crate::{AcceptedCodings, ContentCoding, TlsVersions, TrustedProxies};

/// The bytes of the gzip stream `bytes`, decompressed.
fn gunzip(bytes: &[u8]) -> Vec<u8> {
    let mut decompressed = Vec::new();
    GzDecoder::new(bytes)
        .read_to_end(&mut decompressed)
        .unwrap();
    decompressed
}

/// What `Accept-Encoding: value` accepts.
fn accepted(value: &str) -> AcceptedCodings {
    AcceptedCodings::of(&head("GET", "/", &[("Accept-Encoding", value)]))
}

#[tokio::test]
async fn con_29_8_adm_8_12_a_json_answer_of_1_kib_or_more_is_gzip_when_the_caller_accepts_it() {
    let server = start(TlsVersions::Only1_3, TrustedProxies::default()).await;
    let cases = [
        (1_024, Some("gzip"), true),
        (2_048, Some("br, gzip"), true),
        (2_048, Some("*"), true),
        (2_048, Some("x-gzip"), true),
        (2_048, Some("GZIP;Q=0.5"), true),
        (1_023, Some("gzip"), false),
        (2_048, None, false),
        (2_048, Some("br"), false),
        (2_048, Some("gzip;q=0"), false),
        (2_048, Some("*, gzip;q=0"), false),
        (2_048, Some("identity"), false),
    ];
    for (size, accept, compressed) in cases {
        let mut lines = vec![("Ceyx-Request", "act")];
        lines.extend(accept.map(|value| ("Accept-Encoding", value)));
        let target = format!("/api/v1/document/{size}");
        let received = send(server.address, "GET", &target, &lines, b"").await;
        assert_eq!(received.status, 200);
        assert_eq!(received.values("content-type"), ["application/json"]);
        let case = format!("{size} {accept:?}");
        if compressed {
            assert_eq!(received.values("content-encoding"), ["gzip"], "{case}");
            assert_eq!(gunzip(&received.body), document_of(size), "{case}");
        } else {
            assert!(received.values("content-encoding").is_empty(), "{case}");
            assert_eq!(received.body, document_of(size), "{case}");
        }
    }
}

#[tokio::test]
async fn adm_8_12_con_29_8_a_file_in_the_coding_of_the_build_the_caller_prefers() {
    let server = start(TlsVersions::Only1_3, TrustedProxies::default()).await;
    let cases = [
        (Some("br, gzip"), Some("br"), FILE_BROTLI),
        (Some("gzip, br"), Some("br"), FILE_BROTLI),
        (Some("gzip"), Some("gzip"), FILE_GZIP),
        (Some("gzip;q=1, br;q=0.5"), Some("gzip"), FILE_GZIP),
        (Some("br;q=0, gzip"), Some("gzip"), FILE_GZIP),
        (Some("br"), Some("br"), FILE_BROTLI),
        (Some("identity"), None, FILE_BYTES),
        (None, None, FILE_BYTES),
    ];
    for (accept, coding, bytes) in cases {
        let lines: Vec<_> = accept
            .map(|value| ("Accept-Encoding", value))
            .into_iter()
            .collect();
        let received = send(server.address, "GET", "/assets/application.js", &lines, b"").await;
        let expected: Vec<&str> = coding.into_iter().collect();
        assert_eq!(received.values("content-encoding"), expected, "{accept:?}");
        assert_eq!(received.body, bytes, "{accept:?}");
        assert_eq!(received.values("content-type"), ["text/javascript"]);
    }
}

#[test]
fn con_29_8_the_weights_of_accept_encoding_follow_rfc_9110() {
    let gzip = ContentCoding::Gzip;
    for value in [
        "gzip;q=1",
        "gzip;q=1.000",
        "gzip; q=0.001",
        "gzip;q=0.5",
        "gzip ; q=0.25",
    ] {
        assert!(accepted(value).accepts(gzip), "{value}");
    }
    for value in [
        "gzip;q=0",
        "gzip;q=0.000",
        "gzip;q=1.5",
        "gzip;q=1.001",
        "gzip;q=0.0001",
        "gzip;q=2",
        "gzip;q=",
        "gzip;q=.5",
        "deflate",
        "",
    ] {
        assert!(!accepted(value).accepts(gzip), "{value}");
    }
    let lines = [
        ("Accept-Encoding", "br;q=0.3"),
        ("accept-encoding", "gzip;q=0.6"),
    ];
    let both = AcceptedCodings::of(&head("GET", "/", &lines));
    let available = [ContentCoding::Brotli, ContentCoding::Gzip];
    assert_eq!(both.choose(&available), Some(gzip));
    assert_eq!(
        both.choose(&[ContentCoding::Brotli]),
        Some(ContentCoding::Brotli)
    );
    assert_eq!(accepted("identity").choose(&available), None);
}

#[test]
fn con_29_8_the_same_json_gives_the_same_compressed_bytes() {
    let document = document_of(4_096);
    let first = crate::encoding::json_body(document.clone(), accepted("gzip")).unwrap();
    let second = crate::encoding::json_body(document, accepted("gzip")).unwrap();
    assert_eq!(first, second);
    assert_eq!(
        &first.0[4..10],
        &[0, 0, 0, 0, 0, 255][..],
        "no time; no system"
    );
}
