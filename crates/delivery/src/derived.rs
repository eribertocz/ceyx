//! What a document derived from a version may tell a person (CON-1.25): nothing of what they do not
//! receive of the version itself.

use std::collections::BTreeSet;

use ceyx_contracts::document::{Identifier, Node};
use ceyx_contracts::generated::{DashboardDocument, write_dashboard};

use crate::pointer::{Located, locate};
use crate::removal::without;
use crate::seen::Seen;
use crate::withheld::Withheld;

/// The members that hold a text of the author, which everyone who may view receives (ROL-4.2).
const TEXTS: [&str; 6] = ["title", "subtitle", "description", "name", "label", "text"];

/// A version as it is stored and as a person receives it.
pub(crate) struct Received {
    /// The version as it is stored.
    stored: Node,
    /// The version as the person receives it.
    delivered: Node,
    /// What they do not receive.
    pub(crate) withheld: Withheld,
    /// The names of the model they may not see.
    names: BTreeSet<String>,
}

impl Received {
    /// `version` as the person who sees `seen` receives it.
    pub(crate) fn of(version: &DashboardDocument, seen: &Seen) -> Self {
        let withheld = Withheld::of(version, seen);
        let stored = write_dashboard(version);
        let delivered = write_dashboard(&without(version, &withheld, seen));
        let mut names = BTreeSet::new();
        seen.collect_hidden(&stored, &mut names);
        Self {
            stored,
            delivered,
            withheld,
            names,
        }
    }

    /// Whether the person receives all of it.
    pub(crate) fn is_whole(&self) -> bool {
        self.names.is_empty()
    }

    /// Where the place `pointer` of the version is in what the person receives.
    pub(crate) fn locate(&self, pointer: &str) -> Located {
        locate(&self.stored, &self.delivered, pointer)
    }

    /// Whether `text` is a name of the model the person may not see, or the `id` of something that
    /// they do not receive.
    pub(crate) fn is_silent(&self, text: &str) -> bool {
        self.names.contains(text)
            || Identifier::parse(text).is_some_and(|id| self.withheld.is_gone(&id))
    }

    /// Whether `node`, the value of the member `name`, tells something the person does not receive.
    /// A text of the author tells nothing.
    pub(crate) fn tells(&self, name: &str, node: &Node) -> bool {
        match node {
            Node::Text(text) => !TEXTS.contains(&name) && self.is_silent(text),
            Node::List(items) => items.iter().any(|item| self.tells(name, item)),
            Node::Object(members) => members
                .iter()
                .any(|(name, value)| self.is_silent(name) || self.tells(name, value)),
            _ => false,
        }
    }
}
