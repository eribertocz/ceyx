//! Who has access to a folder, at which level and from where (ROL-3.3, ROL-3.4, CON-17.2,
//! CON-17.3).

use std::collections::BTreeMap;

use ceyx_contracts::document::Identifier;

use crate::grants::RoleGrants;
use crate::groups::Groups;
use crate::level::{Grant, Level};

/// The grants one folder adds, with its `id`.
#[derive(Clone, Copy, Debug)]
pub struct FolderGrants<'a> {
    /// The folder.
    pub id: &'a Identifier,
    /// What it adds (CON-17.8).
    pub grants: &'a [Grant],
}

/// A group with access to a folder: its highest level and the nearest folder that gives it
/// (CON-17.8).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EffectiveGrant {
    /// The group.
    pub group: String,
    /// Its level there.
    pub level: Level,
    /// The nearest folder, the folder itself or one above it, that gives that level.
    pub from: Identifier,
}

/// Every group with access to a folder, in increasing byte order of `group` (CON-17.8).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Effective(Vec<EffectiveGrant>);

impl Effective {
    /// The access to a folder, given the grants of the folder and of each folder above it, the
    /// folder first and the top last (`chain`). Grants only add going down (ROL-3.3, CON-17.2):
    /// each group holds the highest level any of them gives, `from` the nearest folder that
    /// gives it; a folder below never lowers a level it inherits. A group that `roles` gives
    /// only the role Reader holds at most View (ROL-3.4, CON-17.3).
    ///
    /// ```
    /// use ceyx_contracts::document::Identifier;
    /// use ceyx_roles::{Effective, FolderGrants, Grant, Level, RoleGrants};
    ///
    /// let (folder, above) =
    ///     (Identifier::parse("reports").unwrap(), Identifier::parse("company").unwrap());
    /// let edit = [Grant { group: "sales".to_owned(), level: Level::Edit }];
    /// let view = [Grant { group: "sales".to_owned(), level: Level::View }];
    /// let chain =
    ///     [FolderGrants { id: &folder, grants: &view }, FolderGrants { id: &above, grants: &edit }];
    /// let effective = Effective::of(&chain, &RoleGrants::default());
    /// // The folder below never lowers the level it inherits.
    /// assert_eq!(effective.grants()[0].level, Level::Edit);
    /// assert_eq!(effective.grants()[0].from, above);
    /// ```
    #[must_use]
    pub fn of(chain: &[FolderGrants<'_>], roles: &RoleGrants) -> Self {
        let mut held: BTreeMap<&str, (Level, &Identifier)> = BTreeMap::new();
        for folder in chain {
            for grant in folder.grants {
                let level = if roles.only_reader(&grant.group) {
                    grant.level.min(Level::View)
                } else {
                    grant.level
                };
                held.entry(grant.group.as_str())
                    .and_modify(|(highest, from)| {
                        if level > *highest {
                            *highest = level;
                            *from = folder.id;
                        }
                    })
                    .or_insert((level, folder.id));
            }
        }
        Self(
            held.into_iter()
                .map(|(group, (level, from))| EffectiveGrant {
                    group: group.to_owned(),
                    level,
                    from: from.clone(),
                })
                .collect(),
        )
    }

    /// Every group with access, in increasing byte order of `group`.
    ///
    /// ```
    /// use ceyx_contracts::document::Identifier;
    /// use ceyx_roles::{Effective, FolderGrants, Grant, Level, RoleGrants};
    ///
    /// let (folder, above) =
    ///     (Identifier::parse("reports").unwrap(), Identifier::parse("company").unwrap());
    /// let edit = [Grant { group: "sales".to_owned(), level: Level::Edit }];
    /// let view = [Grant { group: "sales".to_owned(), level: Level::View }];
    /// let chain =
    ///     [FolderGrants { id: &folder, grants: &view }, FolderGrants { id: &above, grants: &edit }];
    /// let effective = Effective::of(&chain, &RoleGrants::default());
    /// assert_eq!(effective.grants().len(), 1);
    /// assert_eq!(effective.grants()[0].group, "sales");
    /// ```
    #[must_use]
    pub fn grants(&self) -> &[EffectiveGrant] {
        &self.0
    }

    /// The level `groups` hold here: the highest level of any of them, `None` when none has
    /// access (ROL-9.1).
    ///
    /// ```
    /// use ceyx_contracts::document::{Identifier, Node};
    /// use ceyx_roles::{Effective, FolderGrants, Grant, Groups, Level, RoleGrants};
    ///
    /// let (folder, above) =
    ///     (Identifier::parse("reports").unwrap(), Identifier::parse("company").unwrap());
    /// let edit = [Grant { group: "sales".to_owned(), level: Level::Edit }];
    /// let view = [Grant { group: "sales".to_owned(), level: Level::View }];
    /// let chain =
    ///     [FolderGrants { id: &folder, grants: &view }, FolderGrants { id: &above, grants: &edit }];
    /// let effective = Effective::of(&chain, &RoleGrants::default());
    /// let sales = Groups::from_claim(Some(&Node::List(vec![Node::Text("sales".to_owned())])));
    /// assert_eq!(effective.level_of(&sales), Some(Level::Edit));
    /// assert_eq!(effective.level_of(&Groups::default()), None);
    /// ```
    #[must_use]
    pub fn level_of(&self, groups: &Groups) -> Option<Level> {
        groups
            .iter()
            .filter_map(|group| {
                self.0
                    .binary_search_by(|grant| grant.group.as_str().cmp(group))
                    .ok()
                    .map(|found| self.0[found].level)
            })
            .max()
    }
}
