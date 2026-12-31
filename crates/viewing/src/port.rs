//! What the routes of an opening ask.

use std::future::Future;
use std::pin::Pin;

use ceyx_accipiter_client::CompactReceipt;
use ceyx_contracts::document::Identifier;
use ceyx_contracts::generated::{
    Identity, OpeningDocument, PanelRequestDocument, PanelRequestScreen, Uuid, ViewStateAsOf,
    ViewStateDocument,
};
use ceyx_roles::{Groups, Person, Role};
use ceyx_storage::sequence::SequenceName;
use ceyx_text::collation::InterfaceLanguage;

use crate::call::AcceptedCall;
use crate::failure::ViewingFailure;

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

/// Who asks: the person of the session of a request. A call keeps a copy while it lasts; the token
/// of the person is asked for each time it is used, since it is renewed meanwhile (SGN-5.3).
#[derive(Clone, Debug)]
pub struct Reader {
    /// The person.
    pub person: Person,
    /// The role of the session (ROL-1.4).
    pub role: Role,
    /// The groups of the session (ROL-1.1).
    pub groups: Groups,
    /// Whether the session is of a wall display (SGN-4.9).
    pub is_screen: bool,
    /// The language of the interface.
    pub language: InterfaceLanguage,
    /// The name of the sequence of the session: an opening ends with it (CON-9.10). It is no secret:
    /// it is the digest of the identifier (SGN-4.2).
    pub session: SequenceName,
    /// The identifier of the request (ERR-6.1).
    pub request_id: Uuid,
}

/// The dashboard to open.
#[derive(Clone, Debug)]
pub struct OpenRequest {
    /// The dashboard.
    pub dashboard: Identifier,
    /// The version; `None` opens the published one.
    pub version: Option<Identity>,
    /// The view state asked; `None` opens the author's.
    pub view: Option<ViewStateDocument>,
    /// The screen it is opened on: it decides the conditions of the panels (CON-9.8).
    pub screen: PanelRequestScreen,
    /// The past moment asked; `None` opens the current one.
    pub as_of: Option<ViewStateAsOf>,
}

/// The future of an answer of Viewing.
pub type ViewingFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, ViewingFailure>> + Send + 'a>>;

/// The openings of a server and their calls.
pub trait Viewing: Send + Sync {
    /// Opens a dashboard (CON-9.10).
    ///
    /// # Errors
    ///
    /// `not_found` when `reader` may not view it, as when it does not exist (CON-13.4);
    /// `CYX_VIEW_NOT_ALLOWED` for a view state that sets what is forbidden (CON-8.17); the failure
    /// of Accipiter or of storage.
    fn open<'a>(
        &'a self,
        reader: &'a Reader,
        request: OpenRequest,
    ) -> ViewingFuture<'a, OpeningDocument>;

    /// Closes the opening `open` and what it still asks.
    ///
    /// # Errors
    ///
    /// `CYX_VIEW_OPEN_NOT_FOUND` when `reader` has no such opening (CON-9.10).
    fn close<'a>(&'a self, reader: &'a Reader, open: &'a str) -> ViewingFuture<'a, ()>;

    /// Accepts the call `call`, received whole now, which then answers when it is run
    /// ([`AcceptedCall::run`]). The failure of one ask is in its own answer (CON-13.10, CON-30.4).
    ///
    /// # Errors
    ///
    /// The refusal of the whole call, before any frame: `CYX_VIEW_OPEN_NOT_FOUND`,
    /// `CYX_VIEW_TOO_MANY_ASKS`, `CYX_VIEW_ASK_REPEATED`, `CYX_VIEW_STORED_NOT_FOUND` or
    /// `CYX_VIEW_NOT_ALLOWED`; the failure of storage, or of what Accipiter says of the person. The
    /// door says the limits of the request before, with their place ([`check_request`]).
    ///
    /// [`check_request`]: crate::check_request
    fn call<'a>(
        &'a self,
        reader: &'a Reader,
        call: CallName,
        request: PanelRequestDocument,
    ) -> ViewingFuture<'a, AcceptedCall>;

    /// The signed summary Accipiter gives of the session of the opening `open`, as it is
    /// (RCT-4.4).
    ///
    /// # Errors
    ///
    /// `CYX_VIEW_OPEN_NOT_FOUND` when `reader` has no such opening;
    /// `CYX_RCT_SUMMARY_UNAVAILABLE` once its session ended.
    fn summary<'a>(
        &'a self,
        reader: &'a Reader,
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
        reader: &'a Reader,
        open: &'a str,
        call: &'a CallName,
        ask: &'a str,
    ) -> ViewingFuture<'a, ()>;
}
