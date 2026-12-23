//! `POST /entries`: the file of an import, or a way of CON-16.11 that comes in a later version
//! (EXP-7.8, CON-62.5).

use ceyx_activity_log::record::RecordedAct;
use ceyx_contracts::document::Identifier;
use ceyx_contracts::generated::LibraryRequestRequest as Asked;
use ceyx_http_server::{InboundRequest, Reply, Status};
use ceyx_index::library::LibraryIndex;
use ceyx_library::entry::ListViewer;
use ceyx_library::import::{ImportFailure, ImportRequest, run_import};

use super::body::read_request;
use super::entries::{IndexUses, entry_reply};
use super::parameters::Query;
use super::person::LibraryPerson;
use super::refusal::{Later, import_refused, not_yet_available, parameter_invalid};
use super::routes::{LibraryRoutes, request_id_of};

impl LibraryRoutes<'_> {
    /// `POST /entries`: with the parameters `way=import` and, when given, `folder`, the file
    /// itself, of type `application/zip` (EXP-7.8), answered 201 with the `ceyx.entry` of the
    /// draft (EXP-7.10); without them, a `ceyx.library_request` whose ways come in later
    /// versions (CON-62.5).
    pub(super) async fn create_entry(
        &self,
        person: &LibraryPerson,
        request: InboundRequest,
    ) -> Reply {
        let query = match Query::read(&request.head.target, &["way", "folder"]) {
            Ok(query) => query,
            Err(invalid) => return parameter_invalid(&invalid.0),
        };
        let read = query
            .one_of("way", &["import"])
            .and_then(|way| Ok((way, query.id("folder")?)));
        let (way, folder) = match read {
            Ok(read) => read,
            Err(invalid) => return parameter_invalid(&invalid.0),
        };
        if way.is_none() {
            if folder.is_some() {
                return parameter_invalid("folder");
            }
            return match read_request(request, &[Asked::CreateDashboard, Asked::SaveLibraryPanel])
                .await
            {
                Ok(asked) if asked.request == Asked::SaveLibraryPanel => {
                    not_yet_available(Later::LibraryPanels)
                }
                Ok(_) => not_yet_available(Later::Editing),
                Err(reply) => reply,
            };
        }
        let reply = self.import(person, request, folder.as_ref()).await;
        self.metrics.import_done(reply.outcome());
        reply
    }

    /// The import of the file `request` carries into `folder` by `person`.
    async fn import(
        &self,
        person: &LibraryPerson,
        request: InboundRequest,
        folder: Option<&Identifier>,
    ) -> Reply {
        let request_id = match request_id_of(&request) {
            Ok(id) => id,
            Err(failure) => return Reply::failure(failure),
        };
        let file = match request.body.read_import_file(&request.head).await {
            Ok(file) => file,
            Err(failure) => return Reply::failure(failure),
        };
        self.imported(person, &file, folder, request_id).await
    }

    /// The import of `file` into `folder` by `person`.
    async fn imported(
        &self,
        person: &LibraryPerson,
        file: &[u8],
        folder: Option<&Identifier>,
        request_id: ceyx_contracts::generated::Uuid,
    ) -> Reply {
        let index: &LibraryIndex = self.index;
        let viewer = match ListViewer::new(person.asker(), self.roles, index, self.freshness) {
            Ok(viewer) => viewer,
            Err(failure) => return Reply::failure(failure),
        };
        let uses = IndexUses {
            index,
            freshness: self.freshness,
            viewer,
        };
        let requester = person.requester(request_id);
        let asked = ImportRequest { file, folder };
        match run_import(self.acts(), &requester, self.slots, asked, &uses).await {
            Ok(entry) => {
                self.entry_acted(&entry);
                entry_reply(Status::Created, &entry)
            }
            Err(refusal) => {
                let act = RecordedAct::Import;
                let failure = self
                    .refused_in_folder(&requester, act, folder, refusal.failure)
                    .await;
                import_refused(ImportFailure { failure, ..refusal })
            }
        }
    }
}
