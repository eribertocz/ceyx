//! The routes of the versions of an entry: `GET /entries/{entry}/versions`,
//! `GET /entries/{entry}/versions/{version}`, `GET /entries/{entry}/draft` and
//! `POST /entries/{entry}/check` (CON-27.1, CON-6, CON-62.7, CON-68). Each answers a definition or a
//! report only after Delivery with the catalog of the person (CON-1.25).

use ceyx_contracts::document::{DocumentIdentity, Identifier, canonical_bytes};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{
    EntryVersionDocument, Identity, LibraryRequestRequest as Asked, PageItemContract,
    write_check_report, write_entry_version,
};
use ceyx_crypto::sha256;
use ceyx_edits::CheckScope;
use ceyx_http_server::{InboundRequest, Reply, ReplyBody, RequestHead, Status};
use ceyx_library::version::{
    Definition, VersionPorts, read_current_draft, read_history, read_version, version_to_check,
};

use super::body::{LibraryRequest, read_request};
use super::check::DeliveredCheck;
use super::folders::language_name;
use super::parameters::Query;
use super::person::LibraryPerson;
use super::refusal::{body_invalid, parameter_invalid};
use super::routes::{LibraryRoutes, path_id, path_segment};
use crate::page::{Cut, PageEntry, page_reply};
use crate::sign_in::query::percent_decoded;

/// `CYX_LIB_NOT_FOUND`: what does not have the form of its place in the path names nothing (PRI-8).
fn not_found() -> Reply {
    Reply::failure(Failure::new(ErrorCode::LIB_NOT_FOUND))
}

/// The answer 200 with `definition`, a version as the person receives it. Its `ETag` is the identity
/// of the bytes answered, not of the version stored, which Delivery may have changed (CON-29.6).
fn definition_reply(definition: &Definition) -> Reply {
    let bytes = definition.bytes();
    let identity = DocumentIdentity::of(&bytes, &sha256);
    Reply::new(Status::Ok, ReplyBody::Json(bytes)).with_identity(identity)
}

/// The item of the page of a history that holds `version`: its order key is its number, which no
/// later version changes.
fn page_entry(version: &EntryVersionDocument) -> PageEntry {
    PageEntry {
        key: version.number.get().to_string(),
        id: version.identity.as_str().to_owned(),
        document: write_entry_version(version),
    }
}

/// The number the order key `key` of a version writes.
fn number_of(key: &str) -> u64 {
    key.parse().unwrap_or_default()
}

/// What `asked` checks (CON-6.6): the `tab`, the `panel` or neither, never both (CON-62.2).
fn scope_ids(asked: &LibraryRequest) -> Option<(Option<Identifier>, Option<Identifier>)> {
    match (asked.id("tab"), asked.id("panel")) {
        (Some(_), Some(_)) => None,
        ids => Some(ids),
    }
}

impl<'a> LibraryRoutes<'a> {
    /// What the versions of an entry need, for `person`.
    pub(super) fn version_ports(&self, person: &LibraryPerson) -> VersionPorts<'a> {
        VersionPorts {
            edits: self.edits,
            catalogs: self.catalogs,
            language: person.language,
        }
    }

    /// `GET /entries/{entry}/versions` (`after`, `limit`): a page of the published versions, newest
    /// first (CON-68.1).
    pub(super) async fn list_versions(&self, person: &LibraryPerson, head: &RequestHead) -> Reply {
        let read = Query::read(&head.target, &["after", "limit"])
            .and_then(|query| Ok((query.limit()?, query)));
        let (limit, query) = match read {
            Ok(read) => read,
            Err(invalid) => return parameter_invalid(&invalid.0),
        };
        let Some(entry) = path_id(&head.target, 1) else {
            return not_found();
        };
        let answer = async {
            let versions = read_history(self.reading(), &person.viewer(), &entry).await?;
            let mut checked = query.checked_form(language_name(person));
            checked.extend_from_slice(b"\nentry=");
            checked.extend_from_slice(entry.as_str().as_bytes());
            let cut = Cut {
                keys: self.cursors,
                after: query.value("after"),
                list: person.list("GET /entries/{entry}/versions", &checked),
                limit,
                now: self.writer.clock.wall_time(),
            };
            let entries = versions.iter().map(page_entry).collect();
            let newest_first = |left: (&str, &str), right: (&str, &str)| {
                number_of(right.0).cmp(&number_of(left.0))
            };
            page_reply(
                entries,
                PageItemContract::CeyxEntryVersion,
                &cut,
                &newest_first,
            )
        };
        answer.await.unwrap_or_else(Reply::failure)
    }

    /// `GET /entries/{entry}/versions/{version}`: a version of the history, for whoever holds `view`.
    pub(super) async fn read_version(&self, person: &LibraryPerson, head: &RequestHead) -> Reply {
        let version = path_segment(&head.target, 0).and_then(percent_decoded);
        let version = version.and_then(|version| Identity::parse(&version));
        let (Some(entry), Some(version)) = (path_id(&head.target, 2), version) else {
            return not_found();
        };
        let ports = self.version_ports(person);
        let named = (&entry, &version);
        read_version(self.reading(), &person.viewer(), named, ports)
            .await
            .map_or_else(Reply::failure, |definition| definition_reply(&definition))
    }

    /// `GET /entries/{entry}/draft`: the current draft, for whoever holds `edit` (STO-6.2).
    pub(super) async fn read_draft(&self, person: &LibraryPerson, head: &RequestHead) -> Reply {
        let Some(entry) = path_id(&head.target, 1) else {
            return not_found();
        };
        let ports = self.version_ports(person);
        read_current_draft(self.reading(), &person.viewer(), &entry, ports)
            .await
            .map_or_else(Reply::failure, |definition| definition_reply(&definition))
    }

    /// `POST /entries/{entry}/check`: the report of a version, whole or of one tab or panel, for
    /// whoever holds `edit` (CON-6.6): the findings `publish` decides by.
    pub(super) async fn check_entry(
        &self,
        person: &LibraryPerson,
        request: InboundRequest,
    ) -> Reply {
        let entry = path_id(&request.head.target, 1);
        let asked = match read_request(request, &[Asked::Check]).await {
            Ok(asked) => asked,
            Err(reply) => return reply,
        };
        let Some((tab, panel)) = scope_ids(&asked) else {
            return body_invalid();
        };
        let Some(entry) = entry else {
            return not_found();
        };
        let scope = match (&tab, &panel) {
            (Some(tab), _) => CheckScope::Tab(tab),
            (None, Some(panel)) => CheckScope::Panel(panel),
            (None, None) => CheckScope::Whole,
        };
        let answer = async {
            let version = asked.identity("version")?;
            let ports = self.version_ports(person);
            let named = (&entry, &version);
            let read = version_to_check(self.reading(), &person.viewer(), named, ports).await?;
            let version = (&version, &read.definition);
            DeliveredCheck(self.check).report(&entry, version, scope, read.catalog.as_deref())
        };
        match answer.await {
            Ok(report) => Reply::new(
                Status::Ok,
                ReplyBody::Json(canonical_bytes(&write_check_report(&report))),
            ),
            Err(failure) => Reply::failure(failure),
        }
    }
}
