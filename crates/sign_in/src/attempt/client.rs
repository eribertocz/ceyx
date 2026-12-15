//! Ceyx as a confidential client of the provider (SGN-1.1, SGN-2.3, SGN-2.12): its identifier
//! and how it proves itself on each request to the token and pushed authorization endpoints.

use std::fmt;

use ceyx_clock_and_randomness::{Clock, Randomness};
use ceyx_contracts::error::Failure;
use ceyx_crypto::{ClientKey, client_assertion};
use ceyx_http_client::Method;

use super::encoding::{base64, form, form_component};
use super::provider::ProviderRequest;
use super::values::SecretText;

/// The type of a client assertion (RFC 7523 section 2.2).
const ASSERTION_TYPE: &str = "urn:ietf:params:oauth:client-assertion-type:jwt-bearer";

/// The media type of a form body.
const FORM_TYPE: &[u8] = b"application/x-www-form-urlencoded";

/// How Ceyx proves itself to the provider (SGN-2.3). Its `Debug` shows only which.
pub enum ClientProof {
    /// A client secret, read from a file or the environment, sent with the `Basic` scheme
    /// (`client_secret_basic`).
    Secret(SecretText),
    /// A private key, which signs a new client assertion for each request
    /// (`private_key_jwt`, SGN-2.12).
    Key(ClientKey),
}

impl fmt::Debug for ClientProof {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Secret(_) => "ClientProof::Secret(..)",
            Self::Key(_) => "ClientProof::Key(..)",
        })
    }
}

/// Ceyx as a client of the provider: its client identifier and its proof (SGN-1.1).
#[derive(Debug)]
pub struct ClientIdentity {
    /// The client identifier.
    client_id: String,
    /// The proof.
    proof: ClientProof,
}

impl ClientIdentity {
    /// The client `client_id` that proves itself with `proof`.
    #[must_use]
    pub const fn new(client_id: String, proof: ClientProof) -> Self {
        Self { client_id, proof }
    }

    /// The client identifier.
    #[must_use]
    pub fn client_id(&self) -> &str {
        &self.client_id
    }

    /// A `POST` of the form `pairs` to `endpoint`, proved by this client (SGN-1.1). A secret
    /// goes in the `Authorization` header (RFC 6749 section 2.3.1); a key adds
    /// `client_assertion_type` and a new `client_assertion` whose `aud` is `token_endpoint`
    /// (SGN-2.12, RFC 9126 section 2).
    ///
    /// # Errors
    ///
    /// Those of [`client_assertion`].
    pub(crate) fn form_request(
        &self,
        endpoint: &str,
        token_endpoint: &str,
        pairs: &[(&str, &str)],
        ports: (&dyn Clock, &dyn Randomness),
    ) -> Result<ProviderRequest, Failure> {
        let mut headers = vec![
            ("Content-Type".to_owned(), FORM_TYPE.to_vec()),
            ("Accept".to_owned(), b"application/json".to_vec()),
        ];
        let body = match &self.proof {
            ClientProof::Secret(secret) => {
                headers.push(("Authorization".to_owned(), self.basic(secret).into_bytes()));
                form(pairs)
            }
            ClientProof::Key(key) => {
                let (clock, randomness) = ports;
                let assertion =
                    client_assertion(key, &self.client_id, token_endpoint, clock, randomness)?;
                let mut all = pairs.to_vec();
                all.push(("client_assertion_type", ASSERTION_TYPE));
                all.push(("client_assertion", assertion.as_str()));
                form(&all)
            }
        };
        Ok(ProviderRequest {
            method: Method::Post,
            address: endpoint.to_owned(),
            headers,
            body: body.into_bytes(),
        })
    }

    /// The `Authorization` value of `secret`: `Basic` and the base64 of the form-encoded client
    /// identifier, `:` and the form-encoded secret (RFC 6749 section 2.3.1).
    fn basic(&self, secret: &SecretText) -> String {
        let pair = format!(
            "{}:{}",
            form_component(self.client_id.as_bytes()),
            form_component(secret.expose().as_bytes())
        );
        format!("Basic {}", base64(pair.as_bytes()))
    }
}
