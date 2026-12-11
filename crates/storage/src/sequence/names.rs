//! The names of sequences and steps (STO-3.5).

use ceyx_contracts::error::Failure;

use crate::store::ObjectName;

/// The longest sequence name, in characters: 512 less the 23 characters of
/// `/<block>/<number>` (STO-3.5, CON-37.2).
const LONGEST_SEQUENCE_NAME: usize = 489;

/// The largest step number (CON-37.2).
const LARGEST_STEP_NUMBER: u64 = 999_999_999_999;

/// The steps of one block of a step name (STO-3.5).
const STEPS_PER_BLOCK: u64 = 1_000;

/// The digits of the block of a step name.
const BLOCK_DIGITS: usize = 9;

/// The digits of the number of a step name.
const NUMBER_DIGITS: usize = 12;

/// The names a sequence never has, nor starts with followed by `/` (STO-3.5).
const RESERVED_NAMES: [&str; 2] = ["content", "proof"];

/// The name of a sequence (STO-3.5): the form of an object name (STO-4.11), at most 489
/// characters, never `content` or `proof` and never starting with `content/` or `proof/`.
///
/// That a sequence name is never another sequence name followed by `/` is for the owners that
/// choose names: it is not checked here.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SequenceName(String);

impl SequenceName {
    /// The sequence name `text`.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when `text` is outside the form of STO-3.5: a defect of the caller.
    pub fn new(text: &str) -> Result<Self, Failure> {
        ObjectName::new(text)?;
        let reserved = RESERVED_NAMES.iter().any(|reserved| {
            text == *reserved
                || text
                    .strip_prefix(reserved)
                    .is_some_and(|rest| rest.starts_with('/'))
        });
        if text.len() > LONGEST_SEQUENCE_NAME || reserved {
            return Err(Failure::internal());
        }
        Ok(Self(text.to_owned()))
    }

    /// The text of the name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The prefix under which the names of its steps are listed: the name and `/` (STO-3.5).
    #[must_use]
    pub fn list_prefix(&self) -> String {
        format!("{}/", self.0)
    }

    /// The object name of step `number` of this sequence: `<sequence>/<block>/<number>`, the
    /// block the number divided by 1 000 in 9 digits, the number in 12 digits (STO-3.5).
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the name is not an object name, which the form of both
    /// parts excludes.
    pub fn step_object(&self, number: StepNumber) -> Result<ObjectName, Failure> {
        let block = number.0 / STEPS_PER_BLOCK;
        ObjectName::new(&format!(
            "{}/{block:0BLOCK_DIGITS$}/{:0NUMBER_DIGITS$}",
            self.0, number.0
        ))
    }

    /// The number of the step `name` names in this sequence, or `None` when what follows
    /// `<sequence>/` is not exactly 9 digits, `/` and 12 digits whose block agrees with the
    /// number (STO-3.5, case 4a). Such a name is not a step of the sequence.
    #[must_use]
    pub fn step_number_of(&self, name: &ObjectName) -> Option<StepNumber> {
        let rest = name.as_str().strip_prefix(&self.0)?.strip_prefix('/')?;
        let (block, number) = rest.split_once('/')?;
        let block = digits(block, BLOCK_DIGITS)?;
        let number = StepNumber::new(digits(number, NUMBER_DIGITS)?)?;
        (block == number.0 / STEPS_PER_BLOCK).then_some(number)
    }
}

/// The value of `text` when it is exactly `count` decimal digits.
fn digits(text: &str, count: usize) -> Option<u64> {
    let all_digits = text.len() == count && text.bytes().all(|byte| byte.is_ascii_digit());
    all_digits.then(|| text.parse().ok()).flatten()
}

/// The number of a step: 1 to 999 999 999 999 (STO-3.5, CON-37.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StepNumber(u64);

impl StepNumber {
    /// The first step of every sequence (STO-3.5).
    pub const FIRST: Self = Self(1);

    /// The number `number`, or `None` outside 1 to 999 999 999 999.
    #[must_use]
    pub const fn new(number: u64) -> Option<Self> {
        if number >= 1 && number <= LARGEST_STEP_NUMBER {
            Some(Self(number))
        } else {
            None
        }
    }

    /// The number.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }

    /// The number after this one, or `None` after the last.
    #[must_use]
    pub const fn next(self) -> Option<Self> {
        Self::new(self.0 + 1)
    }

    /// The number before this one, or `None` before the first.
    #[must_use]
    pub const fn previous(self) -> Option<Self> {
        Self::new(self.0 - 1)
    }
}
