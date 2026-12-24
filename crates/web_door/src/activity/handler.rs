//! The handler of `GET /activity` and the port it asks who reads (CON-15.5, CON-15.15).

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use ceyx_activity_log::read::{Filters, KeptSteps, Page, Position, read_page_keeping};
use ceyx_clock_and_randomness::Clock;
use ceyx_contracts::document::{Node, canonical_bytes};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{
    ActivityRecordPersonIdentity, Instant, PageContract, PageDocument, PageItem, PageItemContract,
    SessionsSessionKind, Uuid, write_activity_record, write_page,
};
use ceyx_http_server::{
    Handler, InboundRequest, Reply, ReplyBody, ReplyFuture, RequestHead, Status,
};
use ceyx_index::session::SessionPerson;
use ceyx_roles::Role;
use ceyx_storage::store::ObjectStore;

use super::parameters::Parameters;
use super::refusal::parameter_invalid;
use crate::cursor::{CursorKeys, CursorList, CursorPlace, read_cursor, write_cursor};
use crate::page::within_size;

/// The version of `ceyx.page` written (CON-64).
const PAGE_VERSION: &str = "1.0.0";

/// Who asks to read the log: the person of the session, and whether they hold `activity` as
/// well as `own_activity` (ROL-2.5, CON-15.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reader {
    /// The person of the session.
    pub person: ActivityRecordPersonIdentity,
    /// Whether they hold `activity`, which reads every record.
    pub reads_every_record: bool,
}

impl Reader {
    /// The reader of a session of `person`, with `role`, of kind `kind`: `activity` is held by
    /// an administrator, never on a `screen` session, which has only the actions of a Reader
    /// (ROL-2.5, ROL-2.6).
    #[must_use]
    pub fn of(person: &SessionPerson, role: Role, kind: SessionsSessionKind) -> Self {
        Self {
            person: ActivityRecordPersonIdentity {
                issuer: person.issuer().to_owned(),
                subject: person.subject().to_owned(),
            },
            reads_every_record: role == Role::Administrator && kind != SessionsSessionKind::Screen,
        }
    }
}

/// The future of a [`Reader`].
pub type ReaderFuture<'request> =
    Pin<Box<dyn Future<Output = Result<Reader, Failure>> + Send + 'request>>;

/// What `GET /activity` needs of the server, which the composition root gives.
pub trait ActivityReaders: Send + Sync {
    /// The reader of the valid session of `head` (SGN-4.5).
    ///
    /// # Errors
    ///
    /// `not_signed_in` without a valid session; the failure of storage.
    fn reader_of<'request>(&'request self, head: &'request RequestHead) -> ReaderFuture<'request>;
}

/// The handler of `GET /activity`: one page of the log, newest first, as `ceyx.page` of
/// `ceyx.activity_record` (CON-15.5, CON-15.15, CON-31).
pub struct ActivityHandler {
    /// Who reads.
    readers: Arc<dyn ActivityReaders>,
    /// The store the log is read from.
    store: &'static dyn ObjectStore,
    /// The steps of the log read by the pages before.
    kept: KeptSteps,
    /// The keys of the cursors (CON-31.2).
    keys: CursorKeys,
    /// The clock port, for the age of a cursor (ENG-4.2).
    clock: Arc<dyn Clock>,
}

