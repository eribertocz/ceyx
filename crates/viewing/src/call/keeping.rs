//! The rows of a stream kept to calculate from, within the bounds of PRF-3.4: those of each query, and
//! those that the queries of one call share.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use ceyx_arrow::{ResultReader, StreamMessages};
use ceyx_context_calculations::MOST_ROWS;
use ceyx_contracts::document::AccipiterValue;

use super::outcome::KeptRows;

/// The most bytes of a result kept to calculate from (PRF-3.4).
const MOST_KEPT_BYTES: usize = 8 << 20;

/// The most bytes that the results of one call keep at once (PRF-3.4).
const MOST_KEPT_BYTES_OF_A_CALL: usize = 64 << 20;

/// The bytes that the queries of a call may still keep.
pub(crate) struct KeptBytes(AtomicUsize);

impl Default for KeptBytes {
    fn default() -> Self {
        Self::new(MOST_KEPT_BYTES_OF_A_CALL)
    }
}

impl KeptBytes {
    /// `most` bytes, none of them taken.
    pub(crate) const fn new(most: usize) -> Self {
        Self(AtomicUsize::new(most))
    }
}

/// The bytes one query took of those of its call, given back when it is dropped.
pub(crate) struct KeptShare {
    /// Those left in the call.
    left: Arc<KeptBytes>,
    /// Those taken.
    taken: usize,
}

impl KeptShare {
    /// Takes `bytes` more, or none when so many are not left.
    fn takes(&mut self, bytes: usize) -> bool {
        let left = &self.left.0;
        let after = |left: usize| left.checked_sub(bytes);
        let is_taken = left
            .fetch_update(Ordering::AcqRel, Ordering::Acquire, after)
            .is_ok();
        if is_taken {
            self.taken += bytes;
        }
        is_taken
    }
}

impl Drop for KeptShare {
    fn drop(&mut self) {
        self.left.0.fetch_add(self.taken, Ordering::AcqRel);
    }
}

/// The rows of a stream, kept until they are over a bound of PRF-3.4.
pub(crate) struct Keeping {
    /// The messages of the stream.
    messages: StreamMessages,
    /// Their reader.
    reader: ResultReader,
    /// The rows, and the bytes they came in; `None` once they are over a bound.
    rows: Option<(Vec<Vec<AccipiterValue>>, KeptShare)>,
}

impl Keeping {
    /// Nothing kept yet, of the `left` bytes of the call.
    pub(crate) fn new(left: &Arc<KeptBytes>) -> Self {
        let share = KeptShare {
            left: Arc::clone(left),
            taken: 0,
        };
        Self {
            messages: StreamMessages::default(),
            reader: ResultReader::default(),
            rows: Some((Vec::new(), share)),
        }
    }

    /// Takes the next `bytes` of the stream.
    pub(crate) fn take(&mut self, bytes: &[u8]) {
        let Some((rows, mut share)) = self.rows.take() else {
            return;
        };
        let fits = share.taken.saturating_add(bytes.len()) <= MOST_KEPT_BYTES;
        if fits && share.takes(bytes.len()) {
            self.rows = self.read(rows, bytes).map(|rows| (rows, share));
        }
    }

    /// `rows` with those of `bytes`, or `None` over the bound: what is not a result is refused by the
    /// check of the stream, not here.
    fn read(
        &mut self,
        mut rows: Vec<Vec<AccipiterValue>>,
        mut bytes: &[u8],
    ) -> Option<Vec<Vec<AccipiterValue>>> {
        while let Some(message) = self.messages.next(&mut bytes).ok()? {
            let Some(batch) = self.reader.read(message).ok()? else {
                continue;
            };
            if rows.len() + batch.rows() > MOST_ROWS {
                return None;
            }
            for place in 0..batch.rows() {
                rows.push(batch.row(place).ok()?);
            }
        }
        Some(rows)
    }

    /// What was kept.
    pub(crate) fn kept(self) -> Option<KeptRows> {
        let (rows, share) = self.rows?;
        Some(KeptRows {
            columns: self.reader.columns()?.to_vec(),
            rows,
            _share: share,
        })
    }
}
