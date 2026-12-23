//! The levels of folder permissions and the grants of a folder (ROL-3.1, ROL-3.2, CON-17.8).

/// A level of folder permissions (ROL-3.2). The order is the order of the levels: a later
/// level is higher and holds what every lower one holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Level {
    /// `view`.
    View,
    /// `edit`: create, change, publish, rename and move dashboards.
    Edit,
    /// `manage`: also permissions, delete, endorse and folders inside it.
    Manage,
}

impl Level {
    /// Every level, from the lowest to the highest.
    pub const ALL: [Self; 3] = [Self::View, Self::Edit, Self::Manage];

    /// The name of the level in the contracts (CON-17.8).
    ///
    /// ```
    /// use ceyx_roles::Level;
    ///
    /// assert_eq!(Level::Manage.name(), "manage");
    /// ```
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::View => "view",
            Self::Edit => "edit",
            Self::Manage => "manage",
        }
    }

    /// The level named `name`, or `None`.
    ///
    /// ```
    /// use ceyx_roles::Level;
    ///
    /// assert_eq!(Level::from_name("edit"), Some(Level::Edit));
    /// assert_eq!(Level::from_name("owner"), None);
    /// ```
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|level| level.name() == name)
    }
}

/// A grant of a folder: a group and its level. Grants are given only to groups and only on
/// folders (ROL-3.1): there is no grant to one person and none on one dashboard.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grant {
    /// The group, compared by exact text (SGN-6.1).
    pub group: String,
    /// The level it gives.
    pub level: Level,
}
