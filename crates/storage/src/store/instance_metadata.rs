//! The instance metadata service, version 2 only (STO-4.21): a metadata token, then the role
//! name, then the set of that role.

use ceyx_http_client::{HttpClient, Method, OutboundRequest};

use super::instance_role::{role_request, send_role_call};
use super::role_answer::read_role_answer;
use super::temporary_set::{AttemptFailed, TemporarySet};

/// The path of the metadata token.
const TOKEN_PATH: &str = "/latest/api/token";

/// The path of the role names.
const ROLES_PATH: &str = "/latest/meta-data/iam/security-credentials/";

/// The header that asks a metadata token for this many seconds.
const TOKEN_LIFETIME_HEADER: &str = "x-aws-ec2-metadata-token-ttl-seconds";

/// The seconds a metadata token is asked for.
const TOKEN_LIFETIME: &[u8] = b"21600";

/// The header that carries the metadata token.
const TOKEN_HEADER: &str = "x-aws-ec2-metadata-token";

/// The set of the role of the instance, asked of the service at `base` in three calls. A step
/// that fails, or gives an empty token or role name, ends the attempt.
///
/// # Errors
///
/// [`AttemptFailed`] when a step fails or the last answer is refused.
pub(super) async fn metadata_set(
    http: &HttpClient,
    base: &str,
) -> Result<TemporarySet, AttemptFailed> {
    let token_request = role_request(Method::Put, &format!("{base}{TOKEN_PATH}"))?
        .with_header(TOKEN_LIFETIME_HEADER, TOKEN_LIFETIME)
        .map_err(|_| AttemptFailed)?;
    let token = send_role_call(http, token_request).await?;
    if token.is_empty() {
        return Err(AttemptFailed);
    }
    let roles_address = format!("{base}{ROLES_PATH}");
    let roles = send_role_call(http, with_token(&roles_address, &token)?).await?;
    let roles = std::str::from_utf8(&roles).map_err(|_| AttemptFailed)?;
    let first_line = roles.split('\n').next().unwrap_or_default();
    let role = first_line.strip_suffix('\r').unwrap_or(first_line);
    if role.is_empty() {
        return Err(AttemptFailed);
    }
    let set_address = format!("{roles_address}{role}");
    read_role_answer(&send_role_call(http, with_token(&set_address, &token)?).await?)
}

/// A `GET` of `address` with the metadata token `token`.
fn with_token(address: &str, token: &[u8]) -> Result<OutboundRequest, AttemptFailed> {
    role_request(Method::Get, address)?
        .with_header(TOKEN_HEADER, token)
        .map_err(|_| AttemptFailed)
}
