//! The tests of the archive (STO-11.16, STO-11.18): writing, reading back and every refusal.

use std::io::Cursor;

use super::{ArchiveError, Entry, Refusal, read_archive, write_archive};

/// The signature of a local file header.
const LOCAL: [u8; 4] = *b"PK\x03\x04";

/// The signature of a central directory header.
const CENTRAL: [u8; 4] = *b"PK\x01\x02";

/// The signature of the end of the central directory.
const END: [u8; 4] = *b"PK\x05\x06";

/// The date field of 1980-01-01 in MS-DOS form.
const FIRST_DAY: u16 = 0x0021;

/// The three entries of the tests, in name order.
fn three() -> Vec<Entry> {
    vec![
        entry(
            "activity/2026-12-10/a/000000000/000000000001",
            b"first record",
        ),
        entry("content/aa/0", b"a dashboard"),
        entry("layout/000000000/000000000001", b"layout one"),
    ]
}

/// The entry `name` holding `bytes`.
fn entry(name: &str, bytes: &[u8]) -> Entry {
    Entry {
        name: name.to_owned(),
        bytes: bytes.to_vec(),
    }
}

/// The bytes of the archive of `entries`.
fn archive(entries: &[Entry]) -> Vec<u8> {
    write_archive(Cursor::new(Vec::new()), entries)
        .unwrap()
        .into_inner()
}

/// The entries of `bytes` read with a limit of 1 000 bytes for every name.
fn read(bytes: &[u8]) -> Result<Vec<Entry>, ArchiveError> {
    read_archive(Cursor::new(bytes.to_vec()), |_| 1_000)
}

/// The little-endian 16-bit field of `bytes` at `at`.
fn field(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([bytes[at], bytes[at + 1]])
}

/// The offsets of every header of `signature` in `bytes`.
fn headers(bytes: &[u8], signature: [u8; 4]) -> Vec<usize> {
    bytes
        .windows(4)
        .enumerate()
        .filter(|(_, window)| *window == signature)
        .map(|(at, _)| at)
        .collect()
}

/// Sets the 16-bit field at `local` of every local header and at `central` of every central
/// header of `bytes` to `value`, for the entry numbered `index` from 0.
fn set_field(bytes: &mut [u8], index: usize, local: usize, central: usize, value: u16) {
    let local_at = headers(bytes, LOCAL)[index] + local;
    let central_at = headers(bytes, CENTRAL)[index] + central;
    for at in [local_at, central_at] {
        bytes[at..at + 2].copy_from_slice(&value.to_le_bytes());
    }
}

/// Renames the entry numbered `index` to `name`, of the same length, in both its headers.
fn rename(bytes: &mut [u8], index: usize, name: &str) {
    let local_at = headers(bytes, LOCAL)[index] + 30;
    let central_at = headers(bytes, CENTRAL)[index] + 46;
    for at in [local_at, central_at] {
        bytes[at..at + name.len()].copy_from_slice(name.as_bytes());
    }
}

/// The refusal of `result`.
fn refusal(result: Result<Vec<Entry>, ArchiveError>) -> (Refusal, Option<String>) {
    match result {
        Err(ArchiveError::Refused { refusal, entry }) => (refusal, entry),
        other => panic!("not refused: {other:?}"),
    }
}

#[test]
fn sto_11_16_entries_written_are_read_back_in_their_order() {
    let bytes = archive(&three());
    assert_eq!(read(&bytes).unwrap(), three());
}

#[test]
fn sto_11_16_two_writes_of_one_entries_give_the_same_bytes() {
    assert_eq!(archive(&three()), archive(&three()));
    let single = [entry("content/aa/0", b"a dashboard")];
    assert_eq!(archive(&single), archive(&single));
}

