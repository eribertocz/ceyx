//! The names the store's own rules give (STO-3.1, STO-3.5, STO-4.2, STO-10.3), for the calls
//! of the writers of the tests.

use super::recording_store::{Call, CallKind};
use super::writers::{DASHBOARD_SEQUENCE, DRAFT_SEQUENCE};

/// The words of the layout a name may hold besides identifiers, hashes and numbers.
const LAYOUT_WORDS: [&str; 6] = [
    "content",
    "dashboards",
    "drafts",
    "feeds",
    "proof",
    "registry",
];

/// Whether `call` names what the store's rules give: an object of the proof (STO-4.2), of
/// content (STO-3.1) or a step of a sequence of the tests (STO-3.5), or, for a list, the
/// prefix of a sequence's steps.
pub fn follows_the_rules(call: &Call) -> bool {
    match call.kind {
        CallKind::List => call.name.strip_suffix('/').is_some_and(is_sequence),
        CallKind::Create | CallKind::Read | CallKind::Delete => {
            is_proof(&call.name) || is_content(&call.name) || is_step(&call.name)
        }
    }
}

/// Whether every segment of `name` is a word of the layout, an identifier, a lowercase
/// hexadecimal hash or a number, and every character is one of these, `/`, `-` or `.`
/// (STO-10.3). The `/` that ends the prefix of a list ends no segment.
pub fn holds_only_identifiers(name: &str) -> bool {
    let characters = name
        .bytes()
        .all(|byte| matches!(byte, b'a'..=b'z' | b'0'..=b'9' | b'/' | b'-' | b'.'));
    characters
        && name
            .strip_suffix('/')
            .unwrap_or(name)
            .split('/')
            .all(|segment| {
                LAYOUT_WORDS.contains(&segment)
                    || is_hexadecimal(segment)
                    || is_uuid(segment)
                    || segment
                        .strip_suffix("-absent")
                        .is_some_and(|identifier| is_hexadecimal_of(identifier, 32))
            })
}

/// `proof/<32 hexadecimal digits>`, and the same followed by `-absent` (STO-4.2).
fn is_proof(name: &str) -> bool {
    name.strip_prefix("proof/").is_some_and(|rest| {
        let identifier = rest.strip_suffix("-absent").unwrap_or(rest);
        is_hexadecimal_of(identifier, 32)
    })
}

/// `content/<64 hexadecimal digits>/<generation>` (STO-3.1).
fn is_content(name: &str) -> bool {
    let Some(rest) = name.strip_prefix("content/") else {
        return false;
    };
    let Some((digest, generation)) = rest.split_once('/') else {
        return false;
    };
    let canonical = generation == "0" || !generation.starts_with('0');
    is_hexadecimal_of(digest, 64) && is_digits(generation, 1..=6) && canonical
}

/// `<sequence>/<9 digits>/<12 digits>` of a sequence of the tests (STO-3.5).
fn is_step(name: &str) -> bool {
    let mut parts = name.rsplitn(3, '/');
    let (Some(number), Some(block), Some(sequence)) = (parts.next(), parts.next(), parts.next())
    else {
        return false;
    };
    is_digits(number, 12..=12) && is_digits(block, 9..=9) && is_sequence(sequence)
}

/// A sequence the writers of the tests write: the dashboard, the draft, the registry or a feed
/// (STO-2.3).
fn is_sequence(text: &str) -> bool {
    [DASHBOARD_SEQUENCE, DRAFT_SEQUENCE, "registry"].contains(&text)
        || text.strip_prefix("feeds/").is_some_and(is_uuid)
}

/// A UUID in its lowercase hyphenated form.
fn is_uuid(text: &str) -> bool {
    let groups: Vec<&str> = text.split('-').collect();
    groups.len() == 5
        && groups
            .iter()
            .zip([8, 4, 4, 4, 12])
            .all(|(group, length)| is_hexadecimal_of(group, length))
}

/// Lowercase hexadecimal digits, at least one.
fn is_hexadecimal(text: &str) -> bool {
    !text.is_empty()
        && text
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

/// Exactly `length` lowercase hexadecimal digits.
fn is_hexadecimal_of(text: &str, length: usize) -> bool {
    text.len() == length && is_hexadecimal(text)
}

/// Decimal digits, as many as `lengths` allows.
fn is_digits(text: &str, lengths: std::ops::RangeInclusive<usize>) -> bool {
    lengths.contains(&text.len()) && text.bytes().all(|byte| byte.is_ascii_digit())
}
