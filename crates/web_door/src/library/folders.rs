//! The routes of folders: `GET /folders`, `GET /folders/{folder}`, `POST /folders` and
//! `POST /folders/{folder}/acts` (CON-27.1, CON-62, CON-63, CON-64.4).

use ceyx_activity_log::record::RecordedAct;
use ceyx_contracts::document::{Identifier, canonical_bytes};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{
    FolderDocument, LibraryRequestRequest as Asked, PageItemContract, write_access_preview,
    write_folder,
};
use ceyx_http_server::{InboundRequest, Reply, ReplyBody, RequestHead, Status};
use ceyx_library::entry::place_in;
use ceyx_library::folder::{
    GrantsRequest, Requester, TreeRequest, deliver, personal_folder_id, personal_folder_id_in,
    read_folder, run_tree_act, set_grants, try_move_folder, try_set_grants,
};
use ceyx_roles::{Action, Grant, Item, Level};
use ceyx_storage::tree::FolderOwner;
use ceyx_text::collation::Collation;

use super::body::{LibraryRequest, read_request, text_of};
use super::parameters::Query;
use super::person::{ActedOn, LibraryPerson};
use super::refusal::parameter_invalid;
use super::refused::folder_act_recorded;
use super::routes::{LibraryRoutes, entity_tag_of, path_id, request_id_of};
use crate::page::{Cut, PageEntry, page_reply};

/// The answer `status` with `folder` and its identity as `ETag` (CON-62.4, CON-29.6).
fn folder_reply(status: Status, folder: &FolderDocument) -> Reply {
    let reply = Reply::new(
        status,
        ReplyBody::Json(canonical_bytes(&write_folder(folder))),
    );
    match entity_tag_of(&folder.identity) {
        Some(tag) => reply.with_identity(tag),
        None => Reply::failure(Failure::internal()),
    }
}

/// The grants of a `set_grants` request (CON-62.2).
fn grants_of(request: &LibraryRequest) -> Vec<Grant> {
    request
        .objects("grants")
        .into_iter()
        .filter_map(|(group, level, _)| {
            Some(Grant {
                group: group?,
                level: Level::from_name(&level?)?,
            })
        })
        .collect()
}

