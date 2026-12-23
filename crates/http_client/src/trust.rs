//! The authorities a client trusts: those of the platform and those of
//! `server.trusted_authorities` (REL-3.3).

use std::sync::Arc;

use ceyx_configuration::TrustedAuthorities;
use rustls::crypto::aws_lc_rs::default_provider;
use rustls::pki_types::CertificateDer;
use rustls::{ClientConfig, RootCertStore};

/// Why no client can be built. It is not a code: the caller turns it into its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClientRefusal {
    /// A certificate of `server.trusted_authorities` is not one of an authority TLS can trust.
    AuthorityRefused,
    /// There is no authority to trust, neither of the platform nor configured, or TLS cannot
    /// start.
    NotBuilt,
}

/// The TLS of outbound calls: 1.2 and 1.3, trusting the authorities of the platform and, besides,
/// `authorities`. A certificate of the platform that TLS cannot read is left out: the platform is
/// not what the administrator of Ceyx writes.
///
/// # Errors
///
/// [`ClientRefusal::AuthorityRefused`] when a certificate of `authorities` cannot be trusted;
/// [`ClientRefusal::NotBuilt`] when none is left or TLS cannot start.
pub(crate) fn tls_settings(
    authorities: &TrustedAuthorities,
) -> Result<ClientConfig, ClientRefusal> {
    let mut trusted = RootCertStore::empty();
    trusted.add_parsable_certificates(rustls_native_certs::load_native_certs().certs);
    for certificate in authorities.certificates() {
        trusted
            .add(CertificateDer::from(certificate))
            .map_err(|_| ClientRefusal::AuthorityRefused)?;
    }
    if trusted.is_empty() {
        return Err(ClientRefusal::NotBuilt);
    }
    ClientConfig::builder_with_provider(Arc::new(default_provider()))
        .with_safe_default_protocol_versions()
        .map(|settings| {
            settings
                .with_root_certificates(trusted)
                .with_no_client_auth()
        })
        .map_err(|_| ClientRefusal::NotBuilt)
}
