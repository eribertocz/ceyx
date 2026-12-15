//! The device kind of a new session, read once from `User-Agent` (SGN-4.15).

use ceyx_contracts::generated::SessionsSessionDevice;
use ceyx_http_server::RequestHead;

use super::header::only_value;

/// The header the device kind is read from.
const USER_AGENT: &str = "User-Agent";

/// The longest header read, in bytes.
const LONGEST_HEADER: usize = 1_024;

/// The device kind of the session `head` signs in (SGN-4.15): the first test that holds, in this
/// order, on the bytes of its only `User-Agent`, with case: `tablet` when it contains `iPad`, or
/// `Android` without `Mobile`; `phone` when it contains `Mobile` or `iPhone`; `computer` when it
/// contains `Windows NT`, `Macintosh`, `X11` or `CrOS`; otherwise `unknown`. Without the
/// header, with more than one, or with one longer than 1 024 bytes, `unknown`. Only the kind is
/// kept, never the header.
#[must_use]
pub fn device_kind(head: &RequestHead) -> SessionsSessionDevice {
    let Some(agent) = only_value(head, USER_AGENT).filter(|agent| agent.len() <= LONGEST_HEADER)
    else {
        return SessionsSessionDevice::Unknown;
    };
    let has = |part: &[u8]| agent.windows(part.len()).any(|window| window == part);
    if has(b"iPad") || has(b"Android") && !has(b"Mobile") {
        SessionsSessionDevice::Tablet
    } else if has(b"Mobile") || has(b"iPhone") {
        SessionsSessionDevice::Phone
    } else if [&b"Windows NT"[..], b"Macintosh", b"X11", b"CrOS"]
        .iter()
        .any(|part| has(part))
    {
        SessionsSessionDevice::Computer
    } else {
        SessionsSessionDevice::Unknown
    }
}
