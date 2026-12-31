//! What the routes of the library use, and the handler that serves them (CON-27.1).

use std::time::Duration;

use ceyx_activity_log::record::Recorder;
use ceyx_contracts::document::{DocumentIdentity, Identifier};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{Identity, Uuid};
use ceyx_delivery::CatalogOfPerson;
use ceyx_edits::CheckDefinition;
use ceyx_http_server::{
    FoundRoute, Handler, HttpMethod, InboundRequest, Reply, ReplyFuture, RequestHead,
};
use ceyx_index::library::{Freshness, LibraryIndex};
use ceyx_library::folder::{FolderActs, FolderReading, Witnesses};
use ceyx_library::import::ImportSlots;
use ceyx_roles::{DeclaredGroups, RoleGrants};
use ceyx_storage::draft::ApplyEdit;
use ceyx_storage::feed::FeedWriter;
use ceyx_storage::removal::CondemnedContent;
use ceyx_storage::sequence::StepWriter;
use ceyx_storage::tree::NameForm;
use ceyx_telemetry::Metrics;
use tokio::sync::Mutex;

use super::person::{LibraryPerson, LibrarySessions};
use crate::cursor::CursorKeys;

/// The handler of the routes of folders, entries, lists and search of one server: what they
/// read and write, each shared with the rest of the server (CON-27.1).
pub struct LibraryRoutes<'a> {
    /// The writer of steps of the server: its store, clock and randomness ports and feed
    /// identity (STO-3, ENG-4.2).
    pub writer: &'a StepWriter<'a>,
    /// The feed of the server (STO-5.1).
    pub feed: &'a Mutex<FeedWriter<'a>>,
    /// The recorder of the server (STO-8.1).
    pub recorder: &'a Recorder<'a>,
    /// The form of CNV-4.2 of names (STO-3.13).
    pub forms: &'a dyn NameForm,
    /// Which group grants which role (ROL-1.2).
    pub roles: &'a RoleGrants,
    /// The groups a grant may name (CON-17.1).
    pub declared: &'a DeclaredGroups,
    /// The condemned content the index holds (STO-9.6).
    pub condemned: &'a dyn CondemnedContent,
    /// The depth of folders, `limits.folder_depth` (CON-17.8).
    pub levels: usize,
    /// How long the trash bin keeps an item, `keep.trash` (CFG-6.2).
    pub keep_trash: Duration,
    /// The library in the index (STO-5.2).
    pub index: &'a LibraryIndex,
    /// How fresh the index is (STO-5.10).
    pub freshness: &'a (dyn Freshness + Sync),
    /// The imports running on the server (EXP-7.5).
    pub slots: &'a ImportSlots,
    /// The keys of the cursors (CON-31.2).
    pub cursors: &'a CursorKeys,
    /// The metrics, where an import is counted (ADM-6.11).
    pub metrics: &'a Metrics,
    /// Who asks, and the new owners of personal folders.
    pub sessions: &'a dyn LibrarySessions,
    /// The catalog of each person, for the names of the model a search finds (CON-16.15).
    pub catalogs: &'a dyn CatalogOfPerson,
    /// The check of a version (CON-6), which `publish` decides by (CON-16.7).
    pub check: &'a dyn CheckDefinition,
    /// Applies the edits of a draft (STO-6.2).
    pub edits: &'a dyn ApplyEdit,
}

/// The routes of the library, by the end of their pattern (CON-27.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Route {
    /// `GET /folders`.
    Folders,
    /// `GET /folders/{folder}`.
    Folder,
    /// `POST /folders`.
    CreateFolder,
    /// `POST /folders/{folder}/acts`.
    FolderAct,
    /// `GET /entries`.
    Entries,
    /// `POST /search`.
    Search,
    /// `POST /entries`.
    CreateEntry,
    /// `GET /entries/{entry}`.
    Entry,
    /// `POST /entries/{entry}/acts`.
    EntryAct,
    /// `GET /entries/{entry}/versions`.
    Versions,
    /// `GET /entries/{entry}/versions/{version}`.
    Version,
    /// `GET /entries/{entry}/draft`.
    Draft,
    /// `POST /entries/{entry}/check`.
    Check,
}

