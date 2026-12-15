//! What a request is for the idle time (SGN-4.8): an act of the person only when the browser
//! application marked it.

use ceyx_http_server::RequestHead;
use ceyx_storage::session::SessionUse;

use super::header::only_value;

/// The header that marks a request caused by an act of the person (CON-29.1, SGN-4.8).
const REQUEST_HEADER: &str = "Ceyx-Request";

/// The mark of an act of the person.
const ACT: &[u8] = b"act";

/// What `head` is for the idle time of its session (SGN-4.8): [`SessionUse::ActOfPerson`] when
/// its only `Ceyx-Request` is `act`; otherwise [`SessionUse::NotAUse`]. Timers, reconnection,
/// retries, automatic updates and screen mode never set the mark (SGN-4.14).
#[must_use]
pub fn session_use(head: &RequestHead) -> SessionUse {
    if only_value(head, REQUEST_HEADER) == Some(ACT) {
        SessionUse::ActOfPerson
    } else {
        SessionUse::NotAUse
    }
}
