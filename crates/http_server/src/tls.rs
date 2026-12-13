//! The TLS of inbound connections (ADM-8.3, CON-26.2): TLS 1.3, and also 1.2 when the
//! configuration allows it; HTTP/2 and HTTP/1.1 offered by ALPN.

use std::sync::Arc;

use ceyx_contracts::error::Failure;
use tokio_rustls::rustls::crypto::aws_lc_rs::default_provider;
use tokio_rustls::rustls::pki_types::pem::PemObject;
use tokio_rustls::rustls::pki_types::{CertificateDer, PrivateKeyDer};
use tokio_rustls::rustls::version::{TLS12, TLS13};
use tokio_rustls::rustls::{ServerConfig, SupportedProtocolVersion};

/// The ALPN name of HTTP/2.
pub(crate) const HTTP_2: &[u8] = b"h2";

/// The ALPN name of HTTP/1.1.
const HTTP_1_1: &[u8] = b"http/1.1";

/// TLS 1.3 alone.
static ONLY_1_3: [&SupportedProtocolVersion; 1] = [&TLS13];

/// TLS 1.3, then TLS 1.2.
static ALSO_1_2: [&SupportedProtocolVersion; 2] = [&TLS13, &TLS12];

/// The versions of TLS a server accepts (ADM-8.3, CFG-2.12).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TlsVersions {
    /// TLS 1.3 only: the default.
    Only1_3,
    /// TLS 1.3 and TLS 1.2: `server.tls_1_2` is true.
    Also1_2,
}

impl TlsVersions {
    /// The versions, newest first.
    fn versions(self) -> &'static [&'static SupportedProtocolVersion] {
        match self {
            Self::Only1_3 => &ONLY_1_3,
            Self::Also1_2 => &ALSO_1_2,
        }
    }
}

/// The TLS settings of a server whose certificate chain is the PEM `certificate` and whose
/// key is the PEM `key`, accepting `versions`, offering HTTP/2 and then HTTP/1.1. The library
/// uses the provider `aws-lc-rs` only (ENG-7.2).
///
/// # Errors
///
/// `CYX_INTERNAL` when the chain or the key cannot be read, or the key is not the key of the
/// first certificate: the step `secrets` and Crypto refuse both before a server is built
/// (CFG-2.14).
pub(crate) fn tls_settings(
    certificate: &[u8],
    key: &[u8],
    versions: TlsVersions,
) -> Result<Arc<ServerConfig>, Failure> {
    let chain = CertificateDer::pem_slice_iter(certificate)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| Failure::internal())?;
    let key = PrivateKeyDer::from_pem_slice(key).map_err(|_| Failure::internal())?;
    let mut settings = ServerConfig::builder_with_provider(Arc::new(default_provider()))
        .with_protocol_versions(versions.versions())
        .map_err(|_| Failure::internal())?
        .with_no_client_auth()
        .with_single_cert(chain, key)
        .map_err(|_| Failure::internal())?;
    settings.alpn_protocols = vec![HTTP_2.to_vec(), HTTP_1_1.to_vec()];
    Ok(Arc::new(settings))
}
