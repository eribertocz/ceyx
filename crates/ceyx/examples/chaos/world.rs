//! The installation the chaos breaks, as the night sees it: servers that answer people, that
//! are broken and mended, and whose store is verified. The night runs on real servers
//! (`servers.rs`); its tests, on a small one of their own.

use std::collections::BTreeSet;
use std::future::Future;
use std::pin::Pin;

use ceyx_clock_and_randomness::WallTime;

use crate::breakage::Kind;
use crate::installation::session::Session;
use crate::ledger::{Item, ItemKind, Shape};

/// A future of the installation.
pub(crate) type Answering<'a, Answer> = Pin<Box<dyn Future<Output = Answer> + Send + 'a>>;

/// What an act changes of an item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Change {
    /// A new name.
    Rename(String),
    /// Other tags; only of an entry.
    SetTags(Vec<String>),
    /// Another folder.
    Move(String),
    /// To the trash bin.
    Delete,
    /// Out of the trash bin.
    Recover,
}

impl Change {
    /// `shape` after the change.
    pub(crate) fn of(&self, shape: &Shape) -> Shape {
        let mut changed = shape.clone();
        match self {
            Self::Rename(name) => changed.name.clone_from(name),
            Self::SetTags(tags) => changed.tags.clone_from(tags),
            Self::Move(place) => changed.place = Some(place.clone()),
            Self::Delete => changed.in_trash = true,
            Self::Recover => changed.in_trash = false,
        }
        changed
    }
}

/// An act of the library.
#[derive(Clone, Debug)]
pub(crate) enum Act {
    /// An item created: a folder, or a dashboard imported.
    Create {
        /// Its kind.
        kind: ItemKind,
        /// Its name.
        name: String,
        /// The folder it is created in; a folder without one is at the top.
        place: Option<String>,
    },
    /// An item changed, on the state `item` has.
    Change {
        /// The item.
        item: Item,
        /// The change.
        change: Change,
    },
    /// The groups a folder is shared with, replaced whole, each with the level `manage`.
    Share {
        /// The folder.
        folder: Item,
        /// The groups.
        teams: Vec<String>,
    },
}

/// How an act ended for the person who asked it.
#[derive(Clone, Debug)]
pub(crate) enum Outcome {
    /// Answered "done", with the item after it and the identifier of the request.
    Done(Item, String),
    /// Refused with a code: nothing was done.
    Refused(String),
    /// No answer, or one that says the outcome is not known (STO-3.8), with its code.
    Unknown(String),
}

/// The installation.
pub(crate) trait World: Send + Sync {
    /// Breaks `kind`.
    fn break_down(&self, kind: Kind);

    /// Mends `kind`, broken before.
    fn mend(&self, kind: Kind);

    /// Whether `server` is ready (ADM-6.1). A server that ended is started again.
    fn is_ready(&self, server: usize) -> Answering<'_, bool>;

    /// Signs the person `subject` of `groups` in on `server`, when it can.
    fn sign_in<'a>(
        &'a self,
        server: usize,
        subject: &'a str,
        groups: &'a [&'a str],
    ) -> Answering<'a, Option<Session>>;

    /// Signs `session` out on `server`: whether the server answered that it ended.
    fn sign_out<'a>(&'a self, server: usize, session: &'a Session) -> Answering<'a, bool>;

    /// Whether `server` honors `session`; `None` when it does not say.
    fn honors<'a>(&'a self, server: usize, session: &'a Session) -> Answering<'a, Option<bool>>;

    /// `act` asked on `server` by the person of `session`.
    fn act<'a>(
        &'a self,
        server: usize,
        session: &'a Session,
        act: &'a Act,
    ) -> Answering<'a, Outcome>;

    /// Every folder and entry `server` lists for the person of `session`, the trash bin
    /// included.
    ///
    /// # Errors
    ///
    /// The code of the refusal; empty without an answer.
    fn library<'a>(
        &'a self,
        server: usize,
        session: &'a Session,
    ) -> Answering<'a, Result<Vec<Item>, String>>;

    /// The identifiers of the requests the activity log holds as "done", read on `server` by the
    /// administrator of `session`, of the records since `since`.
    ///
    /// # Errors
    ///
    /// The code of the refusal; empty without an answer.
    fn recorded<'a>(
        &'a self,
        server: usize,
        session: &'a Session,
        since: WallTime,
    ) -> Answering<'a, Result<BTreeSet<String>, String>>;

    /// What `ceyx storage check` and `ceyx activity verify` find, and the servers that ended by
    /// themselves; nothing when all is right.
    fn verify(&self) -> Answering<'_, Vec<String>>;
}
