//! Integers wide enough for an exact division.

use std::cmp::Ordering;

/// How many words a [`Wide`] has.
const WORDS: usize = 8;

/// The bits of a word.
const WORD_BITS: u32 = u64::BITS;

/// The largest power of ten in one word, and its exponent.
const LARGEST_POWER: (u64, u32) = (10_000_000_000_000_000_000, 19);

/// An integer of 512 bits without a sign: 154 digits. The largest one a calculation needs has 118,
/// a value of 39 digits brought to a scale of 76 and multiplied by 100, with one digit of room for
/// each step of the division; so no operation here goes over, and none is checked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Wide([u64; WORDS]);

impl Wide {
    /// The integer `value`.
    pub(crate) const fn new(value: u128) -> Self {
        let (low, high) = split(value);
        let mut words = [0; WORDS];
        words[0] = low;
        words[1] = high;
        Self(words)
    }

    /// This integer times `factor`.
    pub(crate) fn times(self, factor: u64) -> Self {
        let mut words = self.0;
        let mut carried = 0;
        for word in &mut words {
            let (low, high) = split(u128::from(*word) * u128::from(factor) + u128::from(carried));
            *word = low;
            carried = high;
        }
        Self(words)
    }

    /// This integer times ten to the power `exponent`.
    pub(crate) fn times_power_of_ten(self, exponent: u32) -> Self {
        let (power, largest) = LARGEST_POWER;
        let whole = (0..exponent / largest).fold(self, |wide, _| wide.times(power));
        whole.times(10_u64.pow(exponent % largest))
    }

    /// This integer plus `other`.
    pub(crate) fn plus(self, other: Self) -> Self {
        let mut carried = false;
        self.by_word(other, |one, two| {
            let (sum, over) = one.overflowing_add(two);
            let (sum, over_again) = sum.overflowing_add(u64::from(carried));
            carried = over || over_again;
            sum
        })
    }

    /// This integer minus `other`, which is not larger.
    pub(crate) fn minus(self, other: Self) -> Self {
        let mut borrowed = false;
        self.by_word(other, |one, two| {
            let (difference, under) = one.overflowing_sub(two);
            let (difference, under_again) = difference.overflowing_sub(u64::from(borrowed));
            borrowed = under || under_again;
            difference
        })
    }

    /// The words `step` gives from each word of this integer and of `other`, the lowest first.
    fn by_word(self, other: Self, mut step: impl FnMut(u64, u64) -> u64) -> Self {
        let mut words = self.0;
        for (word, two) in words.iter_mut().zip(other.0) {
            *word = step(*word, two);
        }
        Self(words)
    }

    /// This integer, when it has at most 128 bits.
    pub(crate) fn narrow(self) -> Option<u128> {
        let [low, high, over @ ..] = self.0;
        let narrow = (u128::from(high) << WORD_BITS) | u128::from(low);
        over.iter().all(|word| *word == 0).then_some(narrow)
    }
}

impl PartialOrd for Wide {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Wide {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.iter().rev().cmp(other.0.iter().rev())
    }
}

/// The low and the high word of `value`.
#[expect(
    clippy::cast_possible_truncation,
    reason = "each half of the value is taken as one word"
)]
const fn split(value: u128) -> (u64, u64) {
    (value as u64, (value >> WORD_BITS) as u64)
}
