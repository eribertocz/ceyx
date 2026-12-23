//! The comparison of an archive with its file, piece by piece (REL-4.4).

use std::cell::Cell;
use std::io::{Cursor, Read, Result, Seek, SeekFrom, Write};
use std::rc::Rc;

use ceyx_archive::{Entry, write_archive};

use crate::backup::same_bytes::{MOST_DIFFERENT, PIECE_BYTES, SameBytes};

/// A file that notes the most bytes asked of it at once.
struct Measured {
    /// Its bytes.
    bytes: Cursor<Vec<u8>>,
    /// The most bytes asked at once.
    largest: Rc<Cell<usize>>,
}

impl Read for Measured {
    fn read(&mut self, buffer: &mut [u8]) -> Result<usize> {
        self.largest.set(self.largest.get().max(buffer.len()));
        self.bytes.read(buffer)
    }
}

impl Seek for Measured {
    fn seek(&mut self, to: SeekFrom) -> Result<u64> {
        self.bytes.seek(to)
    }
}

/// Two entries, the second of 3 MiB.
fn entries() -> Vec<Entry> {
    let large = (0..3 * 1_024 * 1_024_u32)
        .map(|index| u8::try_from(index % 251).unwrap())
        .collect();
    vec![
        Entry {
            name: "content/aa/0".to_owned(),
            bytes: b"small".to_vec(),
        },
        Entry {
            name: "content/bb/0".to_owned(),
            bytes: large,
        },
    ]
}

/// Whether `held` is the archive of [`entries`], and the most bytes asked of it at once.
fn compared(held: Vec<u8>) -> (bool, usize) {
    let largest = Rc::new(Cell::new(0));
    let mut same = SameBytes::new(Measured {
        bytes: Cursor::new(held),
        largest: Rc::clone(&largest),
    });
    write_archive(&mut same, &entries()).unwrap();
    assert!(same.different() <= MOST_DIFFERENT + PIECE_BYTES);
    (same.finish().unwrap(), largest.get())
}

#[test]
fn rel_4_4_a_large_archive_is_compared_in_pieces_of_64_kib() {
    let archive = write_archive(Cursor::new(Vec::new()), &entries())
        .unwrap()
        .into_inner();
    let (same, largest) = compared(archive.clone());
    assert!(same);
    assert!(largest <= PIECE_BYTES, "{largest}");
    assert!(archive.len() > 40 * largest);

    for position in [0, 14, 50, archive.len() / 2, archive.len() - 1] {
        let mut changed = archive.clone();
        changed[position] ^= 1;
        assert!(!compared(changed).0, "{position}");
    }
    let mut longer = archive.clone();
    longer.push(0);
    assert!(!compared(longer).0);
    assert!(!compared(archive[..archive.len() - 1].to_vec()).0);
    assert!(!compared(vec![0; archive.len()]).0, "another file");
}

#[test]
fn rel_4_4_a_place_that_is_written_again_is_compared_again() {
    let mut same = SameBytes::new(Cursor::new(b"abcdef".to_vec()));
    same.write_all(b"a??def").unwrap();
    assert_eq!(same.different(), 2);
    same.seek(SeekFrom::Start(1)).unwrap();
    same.write_all(b"bc").unwrap();
    assert_eq!(same.different(), 0);
    assert_eq!(same.stream_position().unwrap(), 3);
    assert_eq!(same.seek(SeekFrom::End(-1)).unwrap(), 5);
    assert!(same.seek(SeekFrom::Current(-6)).is_err());
    assert!(same.finish().unwrap());
}

/// A file that cannot be read.
struct Broken;

impl Read for Broken {
    fn read(&mut self, _: &mut [u8]) -> Result<usize> {
        Err(std::io::Error::other("broken"))
    }
}

impl Seek for Broken {
    fn seek(&mut self, _: SeekFrom) -> Result<u64> {
        Ok(0)
    }
}

#[test]
fn rel_4_4_a_file_that_cannot_be_read_is_no_damage() {
    let mut same = SameBytes::new(Broken);
    write_archive(&mut same, &entries()).unwrap();
    assert!(same.finish().is_err());
}
