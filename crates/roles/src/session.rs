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
    ///
    /// ```
    /// use ceyx_roles::{Action, Actions};
    ///
    /// let actions = Actions::of([Action::Delete, Action::View, Action::Delete]);
    /// assert!(actions.iter().eq([Action::View, Action::Delete]));
    /// ```
    #[must_use]
    pub fn of(actions: impl IntoIterator<Item = Action>) -> Self {
        Self(actions.into_iter().collect())
    }

    /// Whether `action` is in the set.
    ///
    /// ```
    /// use ceyx_roles::{Action, Actions};
    ///
    /// let actions = Actions::of([Action::View]);
    /// assert!(actions.contains(Action::View));
    /// assert!(!actions.contains(Action::Delete));
    /// ```
    #[must_use]
    pub fn contains(&self, action: Action) -> bool {
        self.0.contains(&action)
    }

    /// Whether the set is empty.
    ///
    /// ```
    /// use ceyx_roles::{Action, Actions};
    ///
    /// assert!(Actions::default().is_empty());
    /// assert!(!Actions::of([Action::View]).is_empty());
    /// ```
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The actions, in the order of ROL-2.5.
    ///
    /// ```
    /// use ceyx_roles::{Action, Actions};
    ///
    /// let actions = Actions::of([Action::Delete, Action::View]);
    /// assert_eq!(actions.iter().next(), Some(Action::View));
    /// ```
    pub fn iter(&self) -> impl Iterator<Item = Action> + '_ {
        self.0.iter().copied()
    }

    /// The names of the actions, in the order of ROL-2.5.
    ///
    /// ```
    /// use ceyx_roles::{Action, Actions};
    ///
    /// let actions = Actions::of([Action::OwnActivity, Action::View]);
    /// assert!(actions.names().eq(["view", "own_activity"]));
    /// ```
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
    ///
    /// ```
    /// use ceyx_roles::{Acting, Asker, Groups, Person, Role};
    ///
    /// let person =
    ///     Person { issuer: "https://id.example.com".to_owned(), subject: "ana".to_owned() };
    /// let groups = Groups::default();
    /// let asker = Asker { person: &person, role: Role::Administrator, groups: &groups, acting: Acting::Screen };
    /// assert_eq!(asker.role(), Role::Reader);
    /// assert_eq!(Asker { acting: Acting::Person, ..asker }.role(), Role::Administrator);
    /// ```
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
    ///
    /// ```
    /// use ceyx_roles::{Acting, Action, Asker, Groups, Person, Role};
    ///
    /// let person =
    ///     Person { issuer: "https://id.example.com".to_owned(), subject: "ana".to_owned() };
    /// let groups = Groups::default();
    /// let asker = Asker { person: &person, role: Role::Author, groups: &groups, acting: Acting::Person };
    /// assert!(asker.may_ever(Action::Create));
    /// assert!(!asker.may_ever(Action::People));
    /// assert!(!Asker { acting: Acting::Screen, ..asker }.may_ever(Action::Create));
    /// ```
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
    ///
    /// ```
    /// use ceyx_roles::{Acting, Actions, Asker, Groups, Person, Role};
    ///
    /// let scopes = Actions::default();
    /// let person =
    ///     Person { issuer: "https://id.example.com".to_owned(), subject: "ana".to_owned() };
    /// let groups = Groups::default();
    /// let asker = Asker { person: &person, role: Role::Author, groups: &groups, acting: Acting::Program(&scopes) };
    /// assert!(asker.is_program());
    /// assert!(!Asker { acting: Acting::Person, ..asker }.is_program());
    /// ```
    #[must_use]
    pub const fn is_program(&self) -> bool {
        matches!(self.acting, Acting::Program(_))
    }
}
