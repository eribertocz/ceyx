//! Who asks: a person's role and groups, the kind of session, and the actions of a list
//! (ROL-2.3, ROL-2.6, ROL-9.1).

use std::collections::BTreeSet;

use crate::action::Action;
use crate::groups::Groups;
use crate::role::Role;

/// A person, by the identity provider's stable identifier (CON-16.23).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Person {
    /// The issuer.
    pub issuer: String,
    /// The subject.
    pub subject: String,
}

/// A set of actions, always read in the order of ROL-2.5.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Actions(BTreeSet<Action>);

impl Actions {
    /// The set of `actions`.
    #[must_use]
    pub fn of(actions: impl IntoIterator<Item = Action>) -> Self {
        Self(actions.into_iter().collect())
    }

    /// Whether `action` is in the set.
    #[must_use]
    pub fn contains(&self, action: Action) -> bool {
        self.0.contains(&action)
    }

    /// Whether the set is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The actions, in the order of ROL-2.5.
    pub fn iter(&self) -> impl Iterator<Item = Action> + '_ {
        self.0.iter().copied()
    }

    /// The names of the actions, in the order of ROL-2.5.
    pub fn names(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.iter().map(Action::name)
    }
}

/// The kind of session that asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Acting<'a> {
    /// A person in the browser application.
    Person,
    /// A wall display (SGN-4.9): the actions of a Reader whatever the groups, without `export`
    /// (ROL-2.6).
    Screen,
    /// A program acting for the person, with the actions its scopes allow (SGN-8.3): at most
    /// what the person's role allows, never `grant`, `publish` or `public_links`, and nothing
    /// in the trash bin (ROL-2.3).
    Program(&'a Actions),
}

/// The session that asks: its person, role, groups and kind (ROL-9.1).
#[derive(Clone, Copy, Debug)]
pub struct Asker<'a> {
    /// The person.
    pub person: &'a Person,
    /// The person's role (ROL-1.4).
    pub role: Role,
    /// The groups of the session (ROL-1.1).
    pub groups: &'a Groups,
    /// The kind of session.
    pub acting: Acting<'a>,
}

impl Asker<'_> {
    /// The role the session acts with: a Reader for a wall display (ROL-2.6).
    #[must_use]
    pub const fn role(&self) -> Role {
        match self.acting {
            Acting::Screen => Role::Reader,
            Acting::Person | Acting::Program(_) => self.role,
        }
    }

    /// Whether the session may do `action` somewhere, before folder permissions: its role
    /// allows it (ROL-2.5), its function exists in the version (RDM-4.1), and the kind of
    /// session does not take it away (ROL-2.3, ROL-2.6).
    #[must_use]
    pub fn may_ever(&self, action: Action) -> bool {
        let kind_allows = match self.acting {
            Acting::Person => true,
            Acting::Screen => action != Action::Export,
            Acting::Program(scopes) => {
                scopes.contains(action)
                    && !matches!(
                        action,
                        Action::Grant | Action::Publish | Action::PublicLinks
                    )
            }
        };
        action.allowed_to(self.role()) && action.exists() && kind_allows
    }

    /// Whether the session is a program's (ROL-2.3).
    #[must_use]
    pub const fn is_program(&self) -> bool {
        matches!(self.acting, Acting::Program(_))
    }
}