#[test]
fn sto_11_16_every_entry_is_stored_dated_1980_without_extra_field_or_comment() {
    let bytes = archive(&three());
    let locals = headers(&bytes, LOCAL);
    let centrals = headers(&bytes, CENTRAL);
    assert_eq!((locals.len(), centrals.len()), (3, 3));
    for at in locals {
        assert_eq!(field(&bytes, at + 8), 0, "method");
        assert_eq!(field(&bytes, at + 10), 0, "time");
        assert_eq!(field(&bytes, at + 12), FIRST_DAY, "date");
        assert_eq!(field(&bytes, at + 28), 0, "extra field");
    }
    for at in centrals {
        assert_eq!(field(&bytes, at + 10), 0, "method");
        assert_eq!(field(&bytes, at + 12), 0, "time");
        assert_eq!(field(&bytes, at + 14), FIRST_DAY, "date");
        assert_eq!(field(&bytes, at + 30), 0, "extra field");
        assert_eq!(field(&bytes, at + 32), 0, "comment");
    }
    let end = headers(&bytes, END)[0];
    assert_eq!(field(&bytes, end + 20), 0, "archive comment");
    assert_eq!(end + 22, bytes.len());
}

#[test]
fn sto_11_16_the_bytes_do_not_depend_on_the_platform() {
    let bytes = archive(&three());
    for at in headers(&bytes, CENTRAL) {
        assert_eq!(bytes[at + 5], 3, "made by Unix");
        assert_eq!(
            &bytes[at + 38..at + 42],
            &(0o100_644_u32 << 16).to_le_bytes()
        );
    }
}

#[test]
fn sto_11_18_a_file_that_is_not_a_zip_is_refused() {
    assert_eq!(refusal(read(b"not an archive")), (Refusal::NotZip, None));
}

#[test]
fn sto_11_18_an_entry_whose_bytes_changed_is_refused() {
    let mut bytes = archive(&three());
    let at = bytes.windows(11).position(|w| w == b"a dashboard").unwrap();
    bytes[at] ^= 0x01;
    assert_eq!(refusal(read(&bytes)).0, Refusal::NotZip);
}

#[test]
fn sto_11_18_a_compressed_entry_is_refused_with_its_name() {
    let mut bytes = archive(&three());
    set_field(&mut bytes, 1, 8, 10, 8);
    assert_eq!(
        refusal(read(&bytes)),
        (Refusal::Compressed, Some("content/aa/0".to_owned()))
    );
}

#[test]
fn sto_11_18_an_encrypted_entry_is_refused_with_its_name() {
    let mut bytes = archive(&three());
    set_field(&mut bytes, 2, 6, 8, 1);
    assert_eq!(
        refusal(read(&bytes)),
        (
            Refusal::Encrypted,
            Some("layout/000000000/000000000001".to_owned())
        )
    );
}

#[test]
fn sto_11_18_a_directory_entry_is_refused_with_its_name() {
    let entries = [entry("content/aa/0", b""), entry("content/bb/0", b"")];
    let mut bytes = archive(&entries);
    rename(&mut bytes, 1, "content/bbb/");
    assert_eq!(refusal(read(&bytes)).0, Refusal::Directory);
}

#[test]
fn sto_11_18_two_entries_of_one_name_are_refused() {
    let entries = [entry("content/aa/0", b"one"), entry("content/bb/0", b"two")];
    let mut bytes = archive(&entries);
    rename(&mut bytes, 1, "content/aa/0");
    assert_eq!(refusal(read(&bytes)).0, Refusal::DuplicateName);
}

#[test]
fn sto_11_18_an_entry_over_the_limit_of_its_name_is_refused_before_it_is_read() {
    let bytes = archive(&three());
    let limited = read_archive(Cursor::new(bytes.clone()), |name| {
        if name.starts_with("content/") {
            10
        } else {
            1_000
        }
    });
    assert_eq!(
        refusal(limited),
        (Refusal::TooLarge, Some("content/aa/0".to_owned()))
    );
    let exact = read_archive(Cursor::new(bytes), |name| {
        if name.starts_with("content/") {
            11
        } else {
            1_000
        }
    });
    assert_eq!(exact.unwrap(), three());
}
