//! `publish` and `restore` (CON-16.6, CON-16.7, CON-62.7, ROL-5.1, ROL-5.2): checked on the entry,
//! the folder tree and the grants read from storage, then written as every act on an entry.

use ceyx_contracts::document::{Node, SafeInteger};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{
    EntryDocument, EntryStateDocument, EntryStateDraft, EntryStatePublished, Identity, Instant,
};
use ceyx_roles::Action;

use super::draft::{CurrentDraft, current_draft, last_edit};
use super::history::version_named;
use super::read::{Seen, seen};
use super::request::{VersionAct, VersionRequest};
use super::search::{bytes_named, search_of};
use super::{PublishCheck, VersionPorts};
use crate::entry::{
    ActMade, PanelUses, Planned, content_identity, object, person_in, plain, read_entry, received,
    touch_personal_folders, write_act,
};
use crate::folder::{FolderActs, Requester, day_of, read_tree_again};
use crate::trash::instant_of;

/// `code` as a failure.
const fn refused(code: ErrorCode) -> Failure {
    Failure::new(code)
}

/// The members of a record: `name` with `identity`, and the note when given (CON-15.16).
fn recorded(name: &str, identity: &Identity, note: Option<&String>) -> Node {
    let mut members = vec![(name, Node::Text(identity.as_str().to_owned()))];
    members.extend(note.map(|note| ("note", Node::Text(note.clone()))));
    object(members)
}

/// What one act needs besides its request.
struct Making<'a, 'server> {
    /// What the acts of the library need.
    acts: &'a FolderActs<'server>,
    /// Who asks.
    requester: &'a Requester<'a>,
    /// The ports of the versions.
    ports: VersionPorts<'a>,
    /// What may be published.
    check: &'a dyn PublishCheck,
    /// The instant of the act.
    now: Instant,
}

impl Making<'_, '_> {
    /// Refuses the act on the entry of `seen` when its state does not take it (CON-16.24): in the
    /// trash bin, or when it `changes_nothing` (CON-62.7).
    fn check_state(seen: &Seen, changes_nothing: bool) -> Result<(), Failure> {
        if seen.in_trash || changes_nothing {
            return Err(refused(ErrorCode::LIB_WRONG_STATE));
        }
        Ok(())
    }

    /// What publishing `draft` writes (CON-16.7): the draft becomes the published version, the mark
    /// "reviewed" goes and the index searches the new version (CON-16.10, CON-48.4). The restored
    /// draft stays (CON-48.6).
    async fn published(
        &self,
        seen: &Seen,
        draft: &Identity,
        note: Option<&String>,
    ) -> Result<Planned, Failure> {
        let old = &seen.stored.state;
        let current = current_draft(self.acts.reading.store, old, self.ports.edits).await?;
        if current.identity != *draft {
            return Err(refused(ErrorCode::LIB_STATE_CHANGED));
        }
        let before = old.published.as_ref();
        let before = before.map(|published| content_identity(&published.content));
        let before = before.transpose()?;
        Self::check_state(seen, before.as_ref() == Some(&current.identity))?;
        let viewer = &self.requester.viewer;
        let catalog = self.ports.catalog_of(viewer.asker.person).await?;
        let version = (&current.identity, &current.definition);
        if !self
            .check
            .publishable(&old.id, version, catalog.as_deref())?
        {
            return Err(refused(ErrorCode::LIB_NOT_PUBLISHABLE));
        }
        let CurrentDraft {
            identity,
            content,
            definition,
        } = current;
        let mut state = self.changed(old);
        // Without a content, the bytes are written as one before the step, which then names it.
        let version = content.is_none().then(|| definition.bytes());
        state.published = Some(EntryStatePublished {
            at: self.now.clone(),
            by: person_in(viewer),
            content: content.unwrap_or_else(|| old.first_version.clone()),
            note: note.cloned(),
        });
        state.endorsed = None;
        state.search = search_of(&definition.node(), bytes_named(&state));
        // A version that links a library panel is not published before 0.15.0 (CON-36.8).
        state.uses = None;
        let before = before.map(|before| recorded("published", &before, None));
        let after = recorded("published", &identity, note);
        Ok(Planned {
            version,
            ..plain(state, before, Some(after))
        })
    }

