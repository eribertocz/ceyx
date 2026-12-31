//! The closed list of actions (ROL-2.5) and the actions of this version (CON-12.12, RDM-4.1).

use crate::role::Role;

/// An action of ROL-2.5. The order is the order of the table: a list of actions is always given
/// in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Action {
    /// `view`: open a dashboard; list what a folder holds.
    View,
    /// `interact`: filter, select, drill, see a chart as a table, sort, full screen.
    Interact,
    /// `receipt`: see the receipt of a figure and of a dashboard.
    Receipt,
    /// `explore`: explore without saving.
    Explore,
    /// `what_changed`.
    WhatChanged,
    /// `personal_views`.
    PersonalViews,
    /// `favorites`: favorites and recent.
    Favorites,
    /// `export`: export data.
    Export,
    /// `model_explorer`.
    ModelExplorer,
    /// `own_activity`: one's own activity records and sessions.
    OwnActivity,
    /// `create`: create or duplicate a dashboard.
    Create,
    /// `edit`: edit a draft.
    Edit,
    /// `publish`.
    Publish,
    /// `organize`: rename, set tags, move.
    Organize,
    /// `delete`: delete to the trash bin; recover from it.
    Delete,
    /// `endorse`: mark a dashboard "reviewed".
    Endorse,
    /// `folders`: create, rename and delete folders.
    Folders,
    /// `grant`: grant permissions on folders.
    Grant,
    /// `library`: library panels.
    Library,
    /// `download_definition`.
    DownloadDefinition,
    /// `personal_folder`.
    PersonalFolder,
    /// `public_links`.
    PublicLinks,
    /// `library_admin`: every definition, reassign, inactive personal folders.
    LibraryAdmin,
    /// `activity`: the whole activity log.
    Activity,
    /// `people`.
    People,
    /// `resources`.
    Resources,
    /// `operate`: hosted modules and their permissions; health.
    Operate,
}

impl Action {
    /// Every action, in the order of ROL-2.5.
    pub const ALL: [Self; 27] = [
        Self::View,
        Self::Interact,
        Self::Receipt,
        Self::Explore,
        Self::WhatChanged,
        Self::PersonalViews,
        Self::Favorites,
        Self::Export,
        Self::ModelExplorer,
        Self::OwnActivity,
        Self::Create,
        Self::Edit,
        Self::Publish,
        Self::Organize,
        Self::Delete,
        Self::Endorse,
        Self::Folders,
        Self::Grant,
        Self::Library,
        Self::DownloadDefinition,
        Self::PersonalFolder,
        Self::PublicLinks,
        Self::LibraryAdmin,
        Self::Activity,
        Self::People,
        Self::Resources,
        Self::Operate,
    ];

    /// The name of the action (ROL-2.5).
    ///
    /// ```
    /// use ceyx_roles::Action;
    ///
    /// assert_eq!(Action::OwnActivity.name(), "own_activity");
    /// ```
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::View => "view",
            Self::Interact => "interact",
            Self::Receipt => "receipt",
            Self::Explore => "explore",
            Self::WhatChanged => "what_changed",
            Self::PersonalViews => "personal_views",
            Self::Favorites => "favorites",
            Self::Export => "export",
            Self::ModelExplorer => "model_explorer",
            Self::OwnActivity => "own_activity",
            Self::Create => "create",
            Self::Edit => "edit",
            Self::Publish => "publish",
            Self::Organize => "organize",
            Self::Delete => "delete",
            Self::Endorse => "endorse",
            Self::Folders => "folders",
            Self::Grant => "grant",
            Self::Library => "library",
            Self::DownloadDefinition => "download_definition",
            Self::PersonalFolder => "personal_folder",
            Self::PublicLinks => "public_links",
            Self::LibraryAdmin => "library_admin",
            Self::Activity => "activity",
            Self::People => "people",
            Self::Resources => "resources",
            Self::Operate => "operate",
        }
    }

    /// The action named `name`, or `None` when the table has no such name.
    ///
    /// ```
    /// use ceyx_roles::Action;
    ///
    /// assert_eq!(Action::from_name("publish"), Some(Action::Publish));
    /// assert_eq!(Action::from_name("Publish"), None);
    /// ```
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|action| action.name() == name)
    }

    /// Whether the function of the action exists in 0.5.0: exactly the names of the row `may`
    /// of CON-12.12. No other name is ever in a `may` of this version (RDM-4.1).
    ///
    /// ```
    /// use ceyx_roles::Action;
    ///
    /// assert!(Action::Folders.exists());
    /// assert!(!Action::PublicLinks.exists());
    /// ```
    #[must_use]
    pub const fn exists(self) -> bool {
        matches!(
            self,
            Self::OwnActivity
                | Self::View
                | Self::Receipt
                | Self::Favorites
                | Self::Create
                | Self::Edit
                | Self::Publish
                | Self::Organize
                | Self::Delete
                | Self::Endorse
                | Self::Folders
                | Self::Grant
                | Self::DownloadDefinition
                | Self::PersonalFolder
                | Self::LibraryAdmin
                | Self::Activity
                | Self::People
                | Self::Operate
        )
    }

    /// Whether `role` may do the action somewhere, before folder permissions (the columns of
    /// ROL-2.5): "As permitted", "With Edit" and "With Manage" count as allowed here, and the
    /// level of ROL-9.2 decides the rest.
    ///
    /// ```
    /// use ceyx_roles::{Action, Role};
    ///
    /// assert!(Action::View.allowed_to(Role::Reader));
    /// assert!(!Action::Edit.allowed_to(Role::Reader));
    /// assert!(Action::Edit.allowed_to(Role::Author));
    /// assert!(!Action::People.allowed_to(Role::Author));
    /// ```
    #[must_use]
    pub const fn allowed_to(self, role: Role) -> bool {
        match role {
            Role::Administrator => true,
            Role::Author => !matches!(
                self,
                Self::PublicLinks
                    | Self::LibraryAdmin
                    | Self::Activity
                    | Self::People
                    | Self::Resources
                    | Self::Operate
            ),
            Role::Reader => matches!(
                self,
                Self::View
                    | Self::Interact
                    | Self::Receipt
                    | Self::Explore
                    | Self::WhatChanged
                    | Self::PersonalViews
                    | Self::Favorites
                    | Self::Export
                    | Self::ModelExplorer
                    | Self::OwnActivity
            ),
        }
    }
}
