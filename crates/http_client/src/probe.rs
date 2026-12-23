//! The call of `ceyx probe` (REL-4.2): whether the server at an address of this machine is ready.
//! It accepts any certificate, since it sends nothing, reads only a status and calls the machine
//! it runs on; so its client is a type of its own that can ask nothing else.

use std::net::SocketAddr;
use std::sync::Arc;

use ceyx_clock_and_randomness::Clock;
use ceyx_contracts::error::Failure;
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::CryptoProvider;
use rustls::crypto::aws_lc_rs::default_provider;
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{ClientConfig, DigitallySignedStruct, SignatureScheme};

use crate::call::OutboundCall;
use crate::client::HttpClient;
use crate::request::{Method, OutboundRequest};

/// The path of "ready" (ADM-6.1), which answers with a status alone.
const READY_PATH: &str = "/readyz";

/// The most bytes of the answer read: "ready" has no body.
const MOST_ANSWER_BYTES: u64 = 1_024;

/// The status of "ready" (ADM-6.1).
const READY: u16 = 200;

/// The client of `ceyx probe`.
pub struct ProbeClient(HttpClient);

impl ProbeClient {
    /// The client, whose call counts its limit on `clock`.
    ///
    /// # Errors
    ///
    /// `CYX_INTERNAL` when TLS cannot start.
    pub fn new(clock: Arc<dyn Clock>) -> Result<Self, Failure> {
        let provider = Arc::new(default_provider());
        let settings = ClientConfig::builder_with_provider(Arc::clone(&provider))
            .with_safe_default_protocol_versions()
            .map_err(|_| Failure::internal())?
            .dangerous()
            .with_custom_certificate_verifier(Arc::new(AnyCertificate(provider)))
            .with_no_client_auth();
        Ok(Self(HttpClient::of_settings(clock, settings)))
    }

    /// Whether the server at `address` answers "ready" (ADM-6.1) in time. Any other answer, and
    /// none, is not ready.
    pub async fn is_ready(&self, address: SocketAddr) -> bool {
        let asked = format!("https://{address}{READY_PATH}");
        let Ok(request) = OutboundRequest::new(Method::Get, &asked, MOST_ANSWER_BYTES) else {
            return false;
        };
        let answer = self.0.send(OutboundCall::Probe, request).await;
        answer.is_ok_and(|answer| answer.status() == READY)
    }
}

/// Accepts every certificate (REL-4.2).
#[derive(Debug)]
struct AnyCertificate(Arc<CryptoProvider>);

impl ServerCertVerifier for AnyCertificate {
    fn verify_server_cert(
        &self,
        _end_entity: &CertificateDer<'_>,
        _intermediates: &[CertificateDer<'_>],
        _server_name: &ServerName<'_>,
        _stapled: &[u8],
        _now: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        Ok(ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        _message: &[u8],
        _certificate: &CertificateDer<'_>,
        _signed: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        Ok(HandshakeSignatureValid::assertion())
    }

    fn verify_tls13_signature(
        &self,
        _message: &[u8],
        _certificate: &CertificateDer<'_>,
        _signed: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        Ok(HandshakeSignatureValid::assertion())
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.0.signature_verification_algorithms.supported_schemes()
    }
}
