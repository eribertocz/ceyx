//! The log line of a refused return (SGN-3.5, CON-45.5).

use uuid::Uuid;

/// The start of the event of the line, before the name of the refusal (CON-45.5).
const REFUSED_EVENT: &str = "sign_in_refused";

/// Writes the one line, at level `info`, of a return refused for the refusal named `refusal`
/// with the code `code` in the request `request_id` (CON-45.5): the event `sign_in_refused.`
/// followed by `refusal`, `code` and `request_id`, and never a value of the provider's answer,
/// a token or a cookie (SGN-1.3). `refusal` is the name of the refusal of the attempt or of the
/// failed check of the ID token.
pub(super) fn refused(refusal: &'static str, code: &'static str, request_id: Uuid) {
    let event = format!("{REFUSED_EVENT}.{refusal}");
    tracing::info!(
        event = event.as_str(),
        code,
        request_id = %request_id,
    );
}
