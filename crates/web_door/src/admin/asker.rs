//! Who asks a route of Administration, and what the routes need of the sessions of the server,
//! which the composition root gives (SGN-4.5, ADM-3.1).

use std::future::Future;
use std::pin::Pin;

use ceyx_contracts::error::Failure;
use ceyx_index::session::SessionPerson;
use ceyx_roles::{Acting, Action, Asker, Groups, Person, Role};
use ceyx_sign_in::session::SessionRecord;
use ceyx_storage::sequence::SequenceName;
use ceyx_text::collation::InterfaceLanguage;

use crate::cursor::CursorList;

/// The person of the valid session of a request of Administration.
#[derive(Clone, Debug)]
pub struct AdminAsker {
    /// The person.
    pub person: SessionPerson,
    /// The role of the session (ROL-1.4).
    pub role: Role,
    /// The groups of the session (ROL-1.1).
    pub groups: Groups,
    /// Whether the session is of kind `screen`: the actions of a Reader (ROL-2.6).
    pub screen: bool,
    /// The sequence of the session of the request: the one `current` marks (CON-44.2).
    pub session: SequenceName,
    /// The language of the interface, for the order `name` (CNV-4.3).
    pub language: InterfaceLanguage,
}

impl AdminAsker {
    /// Whether the session may do `action` (ROL-2.5, ROL-2.6): the action of a route of
    /// CON-67.1.
    #[must_use]
    pub fn may(&self, action: Action) -> bool {
        let person = Person {
            issuer: self.person.issuer().to_owned(),
            subject: self.person.subject().to_owned(),
        };
        let asker = Asker {
            person: &person,
            role: self.role,
            groups: &self.groups,
            acting: if self.screen {
                Acting::Screen
            } else {
                Acting::Person
            },
        };
        asker.may_ever(action)
    }

    /// The list the route `route` answers this person, asked with `parameters` (CON-31.2).
    pub(super) fn list<'a>(&'a self, route: &'a str, parameters: &'a [u8]) -> CursorList<'a> {
        CursorList {
            route,
            issuer: self.person.issuer(),
            subject: self.person.subject(),
            parameters,
        }
    }
}

/// A live session of a person: the name of its sequence and what is kept of it (SGN-4.2).
#[derive(Clone, Debug)]
pub struct LiveSession {
    /// The name of its sequence; its digits are its `handle` (CON-44.2).
    pub sequence: SequenceName,
    /// What is kept of it.
    pub record: SessionRecord,
}

/// The future of a port of [`AdminSessions`].
pub type AdminFuture<'request, T> =
    Pin<Box<dyn Future<Output = Result<T, Failure>> + Send + 'request>>;

/// What the routes of Administration need of the sessions of the server.
pub trait AdminSessions: Send + Sync {
    /// The person of the valid session of `head` (SGN-4.5).
    ///
    /// # Errors
    ///
    /// `not_signed_in` without a valid session; the failure of storage.
    fn asker_of<'request>(
        &'request self,
        head: &'request ceyx_http_server::RequestHead,
    ) -> AdminFuture<'request, AdminAsker>;

    /// The live sessions of `person`, from every server, as the index names them (SGN-4.10).
    ///
    /// # Errors
    ///
    /// The failure of storage.
    fn live_sessions<'request>(
        &'request self,
        person: &'request SessionPerson,
    ) -> AdminFuture<'request, Vec<LiveSession>>;

    /// Ends the session of `sequence` as SGN-4.3 ends one, on every server; `false` when it
    /// was no live session.
    ///
    /// # Errors
    ///
    /// The failure of storage.
    fn end_session<'request>(
        &'request self,
        sequence: &'request SequenceName,
    ) -> AdminFuture<'request, bool>;
}