impl ActivityHandler {
    /// The handler over `readers`, reading `store`, with the cursors of `keys` and `clock`.
    #[must_use]
    pub fn new(
        readers: Arc<dyn ActivityReaders>,
        store: &'static dyn ObjectStore,
        keys: CursorKeys,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            readers,
            store,
            kept: KeptSteps::default(),
            keys,
            clock,
        }
    }

    /// The reply to `request`.
    async fn reply(&self, request: InboundRequest) -> Reply {
        let reader = match self.readers.reader_of(&request.head).await {
            Ok(reader) => reader,
            Err(failure) => return Reply::failure(failure),
        };
        let parameters = match Parameters::read(&request.head.target) {
            Ok(parameters) => parameters,
            Err(invalid) => return parameter_invalid(&invalid.0),
        };
        self.page_reply(&reader, &parameters)
            .await
            .unwrap_or_else(Reply::failure)
    }

    /// The page `parameters` ask of `reader`.
    ///
    /// # Errors
    ///
    /// `CYX_ACT_NOT_ALLOWED` when a reader without `activity` names another person;
    /// `CYX_HTTP_CURSOR_INVALID` for a cursor that is not one of these parameters; the failure
    /// of the store.
    async fn page_reply(&self, reader: &Reader, parameters: &Parameters) -> Result<Reply, Failure> {
        let person = match &parameters.person {
            Some(person) if !reader.reads_every_record && *person != reader.person => {
                return Err(Failure::new(ErrorCode::ACT_NOT_ALLOWED));
            }
            Some(person) => Some(person.clone()),
            None if reader.reads_every_record => None,
            None => Some(reader.person.clone()),
        };
        let checked = parameters.checked_form(person.as_ref());
        let list = CursorList {
            route: "GET /activity",
            issuer: &reader.person.issuer,
            subject: &reader.person.subject,
            parameters: &checked,
        };
        let now = self.clock.wall_time();
        let after = parameters
            .after
            .as_deref()
            .map(|text| position_of(&read_cursor(&self.keys, text, &list, now)?))
            .transpose()?;
        let filters = Filters {
            person,
            object: parameters.object.clone(),
            act: parameters.act,
            outcome: parameters.outcome,
            from: parameters.from.clone(),
            to: parameters.to.clone(),
            after,
        };
        let page =
            read_page_keeping(self.store, &self.kept, now, &filters, parameters.limit).await?;
        let page = sized(page);
        let after = page
            .next
            .as_ref()
            .map(|next| {
                let place = CursorPlace {
                    order_key: next.at.as_str().to_owned(),
                    id: next.record_id.as_str().to_owned(),
                };
                write_cursor(&self.keys, &place, &list, now)
            })
            .transpose()?;
        let bytes = canonical_bytes(&write_page(&page_document(&page, after)));
        Ok(Reply::new(Status::Ok, ReplyBody::Json(bytes)))
    }
}

impl Handler for ActivityHandler {
    fn handle(&self, request: InboundRequest) -> ReplyFuture<'_> {
        Box::pin(self.reply(request))
    }
}

/// The position of the log a cursor holds.
///
/// # Errors
///
/// `CYX_HTTP_CURSOR_INVALID` when it holds no instant or no identifier of a record: a cursor of
/// another list.
fn position_of(place: &CursorPlace) -> Result<Position, Failure> {
    let invalid = || Failure::new(ErrorCode::HTTP_CURSOR_INVALID);
    Ok(Position {
        at: Instant::parse(&place.order_key).ok_or_else(invalid)?,
        record_id: Uuid::parse(&place.id).ok_or_else(invalid)?,
    })
}

/// `page` ended before the record that would take it past 16 MiB, the next page starting after
/// the last one kept (CON-64.6).
pub(super) fn sized(mut page: Page) -> Page {
    let documents: Vec<Node> = page.records.iter().map(write_activity_record).collect();
    let count = within_size(documents.iter());
    if count < page.records.len() {
        page.records.truncate(count);
        page.next = page.records.last().map(|record| Position {
            at: record.at.clone(),
            record_id: record.record_id.clone(),
        });
    }
    page
}

/// `ceyx.page` of the records of `page`, with the cursor `after` of the next one.
fn page_document(page: &Page, after: Option<String>) -> PageDocument {
    PageDocument {
        after,
        contract: PageContract::CeyxPage,
        contract_version: PAGE_VERSION.to_owned(),
        items: page
            .records
            .iter()
            .map(|record| PageItem {
                contract: PageItemContract::CeyxActivityRecord,
                as_read: write_activity_record(record),
            })
            .collect(),
    }
}
