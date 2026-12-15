//! Reading one header of a request.

use ceyx_http_server::RequestHead;

/// The value of the only header line of `head` named `name`, compared without regard to ASCII
/// case: `None` when there is none or more than one.
pub(super) fn only_value<'a>(head: &'a RequestHead, name: &str) -> Option<&'a [u8]> {
    let mut values = head
        .headers
        .iter()
        .filter(|(found, _)| found.eq_ignore_ascii_case(name))
        .map(|(_, value)| value.as_slice());
    let first = values.next()?;
    values.next().is_none().then_some(first)
}
