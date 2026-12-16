//! An arrival from another site (SGN-3.18, CON-45.2): a top-level navigation to `GET /signin`
//! that another site started, without the session cookie.

use ceyx_http_server::{CookieName, RequestHead, request_cookie};

/// The header that says how the request was made (Fetch Metadata).
const MODE_HEADER: &str = "Sec-Fetch-Mode";

/// The header that says which site the request comes from (Fetch Metadata).
const SITE_HEADER: &str = "Sec-Fetch-Site";

/// The mode of a top-level navigation.
const NAVIGATE: &[u8] = b"navigate";

/// The sites another site is: another site entirely, or another origin of the same site.
const OTHER_SITES: [&[u8]; 2] = [b"cross-site", b"same-site"];

/// Whether `head` is an arrival from another site (CON-45.2): `Sec-Fetch-Mode: navigate`,
/// `Sec-Fetch-Site` `cross-site` or `same-site`, and no session cookie. Without
/// `Sec-Fetch-Site`, or with `same-origin` or `none`, it is not one.
pub(super) fn arrives_from_another_site(head: &RequestHead) -> bool {
    let navigates = only_value(head, MODE_HEADER) == Some(NAVIGATE);
    let from_another_site =
        only_value(head, SITE_HEADER).is_some_and(|site| OTHER_SITES.contains(&site));
    navigates && from_another_site && request_cookie(head, CookieName::Session).is_none()
}

/// The value of the only header line of `head` named `name`: `None` when there is none or
/// several.
fn only_value<'head>(head: &'head RequestHead, name: &str) -> Option<&'head [u8]> {
    let mut values = head
        .headers
        .iter()
        .filter(|(header_name, _)| header_name.eq_ignore_ascii_case(name))
        .map(|(_, value)| value.as_slice());
    let value = values.next()?;
    values.next().is_none().then_some(value)
}
