//! The rows on the data of STO-12.21: a server starting on it (STO-12.7), then its lists,
//! searches and memory (STO-12.5, STO-12.6), with reference items, and the last two again with
//! the largest indexed items.

use ceyx_clock_and_randomness::{Clock, ManualClock, WallTime};
use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::Failure;
use ceyx_index::library::LibraryIndex;

use crate::data::{
    DATA_NANOSECONDS, DataSize, write_folders, write_personal_entries, write_shared_entries,
};
use crate::index_rows::{Asked, list_and_search, memory};
use crate::items::ItemSize;
use crate::library::{LibraryServer, NoneCondemned, kept};
use crate::memory::{peak_from_here, peak_resident_mebibytes};
use crate::memory_store::MemoryStore;
use crate::reference::beside_the_reference;
use crate::report::Row;
use crate::run::Run;
use crate::seeded::SeededRandomness;
use crate::start_row::{holds_changes, snapshot_of, time_start, write_changes};
use crate::texts::Words;

/// The seed of the data (STO-12.21).
const SEED: u64 = 20_261_222;

/// The installation of the rows of the reference items.
const LIBRARY: &str = "library";

/// The data, written in memory.
pub(crate) struct Written {
    /// The objects.
    store: &'static MemoryStore,
    /// The server that wrote it.
    server: LibraryServer,
    /// Its words.
    words: Words,
    /// The shared folders.
    folders: Vec<Identifier>,
    /// The entries of the shared folders.
    entries: Vec<Identifier>,
}

/// Writes the data of `size` with items of `item` in memory (STO-12.21), the same on every run:
/// its clock stands still and its randomness has a fixed seed.
///
/// # Errors
///
/// The failure of an act.
pub(crate) async fn write_data(size: DataSize, item: ItemSize) -> Result<Written, Failure> {
    let store: &'static MemoryStore = kept(MemoryStore::default());
    let then = WallTime::from_unix_nanoseconds(DATA_NANOSECONDS);
    let clock: &'static dyn Clock = kept(ManualClock::new(then));
    let randomness: &'static SeededRandomness = kept(SeededRandomness::new(SEED));
    let words = Words::new(randomness)?;
    let server = LibraryServer::start(store, clock, randomness, kept(NoneCondemned)).await?;
    // The personal folders first, while the tree is small.
    write_personal_entries(&server, &words, size, item).await?;
    let folders = write_folders(&server, &words, size).await?;
    let entries = write_shared_entries(&server, &words, &folders, size, item).await?;
    Ok(Written {
        store,
        server,
        words,
        folders: folders.shared,
        entries,
    })
}

/// The rows of the reference items, on `written`: the starts, the lists and searches, of `times`
/// each, and the memory.
pub(crate) async fn measure_reference(
    run: &Run,
    written: Result<Written, Failure>,
    times: usize,
) -> Vec<Row> {
    let measured = match written {
        Ok(written) => reference_rows(run, written, times).await,
        Err(failure) => Err(failure),
    };
    measured.unwrap_or_else(|failure| vec![Row::unmeasured("STO-12.7", &failure)])
}

/// As [`measure_reference`].
async fn reference_rows(run: &Run, written: Written, times: usize) -> Result<Vec<Row>, Failure> {
    let installation = run.installation(LIBRARY);
    run.copy(MemoryStore::of(written.store.take()?), &installation)
        .await?;
    let without = time_start(run, &installation, None).await?;
    let snapshot = snapshot_of(&without.server.index, &*installation).await?;
    drop(without.server);
    let changed = write_changes(run, &installation, &written.entries).await?;
    let before = peak_from_here();
    let mut with = time_start(run, &installation, Some(&snapshot)).await?;
    if !holds_changes(&with.server.index, changed)? {
        let missed = "every change after the snapshot in the index";
        with.row.failures.push(missed.to_owned());
    }
    let after = peak_resident_mebibytes();
    let asked = Asked {
        index: &with.server.index,
        roles: with.server.library.roles,
        folders: &written.folders,
        words: &written.words,
        times,
    };
    let (item, store) = (ItemSize::Reference, with.store);
    let lists = list_and_search(run, &asked, item, &|| store.requests());
    let held = memory(&with.server.index, item, before, after);
    let beside = beside_the_reference(run, LIBRARY, &snapshot, with.time).await;
    Ok(vec![without.row, with.row, beside, lists, held])
}

/// The rows of the largest indexed items, on `written`: the lists and searches, of `times` each,
/// and the memory.
pub(crate) async fn measure_largest(
    run: &Run,
    written: Result<Written, Failure>,
    times: usize,
) -> Vec<Row> {
    let measured = match written {
        Ok(written) => largest_rows(run, written, times).await,
        Err(failure) => Err(failure),
    };
    measured.unwrap_or_else(|failure| vec![Row::unmeasured("STO-12.6", &failure)])
}

/// As [`measure_largest`]. The index is built from the data in memory: these rows make no storage
/// request.
async fn largest_rows(run: &Run, written: Written, times: usize) -> Result<Vec<Row>, Failure> {
    let item = ItemSize::Largest;
    let before = peak_from_here();
    let index = LibraryIndex::new();
    index.rebuild(written.store, written.server.forms).await?;
    drop(written.store.take()?);
    let after = peak_resident_mebibytes();
    let asked = Asked {
        index: &index,
        roles: written.server.roles,
        folders: &written.folders,
        words: &written.words,
        times,
    };
    Ok(vec![
        list_and_search(run, &asked, item, &|| 0),
        memory(&index, item, before, after),
    ])
}
