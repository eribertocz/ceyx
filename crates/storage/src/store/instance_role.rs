//! The source `instance` (STO-4.21): the role endpoint of the container, or the instance
//! metadata service, version 2.

use std::fmt;
use std::path::PathBuf;

use ceyx_http_client::{HttpClient, Method, OutboundCall, OutboundRequest};

use super::instance_metadata::metadata_set;
use super::role_address::is_allowed_container_address;
use super::role_answer::{LARGEST_ANSWER, read_role_answer};
use super::temporary_set::{AttemptFailed, TemporarySet};
use super::token_file::read_token_file;

/// The variable of the address relative to the container endpoint.
const RELATIVE_ADDRESS_VARIABLE: &str = "AWS_CONTAINER_CREDENTIALS_RELATIVE_URI";

/// The variable of the full address of the container endpoint.
const FULL_ADDRESS_VARIABLE: &str = "AWS_CONTAINER_CREDENTIALS_FULL_URI";

/// The variable of the path of the authorization token file.
const AUTHORIZATION_FILE_VARIABLE: &str = "AWS_CONTAINER_AUTHORIZATION_TOKEN_FILE";

/// The variable of the authorization token.
const AUTHORIZATION_VARIABLE: &str = "AWS_CONTAINER_AUTHORIZATION_TOKEN";

/// The container endpoint a relative address follows.
const CONTAINER_BASE: &str = "http://169.254.170.2";

/// The instance metadata service.
const METADATA_BASE: &str = "http://169.254.169.254";

/// Where the source asks, chosen once.
enum RoleEndpoint {
    /// The container endpoint at this full address.
    Container {
        /// The full address.
        address: String,
        /// The path of the authorization token file, when its variable is set.
        authorization_file: Option<PathBuf>,
        /// The authorization token, when its variable is set.
        authorization: Option<String>,
    },
    /// The instance metadata service at this base address.
    Metadata(String),
}

/// The source `instance`, its variables read and its endpoint chosen once. Its `Debug` shows no
/// value (ENG-3.10).
pub struct InstanceRole {
    /// Where it asks.
    endpoint: RoleEndpoint,
}

impl InstanceRole {
    /// The source of the variables of STO-4.21, read now through `variable`.
    #[must_use]
    pub fn from_environment(variable: &dyn Fn(&str) -> Option<String>) -> Self {
        Self::with_bases(variable, CONTAINER_BASE, METADATA_BASE)
    }

    /// The source whose container endpoint and instance metadata service are the local servers
    /// of the tests.
    #[cfg(test)]
    pub(super) fn for_tests(
        variable: &dyn Fn(&str) -> Option<String>,
        container_base: &str,
        metadata_base: &str,
    ) -> Self {
        Self::with_bases(variable, container_base, metadata_base)
    }

    /// The source of `variable`, the container endpoint at `container_base` and the instance
    /// metadata service at `metadata_base`.
    fn with_bases(
        variable: &dyn Fn(&str) -> Option<String>,
        container_base: &str,
        metadata_base: &str,
    ) -> Self {
        let set = |name: &str| variable(name).filter(|value| !value.is_empty());
        let address = set(RELATIVE_ADDRESS_VARIABLE)
            .map(|relative| format!("{container_base}{relative}"))
            .or_else(|| set(FULL_ADDRESS_VARIABLE));
        let endpoint = match address {
            Some(address) => RoleEndpoint::Container {
                address,
                authorization_file: set(AUTHORIZATION_FILE_VARIABLE).map(PathBuf::from),
                authorization: set(AUTHORIZATION_VARIABLE),
            },
            None => RoleEndpoint::Metadata(metadata_base.to_owned()),
        };
        Self { endpoint }
    }

    /// One attempt at the chosen endpoint.
    pub(super) async fn attempt(&self, http: &HttpClient) -> Result<TemporarySet, AttemptFailed> {
        match &self.endpoint {
            RoleEndpoint::Container {
                address,
                authorization_file,
                authorization,
            } => {
                if !is_allowed_container_address(address) {
                    return Err(AttemptFailed);
                }
                let token = match authorization_file {
                    Some(path) => Some(read_token_file(path).await?),
                    None => authorization.clone(),
                };
                let mut request = role_request(Method::Get, address)?;
                if let Some(token) = token {
                    request = request
                        .with_header("authorization", token.as_bytes())
                        .map_err(|_| AttemptFailed)?;
                }
                read_role_answer(&send_role_call(http, request).await?)
            }
            RoleEndpoint::Metadata(base) => metadata_set(http, base).await,
        }
    }
}

impl fmt::Debug for InstanceRole {
    /// `InstanceRole { .. }`: never an address or a token (ENG-3.10).
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("InstanceRole")
            .finish_non_exhaustive()
    }
}

/// A request of `method` to `address` of the role endpoint, accepting 64 KiB.
///
/// # Errors
///
/// [`AttemptFailed`] when `address` cannot be read.
pub(super) fn role_request(
    method: Method,
    address: &str,
) -> Result<OutboundRequest, AttemptFailed> {
    OutboundRequest::new(method, address, LARGEST_ANSWER).map_err(|_| AttemptFailed)
}

/// The body of the answer to `request`, sent as a call to the role endpoint (PRF-4.16).
///
/// # Errors
///
/// [`AttemptFailed`] when the call fails, its answer is larger than allowed or its status is
/// not `2xx`.
pub(super) async fn send_role_call(
    http: &HttpClient,
    request: OutboundRequest,
) -> Result<Vec<u8>, AttemptFailed> {
    match http.send(OutboundCall::StorageRoleEndpoint, request).await {
        Ok(answer) if (200..300).contains(&answer.status()) => Ok(answer.into_body()),
        _ => Err(AttemptFailed),
    }
}
