//! TLS 1.3, and 1.2 only by configuration (ADM-8.3); HTTP/2 and HTTP/1.1 over TLS, and
//! nothing without it (CON-26.2).

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio_rustls::rustls::ProtocolVersion;
use tokio_rustls::rustls::version::{TLS12, TLS13};

use super::serving::{connect, send, start};
use crate::{TlsVersions, TrustedProxies};

/// The preface of an HTTP/2 client, then an empty SETTINGS frame (RFC 9113, 3.4, 6.5).
pub(super) const HTTP_2_PREFACE: &[u8] =
    b"PRI * HTTP/2.0\r\n\r\nSM\r\n\r\n\x00\x00\x00\x04\x00\x00\x00\x00\x00";

/// The type of a HEADERS frame (RFC 9113, 6.2).
pub(super) const HEADERS_FRAME: u8 = 1;

/// The type of a SETTINGS frame (RFC 9113, 6.5).
const SETTINGS_FRAME: u8 = 4;

/// The HEADERS frame of `GET /healthz` on the stream `stream_id`, ending the stream, in HPACK without
/// Huffman coding (RFC 7541): `:method GET`, `:scheme https`, `:path /healthz`, `:authority`.
pub(super) fn healthz_headers_frame(stream_id: u32) -> Vec<u8> {
    let mut block = vec![0x82, 0x87, 0x04, 8];
    block.extend_from_slice(b"/healthz");
    block.extend_from_slice(&[0x01, 12]);
    block.extend_from_slice(b"ceyx.example");
    let length = u8::try_from(block.len()).unwrap();
    let mut frame = vec![0, 0, length, HEADERS_FRAME, 0x05];
    frame.extend_from_slice(&stream_id.to_be_bytes());
    frame.extend_from_slice(&block);
    frame
}

/// The next frame of `stream`: its type, its stream and its payload.
pub(super) async fn next_frame<S: AsyncReadExt + Unpin>(stream: &mut S) -> (u8, u32, Vec<u8>) {
    let mut header = [0; 9];
    stream.read_exact(&mut header).await.unwrap();
    let length =
        usize::from(header[0]) << 16 | usize::from(header[1]) << 8 | usize::from(header[2]);
    let stream_id = u32::from_be_bytes([header[5] & 0x7f, header[6], header[7], header[8]]);
    let mut payload = vec![0; length];
    stream.read_exact(&mut payload).await.unwrap();
    (header[3], stream_id, payload)
}

#[tokio::test]
async fn con_26_2_http_2_over_tls_when_the_client_chooses_it() {
    let server = start(TlsVersions::Only1_3, TrustedProxies::default()).await;
    let mut stream = connect(server.address, &[&TLS13], &[b"h2", b"http/1.1"])
        .await
        .unwrap();
    assert_eq!(stream.get_ref().1.alpn_protocol(), Some(&b"h2"[..]));
    stream.write_all(HTTP_2_PREFACE).await.unwrap();
    stream.write_all(&healthz_headers_frame(1)).await.unwrap();
    let (kind, _, _) = next_frame(&mut stream).await;
    assert_eq!(kind, SETTINGS_FRAME);
    let answer = loop {
        let (kind, stream_id, payload) = next_frame(&mut stream).await;
        if kind == HEADERS_FRAME && stream_id == 1 {
            break payload;
        }
    };
    assert_eq!(
        answer[0], 0x89,
        "`:status 204`, the static entry 9 of HPACK"
    );
}

#[tokio::test]
async fn con_26_2_http_over_tls_without_version_two_when_the_client_does_not_offer_it() {
    let server = start(TlsVersions::Only1_3, TrustedProxies::default()).await;
    for protocols in [&[&b"http/1.1"[..]][..], &[]] {
        let stream = connect(server.address, &[&TLS13], protocols).await.unwrap();
        let chosen = stream.get_ref().1.alpn_protocol().map(<[u8]>::to_vec);
        assert_eq!(
            chosen,
            (!protocols.is_empty()).then(|| b"http/1.1".to_vec())
        );
    }
    let received = send(server.address, "GET", "/healthz", &[], b"").await;
    assert_eq!(received.status, 204);
}

#[tokio::test]
async fn con_26_2_nothing_is_served_without_tls() {
    let server = start(TlsVersions::Only1_3, TrustedProxies::default()).await;
    let mut stream = TcpStream::connect(server.address).await.unwrap();
    stream
        .write_all(b"GET /healthz HTTP/1.1\r\nHost: ceyx.example\r\n\r\n")
        .await
        .unwrap();
    let mut received = Vec::new();
    let _ = stream.read_to_end(&mut received).await;
    assert!(!received.starts_with(b"HTTP/"));
}

#[tokio::test]
async fn adm_8_3_the_newest_tls_only_unless_the_configuration_allows_the_older() {
    let only = start(TlsVersions::Only1_3, TrustedProxies::default()).await;
    assert!(connect(only.address, &[&TLS12], &[]).await.is_err());
    let stream = connect(only.address, &[&TLS13, &TLS12], &[]).await.unwrap();
    assert_eq!(
        stream.get_ref().1.protocol_version(),
        Some(ProtocolVersion::TLSv1_3)
    );
    let also = start(TlsVersions::Also1_2, TrustedProxies::default()).await;
    let stream = connect(also.address, &[&TLS12], &[]).await.unwrap();
    assert_eq!(
        stream.get_ref().1.protocol_version(),
        Some(ProtocolVersion::TLSv1_2)
    );
    let stream = connect(also.address, &[&TLS13, &TLS12], &[]).await.unwrap();
    assert_eq!(
        stream.get_ref().1.protocol_version(),
        Some(ProtocolVersion::TLSv1_3)
    );
}
