//! The names an archive holds (STO-3.1, STO-3.5, STO-11.16): content objects and the steps of
//! the kept sequences, and the largest object of each kind.

use crate::sequence::{ContentName, SequenceName, StepNumber};
use crate::session::is_sealed;
use crate::store::ObjectName;

/// The first segment of the name of a content object (STO-3.1).
const CONTENT_PREFIX: &str = "content/";

/// The name of the registry (STO-2.3), which an archive leaves out (STO-11.16).
const REGISTRY: &str = "registry";

/// The prefix of the names of the feeds (STO-2.3), which an archive leaves out (STO-11.16).
const FEEDS_PREFIX: &str = "feeds/";

/// The prefix of the names of the work sequences (STO-2.3), which an archive leaves out
/// (STO-11.16).
const WORK_PREFIX: &str = "work/";

/// The hexadecimal digits of the SHA-256 of a content name.
const DIGEST_DIGITS: usize = 64;

/// The most digits of the generation of a content name: 999 999.
const MOST_GENERATION_DIGITS: usize = 6;

/// The most bytes of a step (CON-37.6).
pub(super) const MOST_STEP_BYTES: u64 = 5_000_000;

/// The most bytes of a content object: the largest content, a part of the folder tree (CON-50.4).
pub(super) const MOST_CONTENT_BYTES: u64 = 64_000_000;

/// What an object of an archive is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Kept {
    /// A content object.
    Content(ContentName),
    /// A step of a kept sequence.
    Step(SequenceName, StepNumber),
}

/// The object name `text` and what it is, when it is a content object or a step of a kept
/// sequence (STO-11.16); `None` for any other name.
pub(super) fn kept_of(text: &str) -> Option<(ObjectName, Kept)> {
    let name = ObjectName::new(text).ok()?;
    let kept = if let Some(content) = content_name_of(&name) {
        Kept::Content(content)
    } else {
        let (sequence, number) = step_of(&name)?;
        if !is_kept(&sequence) {
            return None;
        }
        Kept::Step(sequence, number)
    };
    Some((name, kept))
}

/// The most bytes of the entry `text` of an archive: of a content, of a step, or none for a
/// name an archive does not hold.
pub(super) fn limit_of(text: &str) -> u64 {
    match kept_of(text) {
        Some((_, Kept::Content(_))) => MOST_CONTENT_BYTES,
        Some((_, Kept::Step(..))) => MOST_STEP_BYTES,
        None => 0,
    }
}

/// Whether an archive keeps the steps of `sequence` (STO-11.16): every sequence but the
/// registry, the feeds, the work sequences and the sealed sequences of sessions, sign-in
/// attempts and renewal claims (STO-7.6).
fn is_kept(sequence: &SequenceName) -> bool {
    sequence.as_str() != REGISTRY
        && !sequence.as_str().starts_with(FEEDS_PREFIX)
        && !sequence.as_str().starts_with(WORK_PREFIX)
        && !is_sealed(sequence)
}

/// The content `name` names, when it is `content/`, 64 lowercase hexadecimal digits, `/` and a
/// generation of 0 to 999 999 in decimal without leading zeros (STO-3.1).
fn content_name_of(name: &ObjectName) -> Option<ContentName> {
    let rest = name.as_str().strip_prefix(CONTENT_PREFIX)?;
    let (digits, generation) = rest.split_once('/')?;
    if digits.len() != DIGEST_DIGITS {
        return None;
    }
    let mut digest = [0_u8; 32];
    for (index, byte) in digest.iter_mut().enumerate() {
        *byte = hexadecimal(*digits.as_bytes().get(index * 2)?)? * 16
            + hexadecimal(*digits.as_bytes().get(index * 2 + 1)?)?;
    }
    let decimal = !generation.is_empty()
        && generation.len() <= MOST_GENERATION_DIGITS
        && generation.bytes().all(|byte| byte.is_ascii_digit())
        && (generation == "0" || !generation.starts_with('0'));
    if !decimal {
        return None;
    }
    ContentName::new(digest, generation.parse().ok()?).ok()
}

/// The value of the lowercase hexadecimal digit `digit`.
fn hexadecimal(digit: u8) -> Option<u8> {
    match digit {
        b'0'..=b'9' => Some(digit - b'0'),
        b'a'..=b'f' => Some(digit - b'a' + 10),
        _ => None,
    }
}

/// The sequence and number of the step `name` names, when it has the form
/// `<sequence>/<block>/<number>` of STO-3.5: its sequence is the name without its last two
/// segments.
fn step_of(name: &ObjectName) -> Option<(SequenceName, StepNumber)> {
    let (rest, _) = name.as_str().rsplit_once('/')?;
    let (sequence, _) = rest.rsplit_once('/')?;
    let sequence = SequenceName::new(sequence).ok()?;
    let number = sequence.step_number_of(name)?;
    Some((sequence, number))
}