impl LibraryRoutes<'_> {
    /// `GET /folders/{folder}`: the folder as the person receives it (CON-17.6).
    pub(super) async fn read_folder(&self, person: &LibraryPerson, head: &RequestHead) -> Reply {
        let Some(id) = path_id(&head.target, 0) else {
            return Reply::failure(Failure::new(ErrorCode::LIB_NOT_FOUND));
        };
        match read_folder(self.reading(), &person.viewer(), &id).await {
            Ok(folder) => folder_reply(Status::Ok, &folder),
            Err(failure) => Reply::failure(failure),
        }
    }

    /// The folders of the list of `query` the person may view, from the index, each whole:
    /// with `parent`, only those directly in it; with `trash`, only the folders deleted in the
    /// trash bin (CON-64.4, CON-66.2).
    async fn listed_folders(
        &self,
        person: &LibraryPerson,
        parent: Option<&Identifier>,
        trash: bool,
    ) -> Result<Vec<FolderDocument>, Failure> {
        let view = self.index.folder_view(self.freshness)?;
        let asker = person.asker();
        let grants = |id: &Identifier| super::entries::grants_of(view.grants(id));
        let most = view.folders().count();
        let mut listed = Vec::new();
        for folder in view.folders() {
            let deleted = folder
                .trash
                .as_ref()
                .is_some_and(|held| held.with.is_none());
            if trash {
                if deleted {
                    listed.extend(
                        read_folder(self.reading(), &person.viewer(), &folder.id)
                            .await
                            .ok(),
                    );
                }
                continue;
            }
            if folder.in_trash()
                || parent.is_some_and(|parent| folder.parent.as_ref() != Some(parent))
            {
                continue;
            }
            let Some(place) = place_in(&folder.id, &|id| view.folder(id), &grants, most) else {
                continue;
            };
            let may = place.may(&asker, Item::Folder, self.roles);
            if !may.is_empty() {
                let effective = place.effective(self.roles);
                listed.push(deliver(
                    folder,
                    place.own_grants(),
                    effective.as_ref(),
                    &may,
                )?);
            }
        }
        if !trash && parent.is_none() {
            listed.extend(self.own_unstored(person, &view).await?);
        }
        Ok(listed)
    }

    /// The person's own personal folder when it is not stored yet, read as an empty folder
    /// (ROL-10.1), or `None`.
    async fn own_unstored(
        &self,
        person: &LibraryPerson,
        view: &ceyx_index::library::FolderView,
    ) -> Result<Option<FolderDocument>, Failure> {
        let owner = person.viewer().owner();
        let own = match view.tree() {
            Some(tree) => personal_folder_id_in(tree, &owner)?,
            None => personal_folder_id(&owner)?,
        };
        if view.folder(&own).is_some() || !person.asker().may_ever(Action::PersonalFolder) {
            return Ok(None);
        }
        read_folder(self.reading(), &person.viewer(), &own)
            .await
            .map(Some)
    }

    /// `GET /folders` (`parent`, `trash`, `after`, `limit`): a page of the folders the person
    /// may view, in the order `name` (CON-64.4).
    pub(super) async fn list_folders(&self, person: &LibraryPerson, head: &RequestHead) -> Reply {
        let read =
            Query::read(&head.target, &["parent", "trash", "after", "limit"]).and_then(|query| {
                Ok((
                    query.id("parent")?,
                    query.flag("trash")?,
                    query.limit()?,
                    query,
                ))
            });
        let (parent, trash, limit, query) = match read {
            Ok(read) => read,
            Err(invalid) => return parameter_invalid(&invalid.0),
        };
        let answer = async {
            let folders = self.listed_folders(person, parent.as_ref(), trash).await?;
            let collation = Collation::of(person.language)?;
            let mut entries: Vec<PageEntry> = folders
                .iter()
                .map(|folder| PageEntry {
                    key: folder.name.clone(),
                    id: folder.id.as_str().to_owned(),
                    document: write_folder(folder),
                })
                .collect();
            let order = |left: (&str, &str), right: (&str, &str)| {
                collation
                    .compare(left.0, right.0)
                    .then_with(|| left.1.cmp(right.1))
            };
            entries.sort_by(|left, right| order((&left.key, &left.id), (&right.key, &right.id)));
            let checked = query.checked_form(language_name(person));
            let cut = Cut {
                keys: self.cursors,
                after: query.value("after"),
                list: person.list("GET /folders", &checked),
                limit,
                now: self.writer.clock.wall_time(),
            };
            page_reply(entries, PageItemContract::CeyxFolder, &cut, &order)
        };
        answer.await.unwrap_or_else(Reply::failure)
    }

    /// `POST /folders`: `create_folder` (CON-62.4): 201 with the new folder.
    pub(super) async fn create_folder(
        &self,
        person: &LibraryPerson,
        request: InboundRequest,
    ) -> Reply {
        let request_id = match request_id_of(&request) {
            Ok(id) => id,
            Err(failure) => return Reply::failure(failure),
        };
        let asked = match read_request(request, &[Asked::CreateFolder]).await {
            Ok(asked) => asked,
            Err(reply) => return reply,
        };
        let parent = asked.id("parent");
        let tree_request = TreeRequest::Create {
            parent: parent.clone(),
            name: asked.text("name").unwrap_or_default(),
        };
        let requester = person.requester(request_id);
        let id = match run_tree_act(self.acts(), &requester, &tree_request).await {
            Ok(id) => id,
            Err(failure) => {
                let act = RecordedAct::CreateFolder;
                let answered = self.refused_in_folder(&requester, act, parent.as_ref(), failure);
                return Reply::failure(answered.await);
            }
        };
        self.sessions.acted(ActedOn::Folders);
        match read_folder(self.reading(), &person.viewer(), &id).await {
            Ok(folder) => folder_reply(Status::Created, &folder),
            Err(failure) => Reply::failure(failure),
        }
    }

    /// `POST /folders/{folder}/acts`: an act of CON-17.10, done or tried (CON-62.3, CON-62.4).
    pub(super) async fn folder_act(
        &self,
        person: &LibraryPerson,
        request: InboundRequest,
    ) -> Reply {
        let Some(folder) = path_id(&request.head.target, 1) else {
            return Reply::failure(Failure::new(ErrorCode::LIB_NOT_FOUND));
        };
        let request_id = match request_id_of(&request) {
            Ok(id) => id,
            Err(failure) => return Reply::failure(failure),
        };
        let accepted = [
            Asked::RenameFolder,
            Asked::MoveFolder,
            Asked::DeleteFolder,
            Asked::RecoverFolder,
            Asked::SetGrants,
            Asked::ReassignPersonalFolder,
        ];
        let asked = match read_request(request, &accepted).await {
            Ok(asked) => asked,
            Err(reply) => return reply,
        };
        let requester = person.requester(request_id);
        match self.folder_act_of(&requester, &folder, &asked).await {
            Ok(Some(tried)) => tried,
            Ok(None) => match read_folder(self.reading(), &person.viewer(), &folder).await {
                Ok(after) => folder_reply(Status::Ok, &after),
                Err(failure) => Reply::failure(failure),
            },
            Err(failure) => match folder_act_recorded(asked.request) {
                Some(act) if !asked.tried() => {
                    let answered = self.refused_in_folder(&requester, act, Some(&folder), failure);
                    Reply::failure(answered.await)
                }
                _ => Reply::failure(failure),
            },
        }
    }

    /// The act `asked` on `folder` by `requester`: done, or tried with its answer.
    async fn folder_act_of(
        &self,
        requester: &Requester<'_>,
        folder: &Identifier,
        asked: &LibraryRequest,
    ) -> Result<Option<Reply>, Failure> {
        let acts = self.acts();
        let on = asked.on()?;
        let tree_request = match asked.request {
            Asked::SetGrants => {
                let grants = GrantsRequest {
                    folder: folder.clone(),
                    on,
                    grants: grants_of(asked),
                };
                if asked.tried() {
                    let tried = try_set_grants(acts, requester, self.declared, &grants).await?;
                    return Ok(Some(preview_reply(&tried)));
                }
                set_grants(acts, requester, self.declared, &grants).await?;
                self.sessions.acted(ActedOn::Grants(folder.clone()));
                return Ok(None);
            }
            Asked::MoveFolder if asked.tried() => {
                let parent = asked.id("parent");
                let tried = try_move_folder(acts, requester, folder, &on, parent.as_ref()).await?;
                return Ok(Some(preview_reply(&tried)));
            }
            Asked::RenameFolder => TreeRequest::Rename {
                folder: folder.clone(),
                on,
                name: asked.text("name").unwrap_or_default(),
            },
            Asked::MoveFolder => TreeRequest::Move {
                folder: folder.clone(),
                on,
                parent: asked.id("parent"),
            },
            Asked::DeleteFolder => TreeRequest::Delete {
                folder: folder.clone(),
                on,
            },
            Asked::RecoverFolder => TreeRequest::Recover {
                folder: folder.clone(),
                on,
            },
            _ => self.reassigned(asked, folder, on).await?,
        };
        run_tree_act(acts, requester, &tree_request).await?;
        self.sessions.acted(ActedOn::Folders);
        Ok(None)
    }

    /// `reassign_personal_folder` of `folder` to the `owner` asked (ROL-10.5).
    ///
    /// # Errors
    ///
    /// `CYX_LIB_NOT_ALLOWED` when the owner is no person the server knows; the failure of
    /// storage.
    async fn reassigned(
        &self,
        asked: &LibraryRequest,
        folder: &Identifier,
        on: ceyx_contracts::generated::Identity,
    ) -> Result<TreeRequest, Failure> {
        let owner = asked
            .object("owner")
            .and_then(|node| {
                Some(FolderOwner {
                    issuer: text_of(node, "issuer")?,
                    subject: text_of(node, "subject")?,
                })
            })
            .ok_or_else(Failure::internal)?;
        let to = self
            .sessions
            .new_owner(&owner)
            .await?
            .ok_or_else(|| Failure::new(ErrorCode::LIB_NOT_ALLOWED))?;
        Ok(TreeRequest::Reassign {
            folder: folder.clone(),
            on,
            to,
        })
    }
}

/// The answer 200 with the access preview `tried` (CON-62.3).
pub(super) fn preview_reply(tried: &ceyx_contracts::generated::AccessPreviewDocument) -> Reply {
    Reply::new(
        Status::Ok,
        ReplyBody::Json(canonical_bytes(&write_access_preview(tried))),
    )
}

/// The language of the interface of `person`, as a cursor of the order `name` holds it
/// (CON-31.2).
pub(super) const fn language_name(person: &LibraryPerson) -> &'static str {
    match person.language {
        ceyx_text::collation::InterfaceLanguage::English => "en",
        ceyx_text::collation::InterfaceLanguage::Spanish => "es",
    }
}
