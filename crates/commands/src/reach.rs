//! What a command reaches the world through once its secrets are read: its ports, and the client
//! of its calls, which trusts the authorities of the configuration (REL-3.3).

use std::sync::Arc;

use ceyx_configuration::{Finding, TrustedAuthorities};
use ceyx_contracts::error::Failure;
use ceyx_http_client::{ClientRefusal, HttpClient};
use ceyx_sign_in::attempt::ProviderCalls;

use crate::ports::Ports;

/// The ports of a command and the client of its calls.
pub(crate) struct Reach<'run, 'lookup> {
    /// The ports.
    pub(crate) ports: &'run Ports<'lookup>,
    /// The client; `None` when none can be built.
    http: Option<HttpClient>,
}

impl<'run, 'lookup> Reach<'run, 'lookup> {
    /// The reach of a command with `ports` whose calls trust `authorities` besides the
    /// authorities of the platform.
    ///
    /// # Errors
    ///
    /// The finding of the step `secrets` when a certificate of `authorities` cannot be trusted.
    pub(crate) fn trusting(
        ports: &'run Ports<'lookup>,
        authorities: &TrustedAuthorities,
    ) -> Result<Self, Finding> {
        match HttpClient::trusting(Arc::clone(&ports.clock), authorities) {
            Ok(client) => Ok(Self {
                ports,
                http: Some(client),
            }),
            Err(ClientRefusal::NotBuilt) => Ok(Self { ports, http: None }),
            Err(ClientRefusal::AuthorityRefused) => Err(TrustedAuthorities::refused()),
        }
    }

    /// The reach of a command with `ports` whose calls trust only the authorities of the platform.
    pub(crate) fn of_the_platform(ports: &'run Ports<'lookup>) -> Self {
        Self {
            ports,
            http: HttpClient::new(Arc::clone(&ports.clock)).ok(),
        }
    }

    /// The client of the calls to the store.
    ///
    /// # Errors
    ///
    /// `CYX_INTERNAL` when none can be built.
    pub(crate) fn http(&self) -> Result<Arc<HttpClient>, Failure> {
        self.http
            .clone()
            .map(Arc::new)
            .ok_or_else(Failure::internal)
    }

    /// The calls to the identity provider, or `None` when no client can be built.
    pub(crate) fn provider(&self) -> Option<Arc<dyn ProviderCalls>> {
        self.http.clone().map(self.ports.identity_provider)
    }
}
