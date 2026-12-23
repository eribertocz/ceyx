//! An archive written again and compared with the file that holds it, piece by piece (REL-4.4):
//! nothing of either is kept but a piece of the file and the few places that differ meanwhile.

use std::collections::BTreeSet;
use std::io::{Error, ErrorKind, Read, Result, Seek, SeekFrom, Write};

/// The most bytes of the file read at once.
pub(super) const PIECE_BYTES: usize = 64 * 1_024;

/// The most bytes that may differ meanwhile. The writer of an archive writes the header of an
/// entry before its bytes and corrects it after them, so a header may differ until then; a file
/// that differs in more is another one.
pub(super) const MOST_DIFFERENT: usize = 1_024;

/// What ends a comparison before the end of the archive.
enum Ended {
    /// The file is another one.
    Another,
    /// The file cannot be read.
    Failed(Error),
}

/// A writer that keeps nothing: it compares what is written with `held`, at the same place.
pub(super) struct SameBytes<R> {
    /// The file.
    held: R,
    /// Where the next byte is written.
    position: u64,
    /// The end of what was written.
    end: u64,
    /// The places whose byte differs from the one written there last.
    different: BTreeSet<u64>,
    /// What ended the comparison before the end of the archive, if anything did.
    ended: Option<Ended>,
}

impl<R: Read + Seek> SameBytes<R> {
    /// The comparison with `held`, nothing written yet.
    pub(super) const fn new(held: R) -> Self {
        Self {
            held,
            position: 0,
            end: 0,
            different: BTreeSet::new(),
            ended: None,
        }
    }

    /// Whether the file holds what was written, and nothing after it.
    ///
    /// # Errors
    ///
    /// The failure of the file.
    pub(super) fn finish(mut self) -> Result<bool> {
        match self.ended.take() {
            Some(Ended::Failed(error)) => Err(error),
            Some(Ended::Another) => Ok(false),
            None => {
                let length = self.held.seek(SeekFrom::End(0))?;
                Ok(self.different.is_empty() && length == self.end)
            }
        }
    }

    /// How many places differ now.
    #[cfg(test)]
    pub(super) fn different(&self) -> usize {
        self.different.len()
    }

    /// Compares `written` with the same places of the file.
    ///
    /// # Errors
    ///
    /// What ends the comparison.
    fn compare(&mut self, written: &[u8]) -> std::result::Result<(), Ended> {
        let mut piece = vec![0; written.len()];
        self.held
            .seek(SeekFrom::Start(self.position))
            .and_then(|_| self.held.read_exact(&mut piece))
            .map_err(|error| match error.kind() {
                ErrorKind::UnexpectedEof => Ended::Another,
                _ => Ended::Failed(error),
            })?;
        if piece != written || !self.different.is_empty() {
            self.note(self.position, written, &piece);
        }
        if self.different.len() > MOST_DIFFERENT {
            return Err(Ended::Another);
        }
        Ok(())
    }

    /// Notes which places from `start` on differ between `written` and `held`.
    fn note(&mut self, start: u64, written: &[u8], held: &[u8]) {
        for (place, (written, held)) in (start..).zip(written.iter().zip(held)) {
            if written == held {
                self.different.remove(&place);
            } else {
                self.different.insert(place);
            }
        }
    }
}

impl<R: Read + Seek> Write for SameBytes<R> {
    /// Never fails: once the comparison ended, what is written is only counted, for the library that
    /// writes an archive prints a failure of its writer on standard error.
    fn write(&mut self, buffer: &[u8]) -> Result<usize> {
        let written = buffer.get(..PIECE_BYTES).unwrap_or(buffer);
        if self.ended.is_none() {
            self.ended = self.compare(written).err();
        }
        let length = u64::try_from(written.len()).map_err(Error::other)?;
        self.position = self.position.saturating_add(length);
        self.end = self.end.max(self.position);
        Ok(written.len())
    }

    fn flush(&mut self) -> Result<()> {
        Ok(())
    }
}

impl<R: Read + Seek> Seek for SameBytes<R> {
    fn seek(&mut self, to: SeekFrom) -> Result<u64> {
        let position = match to {
            SeekFrom::Start(position) => Some(position),
            SeekFrom::End(offset) => self.end.checked_add_signed(offset),
            SeekFrom::Current(offset) => self.position.checked_add_signed(offset),
        };
        self.position = position.ok_or_else(|| Error::from(ErrorKind::InvalidInput))?;
        Ok(self.position)
    }
}
