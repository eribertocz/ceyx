//! The data the records are measured on (PRF-8.4): the 10 000 folders and the 100 000 items of
//! STO-12.21, written by the same code from the same seed as the rows of STO-12, with one folder
//! of 1 000 items.

use ceyx_clock_and_randomness::{Clock, ManualClock, WallTime};
use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::Failure;

use crate::data::{
    DATA_NANOSECONDS, DataSize, Folders, write_folders, write_personal_entries,
    write_shared_entries,
};
use crate::items::ItemSize;
use crate::library::{LibraryServer, NoneCondemned, kept};
use crate::memory_store::MemoryStore;
use crate::seeded::SeededRandomness;
use crate::texts::Words;

/// The seed of the data (STO-12.21).
pub(crate) const SEED: u64 = 20_261_222;

/// The data, written in memory.
pub(crate) struct LibraryData {
    /// The objects.
    pub(crate) store: &'static MemoryStore,
    /// The server that wrote them.
    pub(crate) server: LibraryServer,
    /// The words of its texts.
    pub(crate) words: Words,
    /// The folder of 1 000 items.
    pub(crate) large: Identifier,
    /// Folders of a few items.
    pub(crate) folders: Vec<Identifier>,
    /// Items of these folders.
    pub(crate) entries: Vec<Identifier>,
    /// How many items there are in all.
    pub(crate) items: usize,
}

impl LibraryData {
    /// Writes the data of `size`, the same on every run: its clock stands still and its
    /// randomness has a fixed seed. The items of the last shared folders are all in one of them,
    /// `large` of them, so that the whole has the items `size` says.
    ///
    /// # Errors
    ///
    /// The failure of an act; [`Failure::internal`] for a size with fewer items than `large`.
    pub(crate) async fn of(size: DataSize, large: usize) -> Result<Self, Failure> {
        let store: &'static MemoryStore = kept(MemoryStore::default());
        let then = WallTime::from_unix_nanoseconds(DATA_NANOSECONDS);
        let clock: &'static dyn Clock = kept(ManualClock::new(then));
        let randomness = kept(SeededRandomness::new(SEED));
        let words = Words::new(randomness)?;
        let server = LibraryServer::start(store, clock, randomness, kept(NoneCondemned)).await?;
        // The personal folders first, while the tree is small.
        write_personal_entries(&server, &words, size, ItemSize::Reference).await?;
        let mut folders = write_folders(&server, &words, size).await?.shared;
        let emptied = large / size.in_each;
        let left = folders.len().checked_sub(emptied);
        let last = folders.split_off(left.ok_or_else(Failure::internal)?);
        let full = Folders { shared: folders };
        let entries = write_shared_entries(&server, &words, &full, size, ItemSize::Reference);
        let entries = entries.await?;
        let large_folder = last.first().cloned().ok_or_else(Failure::internal)?;
        let one = Folders {
            shared: vec![large_folder.clone()],
        };
        let in_one = DataSize {
            in_each: large,
            ..size
        };
        write_shared_entries(&server, &words, &one, in_one, ItemSize::Reference).await?;
        let items = size.people * size.in_each + entries.len() + large;
        Ok(Self {
            store,
            server,
            words,
            large: large_folder,
            folders: full.shared,
            entries,
            items,
        })
    }
}
