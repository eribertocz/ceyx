//! The tests of snapshots (STO-5.5, STO-5.16, CON-54, CON-55), on the store in memory of the
//! tests of the library: writing and reading, damaged parts, limits, and the start.

mod damaged;
mod start;
mod writing;

use ceyx_contracts::generated::Uuid;
use ceyx_storage::sequence::{SequenceName, StepNumber, StepPlace};

use super::{FeedPosition, IndexContent, Positions, index_content};
use crate::library::LibraryIndex;
use crate::library::tests::start::library_in;
use crate::library::tests::{MemoryStore, Ports, hand, name};

/// The session of the tests.
const SESSION: &str = "sessions/630dcd2966c4336691125448bbb25b4ff412a49c732db2c8abc1b8581bd710dd";

/// The positions of the tests, out of order.
fn positions() -> Positions {
    Positions {
        registry: 4,
        feeds: vec![
            FeedPosition {
                server: Uuid::parse("01938f2a-0000-7000-8000-000000000002").unwrap(),
                number: 37,
            },
            FeedPosition {
                server: Uuid::parse("01938f2a-0000-7000-8000-000000000001").unwrap(),
                number: 412,
            },
        ],
        unsettled: vec![
            place("entries/d_sales_overview", 3),
            place("entries/d_a", 4),
        ],
    }
}

/// Step `number` of `sequence`.
fn place(sequence: &str, number: u64) -> StepPlace {
    StepPlace {
        sequence: name(sequence),
        number: StepNumber::new(number).unwrap(),
    }
}

/// The session of the tests, at its step 2.
fn sessions() -> Vec<StepPlace> {
    vec![place(SESSION, 2)]
}

/// A store holding the library of the tests, and the index built from its feeds.
async fn indexed() -> (MemoryStore, LibraryIndex) {
    let (store, ports, index) = (MemoryStore::default(), Ports::new(), LibraryIndex::new());
    let records = library_in(&store, &ports).await;
    hand(&index, &store, &records).await;
    (store, index)
}

/// The content of a snapshot of `index`, at `positions`, with the session of the tests.
fn content_of(index: &LibraryIndex, positions: Positions) -> IndexContent {
    index_content(index, &sessions(), positions).unwrap()
}

/// The names of the sequences of `content`, in increasing byte order.
fn names_of(content: &IndexContent) -> Vec<SequenceName> {
    let mut names: Vec<SequenceName> = content
        .sequences
        .iter()
        .map(|sequence| sequence.sequence.clone())
        .collect();
    names.sort();
    names
}

/// The 64 lowercase hexadecimal digits of the SHA-256 of `name`.
fn digits_of(name: &ceyx_storage::sequence::ContentName) -> String {
    use std::fmt::Write as _;
    name.digest().iter().fold(String::new(), |mut text, byte| {
        let _ = write!(text, "{byte:02x}");
        text
    })
}
