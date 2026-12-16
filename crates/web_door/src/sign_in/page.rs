//! The page of the return address and of a failed sign-in (SGN-3.18, CON-43.4, CON-45.3): it
//! navigates with `<meta http-equiv="refresh">`, so no script runs on it, and holds no text a
//! person reads.

use ceyx_contracts::error::{Failure, RetryAfterErrorCode};
use ceyx_http_server::{ContentPolicy, Reply, ReplyBody, StaticFile, Status};
use uuid::Uuid;

/// The media type of the page (CON-45.3).
const PAGE_TYPE: &str = "text/html; charset=utf-8";

/// What the page holds before the address it navigates to (CON-45.3).
const PAGE_START: &str = "<!doctype html><meta http-equiv=\"refresh\" content=\"0;url=";

/// What the page holds after the address.
const PAGE_END: &str = "\">";

/// The start of the address of a failed sign-in: the screen of SGN-10.1, in the fragment, which
/// is never sent to a server (CON-43.4).
const FAILURE_START: &str = "/#signin?code=";

/// The page that navigates to `address` (CON-45.3): 200, `text/html; charset=utf-8`, the policy
/// of the application (ADM-8.9) and `Cache-Control: no-store`, with the address written as an
/// HTML attribute value.
pub(super) fn navigation_page(address: &str) -> Reply {
    let body = format!("{PAGE_START}{}{PAGE_END}", attribute_value(address));
    Reply::new(
        Status::Ok,
        ReplyBody::File(StaticFile {
            media_type: PAGE_TYPE.to_owned(),
            policy: ContentPolicy::Application,
            bytes: body.into_bytes(),
            compressed: Vec::new(),
        }),
    )
}

/// The page of a sign-in that failed with `failure` in the request `request_id` (CON-43.4): it
/// navigates to `/#signin` with the code, the request identifier and, for
/// `CYX_SIGN_TOO_MANY_ATTEMPTS` only, the seconds to wait.
pub(super) fn failure_page(failure: Failure, request_id: Uuid) -> Reply {
    navigation_page(&failure_address(failure, request_id))
}

/// The address the page of a failed sign-in navigates to (CON-43.4).
fn failure_address(failure: Failure, request_id: Uuid) -> String {
    let code = failure.code_text();
    let address = format!("{FAILURE_START}{code}&request={request_id}");
    let too_many = RetryAfterErrorCode::SIGN_TOO_MANY_ATTEMPTS.as_str();
    match (code == too_many, failure.retry_after_seconds()) {
        (true, Some(wait)) => format!("{address}&retry={}", wait.get()),
        _ => address,
    }
}

/// `text` written as an HTML attribute value between double quotes: `&`, `"`, `'`, `<` and `>`
/// written as character references, so that no text of an address is read as markup (PRI-16).
fn attribute_value(text: &str) -> String {
    let mut written = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '&' => written.push_str("&amp;"),
            '"' => written.push_str("&quot;"),
            '\'' => written.push_str("&#39;"),
            '<' => written.push_str("&lt;"),
            '>' => written.push_str("&gt;"),
            other => written.push(other),
        }
    }
    written
}
