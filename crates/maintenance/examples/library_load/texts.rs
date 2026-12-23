//! The invented texts of the items (STO-12.20, STO-12.21, TST-1.5): words of invented syllables,
//! drawn from the randomness of the data.

use ceyx_clock_and_randomness::Randomness;
use ceyx_contracts::error::Failure;

use crate::seeded::below;

/// The words a text is made of.
const WORDS: usize = 4_000;

/// The syllables a word is made of.
const SYLLABLES: [&str; 40] = [
    "ba", "ce", "di", "fo", "gu", "ha", "je", "ki", "lo", "mu", "na", "pe", "qui", "ro", "su",
    "ta", "ve", "wi", "xo", "zu", "bran", "clem", "drin", "fros", "glut", "plan", "pres", "trin",
    "vork", "stam", "ler", "min", "nor", "pul", "ras", "sel", "tim", "von", "zar", "dun",
];

/// The invented words of a run.
pub(crate) struct Words(Vec<String>);

impl Words {
    /// The words `randomness` gives, of 2 to 4 syllables.
    ///
    /// # Errors
    ///
    /// The failure of the randomness.
    pub(crate) fn new(randomness: &dyn Randomness) -> Result<Self, Failure> {
        let mut words = Vec::with_capacity(WORDS);
        for _ in 0..WORDS {
            let mut word = String::new();
            for _ in 0..2 + below(randomness, 3)? {
                word.push_str(SYLLABLES[below(randomness, SYLLABLES.len())?]);
            }
            words.push(word);
        }
        Ok(Self(words))
    }

    /// One of the words.
    ///
    /// # Errors
    ///
    /// The failure of the randomness.
    pub(crate) fn one(&self, randomness: &dyn Randomness) -> Result<&str, Failure> {
        let at = below(randomness, self.0.len())?;
        self.0
            .get(at)
            .map(String::as_str)
            .ok_or_else(Failure::internal)
    }

    /// A text of exactly `length` characters, words apart by a space, with none at its ends.
    ///
    /// # Errors
    ///
    /// The failure of the randomness.
    pub(crate) fn text(
        &self,
        randomness: &dyn Randomness,
        length: usize,
    ) -> Result<String, Failure> {
        let mut text = String::with_capacity(length + 16);
        while text.len() < length {
            if !text.is_empty() {
                text.push(' ');
            }
            text.push_str(self.one(randomness)?);
        }
        text.truncate(length);
        if text.ends_with(' ') {
            text.pop();
            text.push('a');
        }
        Ok(text)
    }
}
