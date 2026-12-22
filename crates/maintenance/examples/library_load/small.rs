//! The small installation of the rows about writes (STO-12.9, STO-12.10): a personal folder with
//! three entries, a shared folder, and in the trash bin, past their time, an entry and a folder
//! with an entry, all written through the acts of the library.

use std::sync::Arc;

use ceyx_clock_and_randomness::{Clock, ManualClock, Randomness};
use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::Failure;
use ceyx_library::entry::EntryChange;
use ceyx_library::folder::{TreeRequest, read_folder, run_tree_act};
use ceyx_library::import::{ImportRequest, ImportSlots, run_import};
use ceyx_roles::Role;
use ceyx_storage::store::ObjectStore;

use crate::data::{change_entry, grant};
use crate::items::{ItemSize, ItemTexts, file_of};
use crate::library::{LibraryServer, NoUses, NoneCondemned, kept};
use crate::memory_store::MemoryStore;
use crate::people::{Someone, team};
use crate::run::{Run, ShiftedClock};
use crate::texts::Words;

/// How long ago the data was written, in hours: 40 days, so that what went to the trash bin then
/// is past its 30 days (CON-16.8).
const HOURS_AGO: i64 = -40 * 24;

/// The team that may edit the shared folders.
const EDITORS: usize = 1;

/// A small installation in the object store.
pub(crate) struct Small {
    /// Its store, without a delay.
    pub(crate) installation: Arc<dyn ObjectStore>,
    /// The entries of the personal folder of the first author.
    pub(crate) entries: Vec<Identifier>,
}

/// What a small installation holds, in memory.
pub(crate) struct SmallData {
    /// The objects.
    pub(crate) store: &'static MemoryStore,
    /// The entries of the personal folder of the first author.
    pub(crate) entries: Vec<Identifier>,
}

/// A server of the library over a new store in memory, its clock standing still 40 days ago.
///
/// # Errors
///
/// The failure of its start.
pub(crate) async fn server_in_memory(
    clock: &'static dyn Clock,
    randomness: &'static dyn Randomness,
) -> Result<(&'static MemoryStore, LibraryServer), Failure> {
    let store: &'static MemoryStore = kept(MemoryStore::default());
    let then = ShiftedClock::new(clock, HOURS_AGO).wall_time();
    let clock: &'static ManualClock = kept(ManualClock::new(then));
    let server = LibraryServer::start(store, clock, randomness, kept(NoneCondemned)).await?;
    Ok((store, server))
}

/// Imports a reference item into `folder`, or into the personal folder of `who` for `None`.
///
/// # Errors
///
/// The failure of the act.
pub(crate) async fn import(
    server: &LibraryServer,
    words: &Words,
    who: &Someone,
    folder: Option<&Identifier>,
) -> Result<Identifier, Failure> {
    let texts = ItemTexts::new(words, server.writer.randomness, ItemSize::Reference)?;
    let file = file_of(&texts)?;
    let request = ImportRequest {
        file: &file,
        folder,
    };
    let (requester, slots) = (who.requester(server)?, ImportSlots::new(1));
    run_import(server.acts(), &requester, &slots, request, &NoUses)
        .await
        .map(|made| made.id)
        .map_err(|refused| refused.failure)
}

/// Creates the shared folder `name` at the top, by an administrator.
///
/// # Errors
///
/// The failure of the act.
pub(crate) async fn create_folder(
    server: &LibraryServer,
    name: &str,
) -> Result<Identifier, Failure> {
    let request = TreeRequest::Create {
        parent: None,
        name: name.to_owned(),
    };
    let admin = Someone::administrator();
    run_tree_act(server.acts(), &admin.requester(server)?, &request).await
}

/// Writes in memory what a small installation holds.
///
/// # Errors
///
/// The failure of an act.
pub(crate) async fn small_data(run: &Run) -> Result<SmallData, Failure> {
    let (store, server) = server_in_memory(run.clock, run.randomness).await?;
    let words = Words::new(run.randomness)?;
    let (author, admin) = (Someone::author(0), Someone::administrator());
    let mut entries = Vec::new();
    for _ in 0..4 {
        entries.push(import(&server, &words, &author, None).await?);
    }
    let deleted = entries.pop().ok_or_else(Failure::internal)?;
    change_entry(&server, &author, &deleted, EntryChange::Delete).await?;
    let editor = Someone::new("mara", Role::Author, &["authors".to_owned(), team(EDITORS)]);
    for (name, trashed) in [("Kept", false), ("Past its time", true)] {
        let folder = create_folder(&server, name).await?;
        grant(&server, &admin, &folder, std::iter::once(EDITORS)).await?;
        import(&server, &words, &editor, Some(&folder)).await?;
        if trashed {
            let requester = admin.requester(&server)?;
            let read = read_folder(server.acts().reading, &requester.viewer, &folder).await?;
            let request = TreeRequest::Delete {
                folder,
                on: read.identity,
            };
            run_tree_act(server.acts(), &requester, &request).await?;
        }
    }
    Ok(SmallData { store, entries })
}

/// A small installation of its own, `name`, in the object store of `run`.
///
/// # Errors
///
/// The failure of an act or of the copy.
pub(crate) async fn small_installation(run: &Run, name: &str) -> Result<Small, Failure> {
    let data = small_data(run).await?;
    let installation = run.installation(name);
    run.copy(data.store.copy()?, &installation).await?;
    Ok(Small {
        installation,
        entries: data.entries,
    })
}