/// The route of `method` and `pattern`, if it is one of the library.
fn route_of(method: HttpMethod, pattern: &str) -> Option<Route> {
    let ends = |end: &str| pattern.ends_with(end);
    match method {
        HttpMethod::Get if ends("/folders") => Some(Route::Folders),
        HttpMethod::Get if ends("/folders/{folder}") => Some(Route::Folder),
        HttpMethod::Post if ends("/folders") => Some(Route::CreateFolder),
        HttpMethod::Post if ends("/folders/{folder}/acts") => Some(Route::FolderAct),
        HttpMethod::Get if ends("/entries") => Some(Route::Entries),
        HttpMethod::Post if ends("/search") => Some(Route::Search),
        HttpMethod::Post if ends("/entries") => Some(Route::CreateEntry),
        HttpMethod::Get if ends("/entries/{entry}") => Some(Route::Entry),
        HttpMethod::Post if ends("/entries/{entry}/acts") => Some(Route::EntryAct),
        HttpMethod::Get if ends("/entries/{entry}/versions") => Some(Route::Versions),
        HttpMethod::Get if ends("/entries/{entry}/versions/{version}") => Some(Route::Version),
        HttpMethod::Get if ends("/entries/{entry}/draft") => Some(Route::Draft),
        HttpMethod::Post if ends("/entries/{entry}/check") => Some(Route::Check),
        _ => None,
    }
}

/// The segment of the path of `target` at `from_end` segments from its end (0 the last), as it is
/// written there.
pub(super) fn path_segment(target: &str, from_end: usize) -> Option<&str> {
    let path = target.split('?').next().unwrap_or_default();
    path.rsplit('/').nth(from_end)
}

/// The `id` of the path of `target` at `from_end` segments from its end (0 the last): what
/// does not have the form of an `id` names nothing (CON-26.4, PRI-8).
pub(super) fn path_id(target: &str, from_end: usize) -> Option<Identifier> {
    path_segment(target, from_end).and_then(Identifier::parse)
}

/// The identity `identity` as the strong `ETag` of its document (CON-29.6): the identity is
/// `sha256:` and the digest its document was named by, so the digest is given back as it is.
pub(super) fn entity_tag_of(identity: &Identity) -> Option<DocumentIdentity> {
    let digits = identity.as_str().strip_prefix("sha256:")?;
    let mut digest = [0_u8; 32];
    for (byte, pair) in digest.iter_mut().zip(digits.as_bytes().chunks_exact(2)) {
        let pair = std::str::from_utf8(pair).ok()?;
        *byte = u8::from_str_radix(pair, 16).ok()?;
    }
    Some(DocumentIdentity::of(&[], &|_| digest))
}

impl<'a> LibraryRoutes<'a> {
    /// How folders are read.
    pub(super) fn reading(&self) -> FolderReading<'a> {
        FolderReading {
            store: self.writer.store,
            forms: self.forms,
            roles: self.roles,
            kept: self.index.kept_tree(),
        }
    }

    /// What the acts need.
    pub(super) fn acts(&self) -> FolderActs<'a> {
        FolderActs {
            reading: self.reading(),
            writer: self.writer,
            witnesses: Witnesses {
                recorder: self.recorder,
                feed: self.feed,
            },
            condemned: self.condemned,
            levels: self.levels,
            keep_trash: self.keep_trash,
        }
    }

    /// The person of the session of `head`.
    ///
    /// # Errors
    ///
    /// `not_signed_in` without a valid session (SGN-4.5).
    pub(super) async fn person_of(&self, head: &RequestHead) -> Result<LibraryPerson, Failure> {
        self.sessions.person_of(head).await
    }

    /// The reply to `request`, by its route.
    async fn reply(&self, request: InboundRequest) -> Reply {
        let FoundRoute::Route(found) = &request.route else {
            return Reply::failure(Failure::internal());
        };
        let Some(route) = route_of(found.method, found.pattern.as_str()) else {
            return Reply::failure(Failure::internal());
        };
        let person = match self.person_of(&request.head).await {
            Ok(person) => person,
            Err(failure) => return Reply::failure(failure),
        };
        match route {
            Route::Folders => self.list_folders(&person, &request.head).await,
            Route::Folder => self.read_folder(&person, &request.head).await,
            Route::CreateFolder => self.create_folder(&person, request).await,
            Route::FolderAct => self.folder_act(&person, request).await,
            Route::Entries => self.list_entries(&person, &request.head).await,
            Route::Search => self.search(&person, request).await,
            Route::CreateEntry => self.create_entry(&person, request).await,
            Route::Entry => self.read_entry(&person, &request.head).await,
            Route::EntryAct => self.entry_act(&person, request).await,
            Route::Versions => self.list_versions(&person, &request.head).await,
            Route::Version => self.read_version(&person, &request.head).await,
            Route::Draft => self.read_draft(&person, &request.head).await,
            Route::Check => self.check_entry(&person, request).await,
        }
    }
}

impl Handler for LibraryRoutes<'_> {
    fn handle(&self, request: InboundRequest) -> ReplyFuture<'_> {
        Box::pin(self.reply(request))
    }
}

/// The request identifier of `request` as the activity log names it (ERR-6.1).
pub(super) fn request_id_of(request: &InboundRequest) -> Result<Uuid, Failure> {
    Uuid::parse(&request.request_id.hyphenated().to_string()).ok_or_else(Failure::internal)
}
