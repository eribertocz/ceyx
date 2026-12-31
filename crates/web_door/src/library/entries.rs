//! The routes of entries: `GET /entries`, `POST /search`, `GET /entries/{entry}` and
//! `POST /entries/{entry}/acts` (CON-27.1, CON-62, CON-64.5, CON-65).

use ceyx_contracts::document::{Identifier, canonical_bytes};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{
    EntryDocument, EntryStateKind, GrantsGrantsItem, LibraryRequestRequest as Asked,
    PageItemContract, write_entry,
};
use ceyx_delivery::named_in;
use ceyx_http_server::{InboundRequest, Reply, ReplyBody, RequestHead, Status};
use ceyx_index::library::{Freshness, Search, SearchQuery};
use ceyx_library::entry::{
    EntryChange, EntryOutcome, EntryRequest, ListFilter, ListOrder, ListPage, ListViewer,
    ListedPage, PanelUses, list_entries, read_entry_for, run_entry_act, search_entries,
    try_move_entry,
};
use ceyx_library::folder::read_folder;
use ceyx_roles::{Grant, Level};
use ceyx_text::collation::Collation;

use super::body::{LibraryRequest, read_request};
use super::folders::{language_name, preview_reply};
use super::parameters::{InvalidParameter, Query};
use super::person::{ActedOn, LibraryPerson};
use super::publishing::VersionAsked;
use super::refusal::{Later, not_yet_available, panel_in_use, parameter_invalid};
use super::routes::{LibraryRoutes, entity_tag_of, path_id, request_id_of};
use crate::cursor::CursorList;
use crate::page::{Cut, PageEntry};

/// The items a page of search holds by default (CON-64.3).
const DEFAULT_LIMIT: usize = 50;

/// The grants of `items` as Roles takes them.
pub(super) fn grants_of(items: &[GrantsGrantsItem]) -> Vec<Grant> {
    items
        .iter()
        .filter_map(|item| {
            Some(Grant {
                group: item.group.clone(),
                level: Level::from_name(item.level.as_str())?,
            })
        })
        .collect()
}

/// The answer `status` with `entry` and its identity as `ETag` (CON-62.4, CON-29.6).
pub(super) fn entry_reply(status: Status, entry: &EntryDocument) -> Reply {
    let reply = Reply::new(
        status,
        ReplyBody::Json(canonical_bytes(&write_entry(entry))),
    );
    match entity_tag_of(&entry.identity) {
        Some(tag) => reply.with_identity(tag),
        None => Reply::failure(Failure::internal()),
    }
}

/// The kind of the parameter or member `kind`: `dashboard`, `pattern` or `library_panel`.
fn kind_of(kind: &str) -> Option<EntryStateKind> {
    match kind {
        "dashboard" => Some(EntryStateKind::Dashboard),
        "pattern" => Some(EntryStateKind::Pattern),
        "library_panel" => Some(EntryStateKind::LibraryPanel),
        _ => None,
    }
}

/// The entries the person may view that use a library panel, from the index (CON-16.4).
pub(super) struct IndexUses<'a> {
    /// The library in the index.
    pub(super) index: &'a ceyx_index::library::LibraryIndex,
    /// How fresh it is.
    pub(super) freshness: &'a (dyn ceyx_index::library::Freshness + Sync),
    /// The viewer.
    pub(super) viewer: ListViewer<'a>,
}

impl PanelUses for IndexUses<'_> {
    fn used_in(&self, panel: &Identifier) -> Result<Vec<Identifier>, Failure> {
        Ok(self
            .index
            .used_in(self.freshness, &self.viewer, panel)?
            .into_iter()
            .map(|entry| entry.id)
            .collect())
    }
}

/// What `GET /entries` asks, read from its parameters (CON-64.3, CON-64.5).
struct EntriesAsked {
    /// The filter.
    filter: ListFilter,
    /// The order; `opened` comes in 0.5.0.
    order: Option<ListOrder>,
    /// Whether `broken` is asked, which comes in 0.10.0.
    broken: bool,
    /// The limit of the page.
    limit: usize,
}

/// The parameters of `GET /entries`, read before any item is read (CON-64.3).
fn entries_asked(query: &Query) -> Result<EntriesAsked, InvalidParameter> {
    let kinds = ["dashboard", "pattern", "library_panel"];
    let order = match query.one_of("order", &["name", "changed", "opened"])? {
        None | Some("name") => Some(ListOrder::Name),
        Some("changed") => Some(ListOrder::Changed),
        Some(_) => None,
    };
    Ok(EntriesAsked {
        filter: ListFilter {
            folder: query.id("folder")?,
            kind: query.one_of("kind", &kinds)?.and_then(kind_of),
            trash: query.flag("trash")?,
        },
        order,
        broken: query.flag("broken")?,
        limit: query.limit()?,
    })
}

