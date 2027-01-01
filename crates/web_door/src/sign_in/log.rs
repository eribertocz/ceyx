//! The log lines of sign-in: a refusal (SGN-12.1, CON-45.5) and a scope that was not given
//! (SGN-12.5).

use ceyx_contracts::error::Failure;
use ceyx_sign_in::attempt::{AccipiterScope, SignInRefusal};
use uuid::Uuid;

/// The start of the event of the line of a refusal, before its name (CON-45.5).
const REFUSED_EVENT: &str = "sign_in_refused";

/// A start or a return that failed: the refusal the log names, if it was one, and the failure the
/// page carries (CON-43.4).
pub(super) struct Refused {
    /// The refusal by the provider, by a check of Ceyx or by the roles (SGN-12.1); none for a limit
    /// or a failure of storage, of the activity log or of the server itself.
    pub(super) refusal: Option<SignInRefusal>,
    /// The failure answered.
    pub(super) failure: Failure,
}

impl Refused {
    /// The failure `failure` answered unchanged, of which the log says nothing here.
    pub(super) const fn answered(failure: Failure) -> Self {
        Self {
            refusal: None,
            failure,
        }
    }

    /// Writes the one line of the refusal in the request `request_id`, if it is one (SGN-12.1): the
    /// event `sign_in_refused.` followed by its name, the code answered, `request_id`, and the
    /// status and the code of the provider when it said them. Never a value of the provider's
    /// answer, a token or a cookie (SGN-1.3, SGN-12.4).
    pub(super) fn log(&self, request_id: Uuid) {
        let Some(refusal) = self.refusal else {
            return;
        };
        let event = format!("{REFUSED_EVENT}.{}", refusal.name());
        let event = event.as_str();
        let code = self.failure.code_text();
        let neighbor_status = refusal.said().status();
        let neighbor_code = refusal.said().code();
        if refusal.is_warning() {
            tracing::warn!(event, code, %request_id, neighbor_code, neighbor_status);
        } else {
            tracing::info!(event, code, %request_id, neighbor_code, neighbor_status);
        }
    }
}

/// Writes one line, at level `warn`, for each scope of `missing`, asked for and not given to the
/// person who entered in the request `request_id` (SGN-12.5).
pub(super) fn missing_scopes(missing: &[AccipiterScope], request_id: Uuid) {
    for scope in missing {
        tracing::warn!(event = scope.missing_line(), %request_id);
    }
}