    /// What restoring `version` writes (CON-48.6): the draft is that version, and nothing a reader
    /// sees changes.
    async fn restored(&self, seen: &Seen, version: &Identity) -> Result<Planned, Failure> {
        let store = self.acts.reading.store;
        let content = version_named(store, &seen.stored, version)
            .await?
            .ok_or_else(|| refused(ErrorCode::LIB_NOT_FOUND))?;
        let old = &seen.stored.state;
        let current = current_draft(store, old, self.ports.edits).await?;
        Self::check_state(seen, current.identity == *version)?;
        let after = i64::try_from(last_edit(store, old).await?).ok();
        let mut state = self.changed(old);
        state.draft = Some(EntryStateDraft {
            after: after
                .and_then(SafeInteger::new)
                .ok_or_else(Failure::internal)?,
            at: self.now.clone(),
            by: person_in(&self.requester.viewer),
            content,
        });
        let before = recorded("draft", &current.identity, None);
        Ok(plain(
            state,
            Some(before),
            Some(recorded("draft", version, None)),
        ))
    }

    /// `old` changed by the act (CON-48.2).
    fn changed(&self, old: &EntryStateDocument) -> EntryStateDocument {
        EntryStateDocument {
            changed: self.now.clone(),
            ..old.clone()
        }
    }

    /// What `request` writes. The order of the refusals (CON-62.7): not seen; a program (CON-16.20);
    /// a state that changed; an action the person lacks; the version or the draft; the state of the
    /// entry; the check.
    async fn planned(&self, seen: &Seen, request: &VersionRequest) -> Result<Planned, Failure> {
        if self.requester.viewer.asker.is_program() {
            return Err(refused(ErrorCode::LIB_PROGRAM_NOT_ALLOWED));
        }
        if seen.stored.identity != request.on {
            return Err(refused(ErrorCode::LIB_STATE_CHANGED));
        }
        // In the trash bin nobody holds the action, and whoever sees the entry is told its state.
        if !seen.in_trash && !seen.may.contains(Action::Publish) {
            return Err(refused(ErrorCode::LIB_NOT_ALLOWED));
        }
        match &request.act {
            VersionAct::Publish { draft, note } => self.published(seen, draft, note.as_ref()).await,
            VersionAct::Restore { version } => self.restored(seen, version).await,
        }
    }
}

/// Runs `request` for `requester`, a person (CON-16.12): checked on the entry, the folder tree and
/// the grants read from storage (CON-16.21); for `publish`, once the check of the whole draft with
/// the catalog of the person is `publishable` (CON-16.7); recorded `attempted` and announced; and
/// written as the next step of the entry, the commit point (STO-3.15). It answers the entry after
/// the act (CON-62.4).
///
/// # Errors
///
/// `CYX_LIB_NOT_FOUND` for an entry the person may not see or a version that is not of its history;
/// `CYX_LIB_PROGRAM_NOT_ALLOWED`; `CYX_LIB_STATE_CHANGED` when the entry or its draft changed;
/// `CYX_LIB_NOT_ALLOWED`; `CYX_LIB_WRONG_STATE` when the act would change nothing or the entry is in
/// the trash bin; `CYX_LIB_NOT_PUBLISHABLE`; `CYX_ACT_UNAVAILABLE` when the record cannot be written
/// (CON-15.4); the failure of asking for the catalog; the failures of storage. Nothing is published
/// or restored then.
pub async fn run_version_act(
    acts: FolderActs<'_>,
    requester: &Requester<'_>,
    request: &VersionRequest,
    uses: &dyn PanelUses,
    (ports, check): (VersionPorts<'_>, &dyn PublishCheck),
) -> Result<EntryDocument, Failure> {
    let wall = acts.writer.clock.wall_time();
    let making = Making {
        acts: &acts,
        requester,
        ports,
        check,
        now: instant_of(wall)?,
    };
    let tree = acts.reading.tree().await?;
    let seen = seen(acts.reading, &requester.viewer, &tree, &request.entry).await?;
    let planned = making.planned(&seen, request).await?;
    let made = ActMade {
        act: request.act.recorded(),
        entry: &request.entry,
        on: &request.on,
    };
    write_act(acts, requester, made, &tree, &planned).await?;
    let folder = std::slice::from_ref(&seen.stored.state.folder);
    touch_personal_folders(&acts, &tree, folder, &day_of(wall)?).await;
    let after = read_entry(acts.reading.store, &request.entry)
        .await?
        .ok_or_else(|| refused(ErrorCode::LIB_NOT_FOUND))?;
    let tree = read_tree_again(acts.reading, &tree).await?;
    received(acts.reading, &requester.viewer, &tree, &after, uses).await
}
