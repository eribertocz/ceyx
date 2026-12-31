//! What the person may see of their favorites and pinned items: an `id` names a folder or an
//! entry, read against the tree of folders, then the entries; one that names nothing the person
//! may see, existing or not, is kept and left out (CON-19.4, CON-46.6, CON-46.7, PRI-8).

use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{PersonDocument, SessionsSessionKind};
use ceyx_library::entry::{PanelUses, read_entry_for};
use ceyx_library::folder::{FolderReading, Viewer, read_folder};
use ceyx_roles::{Acting, Asker, Person};
use ceyx_sign_in::session::SessionRecord;

use super::routes::MeRoutes;

/// The most favorites and pinned items of a record (CON-19.5).
const MOST_FAVORITES: usize = 500;

/// The most pinned items of a record (CON-19.5).
const MOST_PINNED: usize = 20;

/// No library panel is counted: a favorite is only seen or not.
struct Uncounted;

impl PanelUses for Uncounted {
    fn used_in(&self, _: &Identifier) -> Result<Vec<Identifier>, Failure> {
        Ok(Vec::new())
    }
}

/// The person of a session, as Roles takes them.
pub(super) struct Seer {
    /// The person.
    person: Person,
    /// The session.
    record: SessionRecord,
}

impl Seer {
    /// The person of the session `record`.
    pub(super) fn of(record: &SessionRecord) -> Self {
        Self {
            person: Person {
                issuer: record.entry.person.issuer().to_owned(),
                subject: record.entry.person.subject().to_owned(),
            },
            record: record.clone(),
        }
    }

    /// The person as a viewer of the library.
    fn viewer(&self) -> Viewer<'_> {
        let acting = if self.record.entry.kind == SessionsSessionKind::Screen {
            Acting::Screen
        } else {
            Acting::Person
        };
        Viewer {
            asker: Asker {
                person: &self.person,
                role: self.record.role,
                groups: &self.record.groups,
                acting,
            },
            name: None,
        }
    }
}

/// Whether the person may see what `failure` refused: no, when it is `CYX_LIB_NOT_FOUND`.
fn unseen(failure: Failure) -> Result<bool, Failure> {
    if failure.code_text() == ErrorCode::LIB_NOT_FOUND.as_str() {
        Ok(false)
    } else {
        Err(failure)
    }
}

impl MeRoutes<'_, '_> {
    /// How the library is read for the person.
    fn library(&self) -> FolderReading<'_> {
        FolderReading {
            store: self.store,
            forms: self.forms,
            roles: self.roles,
            kept: self.kept,
        }
    }

    /// Whether `seer` may see the folder or the entry `id` (CON-46.7).
    async fn sees(&self, seer: &Seer, id: &Identifier) -> Result<bool, Failure> {
        let viewer = seer.viewer();
        match read_folder(self.library(), &viewer, id).await {
            Ok(_) => return Ok(true),
            Err(failure) => {
                unseen(failure)?;
            }
        }
        match read_entry_for(self.library(), &viewer, id, &Uncounted).await {
            Ok(_) => Ok(true),
            Err(failure) => unseen(failure),
        }
    }

    /// `ids` split into those `seer` may see and those kept unseen, each in its order.
    async fn split(
        &self,
        seer: &Seer,
        ids: Option<&Vec<Identifier>>,
    ) -> Result<(Vec<Identifier>, Vec<Identifier>), Failure> {
        let (mut visible, mut hidden) = (Vec::new(), Vec::new());
        for id in ids.into_iter().flatten() {
            if self.sees(seer, id).await? {
                visible.push(id.clone());
            } else {
                hidden.push(id.clone());
            }
        }
        Ok((visible, hidden))
    }

    /// `record` as the person receives it: only the favorites, the pinned items and the recent
    /// dashboards they may see (CON-19.4).
    ///
    /// # Errors
    ///
    /// The failures of storage.
    pub(super) async fn received(
        &self,
        seer: &Seer,
        record: &PersonDocument,
    ) -> Result<PersonDocument, Failure> {
        let mut received = record.clone();
        received.favorites = non_empty(self.split(seer, record.favorites.as_ref()).await?.0);
        received.pinned = non_empty(self.split(seer, record.pinned.as_ref()).await?.0);
        let recent = record.recent.as_ref();
        let ids = recent.map(|recent| recent.iter().map(|it| it.id.clone()).collect());
        let visible = self.split(seer, ids.as_ref()).await?.0;
        received.recent = received.recent.map(|mut recent| {
            recent.retain(|it| visible.contains(&it.id));
            recent
        });
        received.recent = received.recent.filter(|recent| !recent.is_empty());
        Ok(received)
    }

    /// The favorites and pinned items to store: those of `change`, then the stored ones
    /// `stored` holds that the person did not receive, in their stored order (CON-46.6).
    ///
    /// # Errors
    ///
    /// `CYX_PERSON_TOO_MANY` when both together pass a limit of CON-19.5 (CON-19.11); the
    /// failures of storage.
    pub(super) async fn kept(
        &self,
        seer: &Seer,
        stored: &PersonDocument,
        change: &PersonDocument,
    ) -> Result<(Option<Vec<Identifier>>, Option<Vec<Identifier>>), Failure> {
        let favorites = self
            .with_unseen(
                seer,
                change.favorites.as_ref(),
                stored.favorites.as_ref(),
                MOST_FAVORITES,
            )
            .await?;
        let pinned = self
            .with_unseen(
                seer,
                change.pinned.as_ref(),
                stored.pinned.as_ref(),
                MOST_PINNED,
            )
            .await?;
        Ok((favorites, pinned))
    }

    /// `sent`, then the items of `stored` the person may not see, at most `most`.
    async fn with_unseen(
        &self,
        seer: &Seer,
        sent: Option<&Vec<Identifier>>,
        stored: Option<&Vec<Identifier>>,
        most: usize,
    ) -> Result<Option<Vec<Identifier>>, Failure> {
        let unseen = self.split(seer, stored).await?.1;
        let mut all: Vec<Identifier> = sent.cloned().unwrap_or_default();
        all.extend(
            unseen
                .into_iter()
                .filter(|id| !all.contains(id))
                .collect::<Vec<_>>(),
        );
        if all.len() > most {
            return Err(Failure::new(ErrorCode::PERSON_TOO_MANY));
        }
        Ok(non_empty(all))
    }
}

/// `ids`, or `None` when it is empty.
fn non_empty(ids: Vec<Identifier>) -> Option<Vec<Identifier>> {
    (!ids.is_empty()).then_some(ids)
}