impl LibraryRoutes<'_> {
    /// The page `cut` asks of a list, that `list` gives once it knows where the page starts and
    /// how long it is: only the entries of the page are delivered.
    fn listed_page(
        cut: &Cut<'_>,
        list: impl FnOnce(ListPage<'_>) -> Result<ListedPage, Failure>,
    ) -> Result<Reply, Failure> {
        let start = cut.start()?;
        let page = list(ListPage {
            after: start
                .as_ref()
                .map(|place| (place.order_key.as_str(), place.id.as_str())),
            limit: cut.limit,
        })?;
        let entries = page
            .entries
            .into_iter()
            .map(|item| PageEntry {
                key: item.key,
                id: item.document.id.as_str().to_owned(),
                document: write_entry(&item.document),
            })
            .collect();
        cut.reply(entries, page.more, PageItemContract::CeyxEntry)
    }

    /// How the page of `list` after the cursor `after` is cut, of at most `limit` entries.
    fn cut<'a>(&'a self, after: Option<&'a str>, list: CursorList<'a>, limit: usize) -> Cut<'a> {
        Cut {
            keys: self.cursors,
            after,
            list,
            limit,
            now: self.writer.clock.wall_time(),
        }
    }

    /// `GET /entries` (`folder`, `kind`, `order`, `trash`, `broken`, `after`, `limit`): a page
    /// of the entries the person may view (CON-16.4, CON-64.5); `order=opened` and `broken`
    /// come in later versions (CON-62.5). A folder that does not exist or may not be seen is
    /// `CYX_LIB_NOT_FOUND` (CON-31.5).
    pub(super) async fn list_entries(&self, person: &LibraryPerson, head: &RequestHead) -> Reply {
        let known = [
            "folder", "kind", "order", "trash", "broken", "after", "limit",
        ];
        let read =
            Query::read(&head.target, &known).and_then(|query| Ok((entries_asked(&query)?, query)));
        let (asked, query) = match read {
            Ok(read) => read,
            Err(invalid) => return parameter_invalid(&invalid.0),
        };
        if asked.broken {
            return not_yet_available(Later::Editing);
        }
        let Some(order) = asked.order else {
            return not_yet_available(Later::Publishing);
        };
        let answer = async {
            if let Some(folder) = &asked.filter.folder
                && !asked.filter.trash
            {
                read_folder(self.reading(), &person.viewer(), folder).await?;
            }
            let viewer = ListViewer::new(person.asker(), self.roles, self.index, self.freshness)?;
            let collation = Collation::of(person.language)?;
            let checked = query.checked_form(language_name(person));
            let cut = self.cut(
                query.value("after"),
                person.list("GET /entries", &checked),
                asked.limit,
            );
            Self::listed_page(&cut, |page| {
                let index = (self.index, self.freshness as &dyn Freshness);
                list_entries(index, &viewer, &asked.filter, (order, &collation), page)
            })
        };
        answer.await.unwrap_or_else(Reply::failure)
    }

    /// `POST /search`: a page of the entries out of the trash bin the person may view that
    /// match `text`, in the order `name` (CON-65). Its address takes no parameter (CON-31.5).
    pub(super) async fn search(&self, person: &LibraryPerson, request: InboundRequest) -> Reply {
        if let Err(invalid) = Query::read(&request.head.target, &[]) {
            return parameter_invalid(&invalid.0);
        }
        let asked = match read_request(request, &[Asked::Search]).await {
            Ok(asked) => asked,
            Err(reply) => return reply,
        };
        let answer = async {
            let text = asked.text("text").unwrap_or_default();
            let query = SearchQuery::new(&text)
                .ok_or_else(|| Failure::new(ErrorCode::HTTP_BODY_INVALID))?;
            let kind = asked.text("kind").as_deref().and_then(kind_of);
            let limit = asked.integer("limit").unwrap_or(DEFAULT_LIMIT);
            let viewer = ListViewer::new(person.asker(), self.roles, self.index, self.freshness)?;
            let collation = Collation::of(person.language)?;
            let kept = self.catalogs.catalog(&person.person, person.language);
            // Without a catalog, or with one that cannot be read now, no name of the model is found:
            // the search of the library does not stop for a fault of its neighbor (PRI-18).
            let catalog = kept.await.unwrap_or_default();
            let named = named_in(catalog.as_deref(), &query);
            let kind_text = asked.text("kind").unwrap_or_default();
            let checked = format!(
                "language={}\nkind={kind_text}\nlimit={limit}\ntext={text}",
                language_name(person)
            );
            let after = asked.text("after");
            let cut = self.cut(
                after.as_deref(),
                person.list("POST /search", checked.as_bytes()),
                limit,
            );
            Self::listed_page(&cut, |page| {
                let index = (self.index, self.freshness as &dyn Freshness);
                let search = Search {
                    query: &query,
                    named: &named,
                };
                search_entries(index, &viewer, search, kind, &collation, page)
            })
        };
        answer.await.unwrap_or_else(Reply::failure)
    }

    /// `GET /entries/{entry}`: the entry as the person receives it (CON-16.10, CON-13.4).
    pub(super) async fn read_entry(&self, person: &LibraryPerson, head: &RequestHead) -> Reply {
        let Some(id) = path_id(&head.target, 0) else {
            return Reply::failure(Failure::new(ErrorCode::LIB_NOT_FOUND));
        };
        let answer = async {
            let uses = IndexUses {
                index: self.index,
                freshness: self.freshness,
                viewer: ListViewer::new(person.asker(), self.roles, self.index, self.freshness)?,
            };
            read_entry_for(self.reading(), &person.viewer(), &id, &uses).await
        };
        match answer.await {
            Ok(entry) => entry_reply(Status::Ok, &entry),
            Err(failure) => Reply::failure(failure),
        }
    }

    /// `POST /entries/{entry}/acts`: an act of CON-16.12, done or, for `move`, tried.
    pub(super) async fn entry_act(&self, person: &LibraryPerson, request: InboundRequest) -> Reply {
        let Some(entry) = path_id(&request.head.target, 1) else {
            return Reply::failure(Failure::new(ErrorCode::LIB_NOT_FOUND));
        };
        let request_id = match request_id_of(&request) {
            Ok(id) => id,
            Err(failure) => return Reply::failure(failure),
        };
        let accepted = [
            Asked::Rename,
            Asked::SetTags,
            Asked::Move,
            Asked::Publish,
            Asked::Restore,
            Asked::Delete,
            Asked::Recover,
            Asked::Endorse,
            Asked::RemoveEndorsement,
            Asked::DownloadDefinition,
        ];
        let asked = match read_request(request, &accepted).await {
            Ok(asked) => asked,
            Err(reply) => return reply,
        };
        match VersionAsked::of(&asked) {
            Ok(Some(act)) => {
                let act = (entry, &asked, act);
                let done = self.version_act(person, act, request_id).await;
                return done.unwrap_or_else(Reply::failure);
            }
            Ok(None) => {}
            Err(failure) => return Reply::failure(failure),
        }
        let Some(change) = change_of(&asked) else {
            return Reply::failure(Failure::internal());
        };
        let entry_request = match asked.on() {
            Ok(on) => EntryRequest { entry, on, change },
            Err(failure) => return Reply::failure(failure),
        };
        self.entry_act_of(person, &entry_request, asked.tried(), request_id)
            .await
            .unwrap_or_else(Reply::failure)
    }

    /// The act `entry_request` by `person`, done, or tried when `tried` (CON-62.3).
    async fn entry_act_of(
        &self,
        person: &LibraryPerson,
        entry_request: &EntryRequest,
        tried: bool,
        request_id: ceyx_contracts::generated::Uuid,
    ) -> Result<Reply, Failure> {
        let acts = self.acts();
        let requester = person.requester(request_id);
        if tried {
            let preview = try_move_entry(acts, &requester, entry_request).await?;
            return Ok(preview_reply(&preview));
        }
        let uses = IndexUses {
            index: self.index,
            freshness: self.freshness,
            viewer: ListViewer::new(person.asker(), self.roles, self.index, self.freshness)?,
        };
        match run_entry_act(acts, &requester, entry_request, &uses).await {
            Ok(EntryOutcome::Done(after)) => {
                self.entry_acted(&after);
                Ok(entry_reply(Status::Ok, &after))
            }
            Ok(EntryOutcome::PanelInUse(entries)) => Ok(panel_in_use(&entries)),
            Err(failure) => {
                let (act, entry) = (entry_request.change.recorded(), &entry_request.entry);
                Err(self
                    .refused_on_entry(&requester, act, entry, &uses, failure)
                    .await)
            }
        }
    }

    /// Notes the act of this server that left the entry `after`, for its event streams and its
    /// index. A folder that holds it and the index does not know is a personal folder the act
    /// stored for the first time (ROL-10.1): it is noted first, so that the server lists the
    /// entry at once (STO-5.2, CON-14.13).
    pub(super) fn entry_acted(&self, after: &EntryDocument) {
        let known = self.index.folder_view(self.freshness).is_ok_and(|view| {
            let folder = after.folder.as_ref();
            folder.is_none_or(|folder| view.folder(folder).is_some())
        });
        if !known {
            self.sessions.acted(ActedOn::Folders);
        }
        self.sessions.acted(ActedOn::Entry(after.id.clone()));
    }
}

/// The act of `asked` on the entry itself, or `None` for one on its versions.
fn change_of(asked: &LibraryRequest) -> Option<EntryChange> {
    Some(match asked.request {
        Asked::Rename => EntryChange::Rename {
            name: asked.text("name").unwrap_or_default(),
            description: asked.text("description"),
        },
        Asked::SetTags => EntryChange::SetTags {
            tags: asked.texts("tags"),
        },
        Asked::Move => EntryChange::Move {
            folder: asked.id("folder")?,
        },
        Asked::Delete => EntryChange::Delete,
        Asked::Recover => EntryChange::Recover,
        Asked::Endorse => EntryChange::Endorse,
        Asked::RemoveEndorsement => EntryChange::RemoveEndorsement,
        _ => return None,
    })
}
