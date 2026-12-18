//! Reading a file of the configuration again at start, bounded.

use std::fs::File;
use std::io::Read;
use std::path::Path;

/// The bytes of the file at `path`, at most `most_bytes`, or `None` when it cannot be opened or
/// read.
pub(crate) fn read_bounded(path: &Path, most_bytes: u64) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    File::open(path)
        .ok()?
        .take(most_bytes)
        .read_to_end(&mut bytes)
        .ok()?;
    Some(bytes)
}
