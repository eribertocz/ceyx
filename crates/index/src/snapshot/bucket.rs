//! The bucket of a sequence in a snapshot (CON-55.1).

use ceyx_storage::sequence::SequenceName;

/// The number of buckets (CON-55.1).
pub const BUCKETS: u16 = 4_096;

/// The bucket of a sequence: the first three hexadecimal digits of the SHA-256 of the UTF-8
/// bytes of its name, read as a number from 0 to 4 095 (CON-55.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Bucket(u16);

impl Bucket {
    /// The bucket of `sequence`.
    #[must_use]
    pub fn of(sequence: &SequenceName) -> Self {
        let digest = ceyx_crypto::sha256(sequence.as_str().as_bytes());
        let [first, second, ..] = digest;
        Self((u16::from(first) << 4) | (u16::from(second) >> 4))
    }

    /// The bucket `number`, or `None` above 4 095.
    #[must_use]
    pub const fn new(number: u16) -> Option<Self> {
        if number < BUCKETS {
            Some(Self(number))
        } else {
            None
        }
    }

    /// The number of the bucket.
    #[must_use]
    pub const fn get(self) -> u16 {
        self.0
    }
}
