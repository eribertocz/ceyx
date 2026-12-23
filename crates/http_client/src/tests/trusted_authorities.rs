//! The authorities of `server.trusted_authorities`, trusted besides those of the platform in
//! every call of the door, those of OTLP included (REL-3.3).

use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::Path;
use std::sync::Arc;

use ceyx_clock_and_randomness::{ManualClock, WallTime};
use ceyx_configuration::{
    KeyDefault, KeyPath, KeySpec, Registry, SecretSource, TrustedAuthorities, ValueKind, read,
    read_trusted_authorities,
};
use ceyx_telemetry::{OtlpSendFailure, OtlpSender};
use rustls::crypto::aws_lc_rs::default_provider;
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, PrivateKeyDer};
use rustls::{ServerConfig, ServerConnection, StreamOwned};

use super::pki::{AUTHORITY, CERTIFICATE, KEY};
use crate::{ClientRefusal, HttpClient, Method, OutboundCall, OutboundFailure, OutboundRequest};

/// The file of authorities of the tests.
struct File(String);

impl SecretSource for File {
    fn read_file(&self, _path: &Path) -> Option<Vec<u8>> {
        Some(self.0.clone().into_bytes())
    }

    fn read_variable(&self, _name: &str) -> Option<String> {
        None
    }
}

/// The authorities of a configuration whose `server.trusted_authorities` names a file holding
/// `pem`.
fn authorities(pem: &str) -> TrustedAuthorities {
    let registry = Registry::new(
        vec![KeySpec {
            path: KeyPath::parse("server.trusted_authorities").expect("a key"),
            kind: ValueKind::Path,
            default: KeyDefault::Optional,
        }],
        Vec::new(),
    )
    .expect("a registry");
    let path = if cfg!(windows) {
        "C:\\ca.pem"
    } else {
        "/ca.pem"
    };
    let text = format!("[server]\ntrusted_authorities = '{path}'\n");
    let configuration = read(&text, &registry).expect("valid");
    read_trusted_authorities(&configuration, &File(pem.to_owned())).expect("authorities")
}

/// The client that trusts `authorities` besides those of the platform.
fn trusting(authorities: &TrustedAuthorities) -> Result<HttpClient, ClientRefusal> {
    let clock = ManualClock::new(WallTime::from_unix_nanoseconds(0));
    HttpClient::trusting(Arc::new(clock), authorities)
}

/// Starts a neighbor that serves TLS with [`CERTIFICATE`] and answers 200 to each request;
/// gives its address, `https://localhost:<port>`.
fn tls_neighbor() -> String {
    let certificate = CertificateDer::from_pem_slice(CERTIFICATE.as_bytes()).expect("PEM");
    let key = PrivateKeyDer::from_pem_slice(KEY.as_bytes()).expect("PEM");
    let settings = ServerConfig::builder_with_provider(Arc::new(default_provider()))
        .with_safe_default_protocol_versions()
        .expect("versions")
        .with_no_client_auth()
        .with_single_cert(vec![certificate], key)
        .expect("the key of the certificate");
    let settings = Arc::new(settings);
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().expect("address").port();
    std::thread::spawn(move || {
        while let Ok((stream, _)) = listener.accept() {
            let connection = ServerConnection::new(Arc::clone(&settings)).expect("connection");
            let mut stream = StreamOwned::new(connection, stream);
            let mut request = [0_u8; 4_096];
            // A client that does not trust the certificate ends the connection here.
            if stream.read(&mut request).is_ok_and(|read| read > 0) {
                let answer = b"HTTP/1.1 200 OK\r\ncontent-length: 2\r\nconnection: close\r\n\r\nok";
                stream.write_all(answer).expect("write");
                stream.flush().expect("flush");
            }
        }
    });
    format!("https://localhost:{port}")
}

/// The status `client` is answered by the neighbor at `address`.
async fn status(client: &HttpClient, address: &str) -> Result<u16, OutboundFailure> {
    let request = OutboundRequest::new(Method::Get, address, 1_024).expect("a request");
    client
        .send(OutboundCall::IdentityProvider, request)
        .await
        .map(|answer| answer.status())
}

#[tokio::test]
async fn rel_3_3_test_case_9_a_neighbor_signed_by_a_trusted_authority_is_called() {
    let address = tls_neighbor();
    let client = trusting(&authorities(AUTHORITY)).expect("a client");
    assert_eq!(status(&client, &address).await, Ok(200));
}

#[tokio::test]
async fn rel_3_3_test_case_9_without_the_key_the_same_neighbor_is_unreachable() {
    let address = tls_neighbor();
    let client = trusting(&TrustedAuthorities::default()).expect("a client");
    let refused = Err(OutboundFailure::Unreachable);
    assert_eq!(status(&client, &address).await, refused);
}

#[tokio::test]
async fn rel_3_3_the_calls_of_otlp_trust_the_same_authorities() {
    let address = format!("{}/v1/logs", tls_neighbor());
    let trusted = trusting(&authorities(AUTHORITY)).expect("a client");
    let sent = OtlpSender::send(&trusted, address.clone(), Vec::new()).await;
    assert_eq!(sent, Ok(200));
    let not_trusted = trusting(&TrustedAuthorities::default()).expect("a client");
    let sent = OtlpSender::send(&not_trusted, address, Vec::new()).await;
    assert_eq!(sent, Err(OtlpSendFailure));
}

#[test]
fn rel_3_3_a_certificate_that_is_not_one_is_never_left_out_in_silence() {
    // A `CERTIFICATE` block whose content is one empty DER sequence: Configuration reads its
    // form, and only TLS knows it is no certificate.
    let empty = "-----BEGIN CERTIFICATE-----\nMAA=\n-----END CERTIFICATE-----\n";
    let refused = trusting(&authorities(&format!("{AUTHORITY}{empty}")));
    assert_eq!(refused.err(), Some(ClientRefusal::AuthorityRefused));
}
