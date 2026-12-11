//! The source `web_identity` (STO-4.20): a token file exchanged at the token service for a
//! temporary set.

use std::fmt;
use std::path::PathBuf;

use ceyx_http_client::{HttpClient, Method, OutboundCall, OutboundRequest};

use super::signature::encoded;
use super::temporary_set::{AttemptFailed, TemporarySet};
use super::token_file::read_token_file;
use super::token_service::TokenServiceAddress;
use super::web_identity_answer::read_web_identity_answer;

/// The variable of the path of the token file.
const TOKEN_FILE_VARIABLE: &str = "AWS_WEB_IDENTITY_TOKEN_FILE";

/// The variable of the role.
const ROLE_VARIABLE: &str = "AWS_ROLE_ARN";

/// The variable of the optional name of the session.
const SESSION_NAME_VARIABLE: &str = "AWS_ROLE_SESSION_NAME";

/// The name of the session when its variable is not set.
const DEFAULT_SESSION_NAME: &str = "ceyx";

/// The largest answer of the token service (STO-4.20).
const LARGEST_ANSWER: u64 = 64 * 1024;

/// The content type of the request.
const FORM_CONTENT_TYPE: &[u8] = b"application/x-www-form-urlencoded";

/// The source `web_identity`, its variables read once. Its `Debug` shows no value (ENG-3.10).
pub struct WebIdentity {
    /// The address of the token service.
    address: TokenServiceAddress,
    /// The path of the token file; `None` when its variable is missing or empty.
    token_file: Option<PathBuf>,
    /// The role; `None` when its variable is missing or empty.
    role: Option<String>,
    /// The name of the session.
    session_name: String,
}

impl WebIdentity {
    /// The source of the variables `AWS_WEB_IDENTITY_TOKEN_FILE`, `AWS_ROLE_ARN` and
    /// `AWS_ROLE_SESSION_NAME`, read now through `variable`, calling the token service at
    /// `address`. A missing variable is no error here: each attempt then fails (STO-4.20).
    #[must_use]
    pub fn from_environment(
        address: TokenServiceAddress,
        variable: &dyn Fn(&str) -> Option<String>,
    ) -> Self {
        let set = |name: &str| variable(name).filter(|value| !value.is_empty());
        Self {
            address,
            token_file: set(TOKEN_FILE_VARIABLE).map(PathBuf::from),
            role: set(ROLE_VARIABLE),
            session_name: set(SESSION_NAME_VARIABLE)
                .unwrap_or_else(|| DEFAULT_SESSION_NAME.to_owned()),
        }
    }

    /// One attempt: reads the token file and asks the token service for a set.
    pub(super) async fn attempt(&self, http: &HttpClient) -> Result<TemporarySet, AttemptFailed> {
        let role = self.role.as_deref().ok_or(AttemptFailed)?;
        let path = self.token_file.as_deref().ok_or(AttemptFailed)?;
        let token = read_token_file(path).await?;
        if token.is_empty() {
            return Err(AttemptFailed);
        }
        let request = OutboundRequest::new(Method::Post, self.address.as_str(), LARGEST_ANSWER)
            .and_then(|request| request.with_header("content-type", FORM_CONTENT_TYPE))
            .map_err(|_| AttemptFailed)?
            .with_body(self.form(role, &token).into_bytes());
        match http.send(OutboundCall::StorageTokenService, request).await {
            Ok(answer) if (200..300).contains(&answer.status()) => {
                read_web_identity_answer(answer.body())
            }
            _ => Err(AttemptFailed),
        }
    }

    /// The body of the request: the six pairs of STO-4.20, in order, each value encoded.
    fn form(&self, role: &str, token: &str) -> String {
        [
            ("Action", "AssumeRoleWithWebIdentity"),
            ("Version", "2011-06-15"),
            ("RoleArn", role),
            ("RoleSessionName", self.session_name.as_str()),
            ("WebIdentityToken", token),
            ("DurationSeconds", "3600"),
        ]
        .iter()
        .map(|(name, value)| format!("{name}={}", encoded(value)))
        .collect::<Vec<_>>()
        .join("&")
    }
}

impl fmt::Debug for WebIdentity {
    /// `WebIdentity { .. }`: never a variable or a token (ENG-3.10).
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("WebIdentity")
            .finish_non_exhaustive()
    }
}
