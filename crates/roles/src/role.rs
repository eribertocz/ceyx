//! The roles of Ceyx, in their order (ROL-2.5).

/// A role of Ceyx. The order is the order of the roles: a later role is higher (ROL-1.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Role {
    /// Reader: views, interacts and explores.
    Reader,
    /// Author: also creates and edits, within folder permissions.
    Author,
    /// Administrator: every action.
    Administrator,
}

impl Role {
    /// Every role, from the lowest to the highest.
    pub const ALL: [Self; 3] = [Self::Reader, Self::Author, Self::Administrator];

    /// The key of the table `roles` of the configuration that lists the groups of this role
    /// (CFG-3.7).
    ///
    /// ```
    /// use ceyx_roles::Role;
    ///
    /// assert_eq!(Role::Author.configuration_key(), "authors");
    /// ```
    #[must_use]
    pub const fn configuration_key(self) -> &'static str {
        match self {
            Self::Reader => "readers",
            Self::Author => "authors",
            Self::Administrator => "administrators",
        }
    }

    /// The word that gives this role to a group in `roles.mapping` of the configuration
    /// (REL-3.5).
    ///
    /// ```
    /// use ceyx_roles::Role;
    ///
    /// assert_eq!(Role::Author.mapping_word(), "author");
    /// ```
    #[must_use]
    pub const fn mapping_word(self) -> &'static str {
        match self {
            Self::Reader => "reader",
            Self::Author => "author",
            Self::Administrator => "administrator",
        }
    }
}
