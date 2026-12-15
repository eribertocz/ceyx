//! The log line of a refused return (SGN-3.5, CON-45.5).

use uuid::Uuid;

/// The fixed name of the line (CON-45.5).
const REFUSED_EVENT: &str = "sign_in_refused";

/// Writes the one line, at level `info`, of a return refused for `reason` in the request
/// `request_id` (CON-45.5): the event `sign_in_refused`, `reason` and `request_id`, and never a
/// value of the provider's answer, a token or a cookie (SGN-1.3). `reason` is the name of the
/// refusal of the attempt, of the failed check of the ID token, or an error code.
pub(super) fn refused(reason: &'static str, request_id: Uuid) {
    tracing::info!(
        event = REFUSED_EVENT,
        reason,
        request_id = %request_id,
    );
}
