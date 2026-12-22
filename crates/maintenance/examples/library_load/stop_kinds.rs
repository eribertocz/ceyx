//! The kinds of write of 0.3.0 a server is stopped in (STO-12.23): how each is made, and how
//! another server finishes it.

use ceyx_activity_log::record::{Act, Actor, Change, Door, RecordedAct};
use ceyx_clock_and_randomness::new_identifier;
use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{ActivityRecordPersonIdentity, Uuid};
use ceyx_library::entry::{EntryChange, read_entry};
use ceyx_library::folder::personal_folder_id;
use ceyx_storage::claim::{ClaimHolders, ClaimKind, ClaimName, claim_name};
use ceyx_storage::store::{ObjectStore, StoreFuture};
use ceyx_storage::tree::{FolderOwner, NameForm, read_tree};

use crate::cleaning::CleaningServer;
use crate::data::change_entry;
use crate::library::LibraryServer;
use crate::people::Someone;
use crate::small::create_folder;

/// The name the acts of the row give.
const NEW_NAME: &str = "Given by the stopped server";

/// A kind of write (STO-12.23).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    /// An act of an entry: its name changed, claimed first.
    EntryAct,
    /// An act of a folder, with its step of the folder tree.
    FolderAct,
    /// A name claim alone.
    NameClaim,
    /// A step of the activity log.
    ActivityStep,
    /// The turn of cleaning that condemns.
    Condemn,
    /// The turn of cleaning that deletes.
    Delete,
}

impl Kind {
    /// Every kind.
    pub(crate) const EVERY: [Self; 6] = [
        Self::EntryAct,
        Self::FolderAct,
        Self::NameClaim,
        Self::ActivityStep,
        Self::Condemn,
        Self::Delete,
    ];

    /// How the report names it.
    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::EntryAct => "entry",
            Self::FolderAct => "folder",
            Self::NameClaim => "claim",
            Self::ActivityStep => "activity",
            Self::Condemn => "condemn",
            Self::Delete => "delete",
        }
    }

    /// Whether it is a cleaning turn.
    pub(crate) const fn cleans(self) -> bool {
        matches!(self, Self::Condemn | Self::Delete)
    }
}

/// The server that is stopped: it acts, and it cleans.
pub(crate) struct WritingServer {
    /// What its acts use.
    pub(crate) library: LibraryServer,
    /// What its turns use.
    pub(crate) cleaning: CleaningServer,
}

/// The entries as the claims of their names read them (CON-16.3).
struct Holders<'a> {
    /// The store.
    store: &'a dyn ObjectStore,
    /// The form of names.
    forms: &'a dyn NameForm,
}

impl ClaimHolders for Holders<'_> {
    fn holds<'a>(&'a self, item: &'a Identifier, claim: &'a ClaimName) -> StoreFuture<'a, bool> {
        Box::pin(async move {
            let Some(stored) = read_entry(self.store, item).await? else {
                return Ok(false);
            };
            let form = self.forms.form(&stored.state.name);
            let held = ClaimName::new(&stored.state.folder, ClaimKind::Dashboard, &form)?;
            Ok(stored.state.trash.is_none() && held == *claim)
        })
    }
}

/// Makes the write of `kind` through `server`, on the entries `entries` of the first author.
///
/// # Errors
///
/// The failure of the write.
pub(crate) async fn write(
    kind: Kind,
    server: &WritingServer,
    entries: &[Identifier],
) -> Result<(), Failure> {
    let library = &server.library;
    match kind {
        Kind::EntryAct => rename(library, entries.first()).await,
        Kind::FolderAct => create_folder(library, NEW_NAME).await.map(|_| ()),
        Kind::NameClaim => claim(library, entries.get(1)).await,
        Kind::ActivityStep => record(library).await,
        Kind::Condemn | Kind::Delete => server.cleaning.turn().await.map(|_| ()),
    }
}

/// Finishes the write of `kind` through `library`, another server than the one stopped: what the
/// write was to do is done, whether the stopped server did it or not. Cleaning is finished by
/// its later turns.
///
/// # Errors
///
/// The failure of the act; `CYX_LIB_NAME_TAKEN` while a claim of the stopped server is younger
/// than 10 seconds (STO-3.12).
pub(crate) async fn finish(
    kind: Kind,
    library: &LibraryServer,
    entries: &[Identifier],
) -> Result<(), Failure> {
    match kind {
        // For a claim, another entry takes the name: no step names the claim, so it is over.
        Kind::EntryAct | Kind::NameClaim => rename(library, entries.first()).await,
        Kind::FolderAct => match create_folder(library, NEW_NAME).await {
            Err(failure) if failure.code_text() == ErrorCode::LIB_NAME_TAKEN.as_str() => {
                holds_folder(library).await
            }
            created => created.map(|_| ()),
        },
        Kind::ActivityStep => record(library).await,
        Kind::Condemn | Kind::Delete => Ok(()),
    }
}

/// Gives the entry `id` the name of the row.
async fn rename(library: &LibraryServer, id: Option<&Identifier>) -> Result<(), Failure> {
    let change = EntryChange::Rename {
        name: NEW_NAME.to_owned(),
        description: None,
    };
    let id = id.ok_or_else(Failure::internal)?;
    change_entry(library, &Someone::author(0), id, change).await
}

/// Claims the name of the row for the entry `id`, without the step that would name the claim.
async fn claim(library: &LibraryServer, id: Option<&Identifier>) -> Result<(), Failure> {
    let author = Someone::author(0);
    let folder = personal_folder_id(&FolderOwner {
        issuer: author.person().issuer.clone(),
        subject: author.person().subject.clone(),
    })?;
    let form = library.forms.form(NEW_NAME);
    let claim = ClaimName::new(&folder, ClaimKind::Dashboard, &form)?;
    let holders = Holders {
        store: library.store,
        forms: library.forms,
    };
    let id = id.ok_or_else(Failure::internal)?;
    claim_name(library.writer, &holders, &claim, id)
        .await
        .map(|_| ())
}

/// Writes a record in the activity log of `library`.
async fn record(library: &LibraryServer) -> Result<(), Failure> {
    let author = Someone::author(0);
    let request = new_identifier(library.writer.clock, library.writer.randomness)?;
    let act = Act {
        act: RecordedAct::Endorse,
        actor: Actor::Person(ActivityRecordPersonIdentity {
            issuer: author.person().issuer.clone(),
            subject: author.person().subject.clone(),
        }),
        door: Door::Browser,
        object: None,
        change: Change {
            before: None,
            after: None,
        },
        request_id: Uuid::parse(&request.hyphenated().to_string()).ok_or_else(Failure::internal)?,
    };
    library.recorder.attempted(&act).await.map(|_| ())
}

/// Whether the folder tree holds the folder of the row, once.
///
/// # Errors
///
/// `CYX_LIB_NOT_FOUND` when it does not; the failure of storage.
async fn holds_folder(library: &LibraryServer) -> Result<(), Failure> {
    let tree = read_tree(library.store, library.forms).await?;
    let held = tree.folders().filter(|folder| folder.name == NEW_NAME);
    if held.count() == 1 {
        Ok(())
    } else {
        Err(Failure::new(ErrorCode::LIB_NOT_FOUND))
    }
}
