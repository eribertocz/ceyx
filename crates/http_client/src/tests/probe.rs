//! The client of `ceyx probe` (REL-4.2): it accepts any certificate, asks `/readyz` alone and is
//! passed only by 200.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use ceyx_clock_and_randomness::{ManualClock, WallTime};
use rustls::crypto::aws_lc_rs::default_provider;
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, PrivateKeyDer};
use rustls::version::{TLS12, TLS13};
use rustls::{ServerConfig, ServerConnection, StreamOwned, SupportedProtocolVersion};

use super::pki::{CERTIFICATE, KEY};
use crate::ProbeClient;

/// The client of the probe, on a clock that never moves.
fn probe_client() -> (Arc<ManualClock>, ProbeClient) {
    let clock = Arc::new(ManualClock::new(WallTime::from_unix_nanoseconds(0)));
    let client = ProbeClient::new(Arc::clone(&clock) as _).unwrap();
    (clock, client)
}

/// Starts a neighbor that serves one connection over `version` with a certificate no platform
/// trusts, whose name is not its address, and answers `status`; gives its address and what it is
/// asked.
fn neighbor(
    version: &'static SupportedProtocolVersion,
    status: &'static str,
) -> (SocketAddr, Receiver<String>) {
    let certificate = CertificateDer::from_pem_slice(CERTIFICATE.as_bytes()).unwrap();
    let key = PrivateKeyDer::from_pem_slice(KEY.as_bytes()).unwrap();
    let settings = ServerConfig::builder_with_provider(Arc::new(default_provider()))
        .with_protocol_versions(&[version])
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(vec![certificate], key)
        .unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let (sender, asked) = channel();
    std::thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        let connection = ServerConnection::new(Arc::new(settings)).unwrap();
        let mut stream = StreamOwned::new(connection, stream);
        let mut request = [0_u8; 4_096];
        let read = stream.read(&mut request).unwrap();
        let answer = format!("HTTP/1.1 {status}\r\ncontent-length: 0\r\nconnection: close\r\n\r\n");
        stream.write_all(answer.as_bytes()).unwrap();
        stream.flush().unwrap();
        let text = String::from_utf8_lossy(&request[..read]).into_owned();
        sender.send(text).unwrap();
    });
    (address, asked)
}

#[tokio::test]
async fn rel_4_2_any_certificate_is_accepted_and_only_200_is_ready() {
    for (version, status, ready) in [
        (&TLS13, "200 OK", true),
        (&TLS12, "200 OK", true),
        (&TLS13, "204 No Content", false),
        (&TLS13, "302 Found\r\nlocation: /healthz", false),
        (&TLS13, "503 Service Unavailable", false),
    ] {
        let (address, asked) = neighbor(version, status);
        let (_clock, client) = probe_client();
        assert_eq!(client.is_ready(address).await, ready, "{status}");
        let request = asked.recv_timeout(Duration::from_secs(5)).unwrap();
        assert!(request.starts_with("GET /readyz HTTP/1.1\r\n"), "{request}");
        assert!(request.ends_with("\r\n\r\n"), "no body: {request}");
    }
}

#[tokio::test]
async fn rel_4_2_a_server_that_never_answers_is_not_ready_after_4_seconds() {
    let silent = TcpListener::bind("127.0.0.1:0").unwrap();
    let (clock, client) = probe_client();
    let asking = client.is_ready(silent.local_addr().unwrap());
    let mut asking = std::pin::pin!(asking);
    tokio::select! {
        biased;
        _ = &mut asking => panic!("nothing answered"),
        () = tokio::task::yield_now() => {}
    }
    clock.advance(Duration::from_secs(4));
    assert!(!asking.await);
}

#[tokio::test]
async fn rel_4_2_an_address_nothing_listens_at_is_not_ready() {
    let taken = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = taken.local_addr().unwrap();
    drop(taken);
    let (_clock, client) = probe_client();
    assert!(!client.is_ready(address).await);
}
