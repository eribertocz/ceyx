//! Who asks a route of the library, as the composition root gives it from the session of the
//! request (SGN-4.5, ROL-9.1).

use std::future::Future;
use std::pin::Pin;

use ceyx_activity_log::record::Door;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::Uuid as ContractUuid;
use ceyx_http_server::RequestHead;
use ceyx_library::folder::{NewOwner, Requester, Viewer};
use ceyx_roles::{Acting, Asker, Groups, Person, Role};
use ceyx_storage::tree::FolderOwner;
use ceyx_text::collation::InterfaceLanguage;

use crate::cursor::CursorList;

/// The person of the session of a request, as the library takes them.
#[derive(Clone, Debug)]
pub struct LibraryPerson {
    /// The person.
    pub person: Person,
    /// The role of the session (ROL-1.4).
    pub role: Role,
    /// The groups of the session (ROL-1.1).
    pub groups: Groups,
    /// Whether the session is of kind `screen`: the actions of a Reader (ROL-2.6).
    pub screen: bool,
    /// Their name in `ceyx.person`, if any (ROL-10.2).
    pub name: Option<String>,
    /// The language of the interface, for the order `name` (CNV-4.3, CON-31.2).
    pub language: InterfaceLanguage,
}

impl LibraryPerson {
    /// The session as Roles takes it.
    #[must_use]
    pub fn asker(&self) -> Asker<'_> {
        Asker {
            person: &self.person,
            role: self.role,
            groups: &self.groups,
            acting: if self.screen {
                Acting::Screen
            } else {
                Acting::Person
            },
        }
    }

    /// The list the route `route` answers this person, asked with `parameters` (CON-31.2).
    pub(super) fn list<'a>(&'a self, route: &'a str, parameters: &'a [u8]) -> CursorList<'a> {
        CursorList {
            route,
            issuer: &self.person.issuer,
            subject: &self.person.subject,
            parameters,
        }
    }

    /// The person as a viewer of the library.
    #[must_use]
    pub fn viewer(&self) -> Viewer<'_> {
        Viewer {
            asker: self.asker(),
            name: self.name.as_deref(),
        }
    }

    /// The person asking an act through the browser, in the request `request_id`.
    #[must_use]
    pub fn requester(&self, request_id: ContractUuid) -> Requester<'_> {
        Requester {
            viewer: self.viewer(),
            door: Door::Browser,
            request_id,
        }
    }
}

/// The future of a [`LibraryPerson`].
pub type PersonFuture<'request> =
    Pin<Box<dyn Future<Output = Result<LibraryPerson, Failure>> + Send + 'request>>;

/// The future of the new owner of a reassigned personal folder.
pub type OwnerFuture<'request> =
    Pin<Box<dyn Future<Output = Result<Option<NewOwner>, Failure>> + Send + 'request>>;

/// What an act of the library that was done acted on, as the server that made it tells its
/// own event streams at once (CON-14.13).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ActedOn {
    /// An entry: an act of CON-16.12 or an import (CON-16.11).
    Entry(ceyx_contracts::document::Identifier),
    /// The tree of folders: an act of CON-17.10.
    Folders,
    /// The grants of a folder: `set_grants`.
    Grants(ceyx_contracts::document::Identifier),
}

/// What the routes of the library need of the server, which the composition root gives.
pub trait LibrarySessions: Send + Sync {
    /// The person of the valid session of `head` (SGN-4.5).
    ///
    /// # Errors
    ///
    /// `not_signed_in` without a valid session; the failure of storage.
    fn person_of<'request>(&'request self, head: &'request RequestHead) -> PersonFuture<'request>;

    /// The person `owner` as the new owner of a reassigned personal folder: their name and
    /// role (ROL-10.5); `None` when no person of that identity is known.
    ///
    /// # Errors
    ///
    /// The failure of storage.
    fn new_owner<'request>(&'request self, owner: &'request FolderOwner) -> OwnerFuture<'request>;

    /// An act on `on` was done by this server: its event streams are told at once, without
    /// waiting for its feed (CON-14.13). By default nothing is told.
    fn acted(&self, on: ActedOn) {
        let _ = on;
    }
}
