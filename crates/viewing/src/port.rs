//! What the routes of an opening ask.

use std::future::Future;
use std::pin::Pin;

use ceyx_accipiter_client::{Caller, CompactReceipt};
use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    Identity, OpeningDocument, PanelRequestDocument, PanelRequestScreen, Uuid, ViewStateAsOf,
    ViewStateDocument,
};
use ceyx_roles::{Groups, Person, Role};
use ceyx_text::collation::InterfaceLanguage;

use crate::sink::FrameSink;

/// The longest name of a call, in characters (CON-32.1).
const LONGEST_CALL_NAME: usize = 64;

/// The name the browser gives a call, in the header `Ceyx-Call` (CON-32.1).
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CallName(String);

impl CallName {
    /// The name `name`, or `None` when it does not have 1 to 64 characters.
    #[must_use]
    pub fn new(name: &str) -> Option<Self> {
        (1..=LONGEST_CALL_NAME)
            .contains(&name.chars().count())
            .then(|| Self(name.to_owned()))
    }

    /// The name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Who asks: the person of the session of a request, and their token for Accipiter.
#[derive(Clone, Copy, Debug)]
pub struct Reader<'a> {
    /// The person.
    pub person: &'a Person,
    /// The role of the session (ROL-1.4).
    pub role: Role,
    /// The groups of the session (ROL-1.1).
    pub groups: &'a Groups,
    /// The language of the interface.
    pub language: InterfaceLanguage,
    /// For whom Accipiter is called.
    pub caller: &'a Caller,
    /// The session of the person: an opening ends with it (CON-9.10).
    pub session: &'a str,
    /// The identifier of the request (ERR-6.1).
    pub request_id: &'a Uuid,
}

/// The dashboard to open.
#[derive(Clone, Copy, Debug)]
pub struct OpenRequest<'a> {
    /// The dashboard.
    pub dashboard: &'a Identifier,
    /// The version; `None` opens the published one.
    pub version: Option<&'a Identity>,
    /// The view state asked; `None` opens the author's.
    pub view: Option<&'a ViewStateDocument>,
    /// The screen it is opened on: it decides the conditions of the panels (CON-9.8).
    pub screen: PanelRequestScreen,
    /// The past moment asked; `None` opens the current one.
    pub as_of: Option<&'a ViewStateAsOf>,
}

/// The future of an answer of Viewing.
pub type ViewingFuture<'a, T> = Pin<Box<dyn Future<Output = Result<T, Failure>> + Send + 'a>>;

/// The openings of a server and their calls.
pub trait Viewing: Send + Sync {
    /// Opens a dashboard (CON-9.10).
    ///
    /// # Errors
    ///
    /// `not_found` when `reader` may not view it, as when it does not exist (CON-13.4); the failure
    /// of Accipiter or of storage.
    fn open<'a>(
        &'a self,
        reader: Reader<'a>,
        request: OpenRequest<'a>,
    ) -> ViewingFuture<'a, OpeningDocument>;

    /// Closes the opening `open` and what it still asks.
    ///
    /// # Errors
    ///
    /// `CYX_VIEW_OPEN_NOT_FOUND` when `reader` has no such opening (CON-9.10).
    fn close<'a>(&'a self, reader: Reader<'a>, open: &'a str) -> ViewingFuture<'a, ()>;

    /// Answers the call `call`: its frames go to `sink`, each answer as soon as it is ready and
    /// verified, and `end` last (CON-32). It ends once `end` was sent, or the sink closed.
    ///
    /// # Errors
    ///
    /// The refusal of the whole call, before any frame: `CYX_VIEW_OPEN_NOT_FOUND`,
    /// `CYX_VIEW_TOO_MANY_ASKS`, `CYX_VIEW_ASK_REPEATED` or `CYX_VIEW_NOT_ALLOWED`. The failure of
    /// one ask is in its own answer (CON-13.10).
    fn panels<'a>(
        &'a self,
        reader: Reader<'a>,
        call: &'a CallName,
        request: &'a PanelRequestDocument,
        sink: &'a dyn FrameSink,
    ) -> ViewingFuture<'a, ()>;

    /// The signed summary Accipiter gives of the session of the opening `open`, as it is
    /// (RCT-4.4).
    ///
    /// # Errors
    ///
    /// `CYX_VIEW_OPEN_NOT_FOUND` when `reader` has no such opening;
    /// `CYX_RCT_SUMMARY_UNAVAILABLE` once its session ended.
    fn summary<'a>(
        &'a self,
        reader: Reader<'a>,
        open: &'a str,
    ) -> ViewingFuture<'a, CompactReceipt>;

    /// Cancels the ask `ask` of the call `call`; a server that does not carry the call does
    /// nothing (CON-9.5).
    ///
    /// # Errors
    ///
    /// `CYX_VIEW_OPEN_NOT_FOUND` when `reader` has no such opening.
    fn cancel<'a>(
        &'a self,
        reader: Reader<'a>,
        open: &'a str,
        call: &'a CallName,
        ask: &'a str,
    ) -> ViewingFuture<'a, ()>;
}
