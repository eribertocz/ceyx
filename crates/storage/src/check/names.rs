//! The names of a store sorted into content objects, steps, proof objects and other names
//! (STO-3.1, STO-3.5, STO-3.6, STO-11.13).

use std::collections::BTreeMap;

use crate::sequence::{ContentName, SequenceName, StepNumber};
use crate::store::ObjectName;

/// The first segment of the name of a content object (STO-3.1).
const CONTENT_PREFIX: &str = "content/";

/// The first segment of the name of a proof object (STO-4.2).
const PROOF_PREFIX: &str = "proof/";

/// The hexadecimal digits of the SHA-256 of a content name.
const DIGEST_DIGITS: usize = 64;

/// The most digits of the generation of a content name: 999 999.
const MOST_GENERATION_DIGITS: usize = 6;

/// The names of a store, sorted (STO-3.6) and by kind. Proof objects and other names are
/// dropped: they are never read.
pub(super) struct Listing {
    /// The content objects, by object name.
    pub(super) contents: BTreeMap<ObjectName, ContentName>,
    /// The step numbers listed of each sequence, in increasing order.
    pub(super) sequences: BTreeMap<SequenceName, Vec<StepNumber>>,
}

impl Listing {
    /// The listing of `names`, in whatever order the store gave them.
    pub(super) fn of(names: Vec<ObjectName>) -> Self {
        let mut contents = BTreeMap::new();
        let mut sequences: BTreeMap<SequenceName, Vec<StepNumber>> = BTreeMap::new();
        for name in names {
            if let Some(content) = content_name_of(&name) {
                contents.insert(name, content);
            } else if name.as_str().starts_with(PROOF_PREFIX) {
                // A proof object is never read (STO-11.13).
            } else if let Some((sequence, number)) = step_of(&name) {
                sequences.entry(sequence).or_default().push(number);
            }
        }
        for numbers in sequences.values_mut() {
            numbers.sort_unstable();
            numbers.dedup();
        }
        Self {
            contents,
            sequences,
        }
    }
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
