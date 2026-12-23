//! The S3 store (STO-4.6, STO-4.8, STO-4.12, STO-4.19, PRF-5.3, PRF-5.7): the four operations
//! of storage over S3-compatible object storage, through the door HTTP client.

use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, Randomness};
use ceyx_contracts::error::{ErrorClass, Failure};
use ceyx_http_client::{HttpClient, Method, OutboundAnswer, OutboundCall, OutboundFailure};
use ceyx_telemetry::{Outcome, StorageOperation};

use super::credential_source::CredentialSource;
use super::failures::{corrupt, unavailable};
use super::held_credentials::{HeldCredentials, TemporarySource};
use super::list_page::read_list_page;
use super::retry_budget::{RetryBudget, pause};
use super::s3_location::S3Location;
use super::s3_request::UnsignedRequest;
use super::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture, StoreTelemetry};

/// The largest answer whose body is never kept: that of a create, a delete or the clock check,
/// and of a read that finds no object (STO-4.12). A read accepts at least this much.
pub(super) const SMALL_ANSWER_BYTES: u64 = 64 * 1024;

/// The largest answer of a page of a list (STO-4.18).
const LIST_ANSWER_BYTES: u64 = 4 * 1024 * 1024;

/// The pause before each retry, before its random part (PRF-5.7).
const PAUSES: [Duration; 2] = [Duration::from_millis(200), Duration::from_millis(400)];

/// Status 404.
const NOT_FOUND: u16 = 404;

/// Status 409: a write in course.
const CONFLICT: u16 = 409;

/// Status 412: the object exists.
const PRECONDITION_FAILED: u16 = 412;

/// Status 429.
const TOO_MANY_REQUESTS: u16 = 429;

/// How a call ended: an answer, or a failure without one.
pub(super) type Reply = Result<OutboundAnswer, OutboundFailure>;

/// What the store signs with.
enum Credentials {
    /// Static keys, read once (STO-4.17).
    Static(super::static_keys::StaticKeys),
    /// The temporary set held, renewed before it expires (STO-4.19).
    Temporary(HeldCredentials),
}

/// A store on S3-compatible object storage.
pub struct S3Store {
    /// Where its objects are.
    location: S3Location,
    /// What it signs with.
    credentials: Credentials,
    /// The door of outbound calls.
    http: Arc<HttpClient>,
    /// The clock of the signatures, the pauses and the budget.
    pub(super) clock: Arc<dyn Clock>,
    /// The randomness of the pauses and of the proof's name.
    pub(super) randomness: Arc<dyn Randomness>,
    /// The requests of the last 10 s, for the budget of retries.
    pub(super) budget: RetryBudget,
    /// Where each request sent is counted.
    telemetry: StoreTelemetry,
}

impl S3Store {
    /// The store of `location`, signing with the credentials of `source`, calling through
    /// `http`. With a source of temporary credentials, the composition root then calls
    /// [`S3Store::obtain_first_credentials`] before the proof (STO-4.19).
    #[must_use]
    pub fn new(
        location: S3Location,
        source: CredentialSource,
        http: Arc<HttpClient>,
        clock: Arc<dyn Clock>,
        randomness: Arc<dyn Randomness>,
    ) -> Self {
        let credentials = match source {
            CredentialSource::StaticKeys(keys) => Credentials::Static(keys),
            CredentialSource::WebIdentity(source) => {
                Credentials::Temporary(HeldCredentials::new(TemporarySource::WebIdentity(source)))
            }
            CredentialSource::InstanceRole(source) => {
                Credentials::Temporary(HeldCredentials::new(TemporarySource::InstanceRole(source)))
            }
        };
        Self {
            location,
            credentials,
            http,
            clock,
            randomness,
            budget: RetryBudget::default(),
            telemetry: StoreTelemetry::default(),
        }
    }

    /// Obtains the first temporary set, at start and before the proof (STO-4.19). Static keys
    /// need no attempt.
    ///
    /// # Errors
    ///
    /// `CYX_STO_UNAVAILABLE` when the attempt fails: the server does not start.
    pub async fn obtain_first_credentials(&self) -> Result<(), Failure> {
        match &self.credentials {
            Credentials::Static(_) => Ok(()),
            Credentials::Temporary(held) => {
                held.current(&*self.clock, &self.http).await.map(|_| ())
            }
        }
    }

    /// The request of a read of `name`, accepting `maximum_bytes`.
    pub(super) fn read_request(&self, name: &ObjectName, maximum_bytes: u64) -> UnsignedRequest {
        UnsignedRequest::new(
            Method::Get,
            self.location.object_target(name),
            maximum_bytes,
        )
    }

    /// Signs `request` now, with the keys or the set held at this moment, and sends it once as
    /// `call`, counted as one request. The budget is the caller's.
    ///
    /// # Errors
    ///
    /// `CYX_STO_UNAVAILABLE` when no unexpired set is held (STO-4.19); `CYX_INTERNAL` when the
    /// request cannot be signed.
    pub(super) async fn send_once(
        &self,
        call: OutboundCall,
        request: &UnsignedRequest,
    ) -> Result<Reply, Failure> {
        let signed = match &self.credentials {
            Credentials::Static(keys) => {
                request.signed(self.clock.wall_time(), &self.location, keys)?
            }
            Credentials::Temporary(held) => {
                let set = held.current(&*self.clock, &self.http).await?;
                request.signed(self.clock.wall_time(), &self.location, &*set)?
            }
        };
        let sending = self.http.send(call, signed);
        Ok(match operation_of(call) {
            Some(operation) => {
                self.telemetry
                    .measured(operation, sending, outcome_of)
                    .await
            }
            None => sending.await,
        })
    }

    /// Sends `request` as `call`, then retries it at most twice while it fails, expires or is
    /// answered 5xx or 429, and the budget allows (PRF-5.4, PRF-5.7).
    async fn send_with_retries(
        &self,
        call: OutboundCall,
        request: &UnsignedRequest,
    ) -> Result<Reply, Failure> {
        self.budget.count_first(self.clock.monotonic());
        let mut reply = self.send_once(call, request).await?;
        for base in PAUSES {
            if !is_retried(&reply) || !self.budget.take_retry(self.clock.monotonic()) {
                break;
            }
            self.clock.sleep(pause(base, &*self.randomness)?).await;
            reply = self.send_once(call, request).await?;
        }
        Ok(reply)
    }

    /// The create of STO-4.6: never retried (PRF-5.3).
    async fn create_object(
        &self,
        name: &ObjectName,
        body: Vec<u8>,
    ) -> Result<CreateOutcome, Failure> {
        let mut request = UnsignedRequest::new(
            Method::Put,
            self.location.object_target(name),
            SMALL_ANSWER_BYTES,
        );
        request.signed_headers = vec![("if-none-match".to_owned(), "*".to_owned())];
        request.unsigned_headers = vec![(
            "content-type".to_owned(),
            "application/octet-stream".to_owned(),
        )];
        request.body = body;
        self.budget.count_first(self.clock.monotonic());
        match self
            .send_once(OutboundCall::StorageCreate, &request)
            .await?
        {
            Ok(answer) if is_success(answer.status()) => Ok(CreateOutcome::Created),
            Ok(answer) if answer.status() == PRECONDITION_FAILED => Ok(CreateOutcome::Exists),
            Ok(answer) if answer.status() == CONFLICT || is_server_error(answer.status()) => {
                Ok(CreateOutcome::Unclear)
            }
            Ok(_) => Err(unavailable()),
            Err(_) => Ok(CreateOutcome::Unclear),
        }
    }

    /// The read of STO-4.12: the answer may be as large as the larger of `maximum_bytes` and
    /// 64 KiB, so that the error body of a 404 is read; an object larger than `maximum_bytes`
    /// is `CYX_STO_CORRUPT`.
    async fn read_object(
        &self,
        name: &ObjectName,
        maximum_bytes: u64,
    ) -> Result<ReadOutcome, Failure> {
        let request = self.read_request(name, maximum_bytes.max(SMALL_ANSWER_BYTES));
        match self
            .send_with_retries(OutboundCall::StorageRead, &request)
            .await?
        {
            Ok(answer) if answer.status() == 200 => {
                let body = answer.into_body();
                if u64::try_from(body.len()).map_or(true, |length| length > maximum_bytes) {
                    Err(corrupt())
                } else {
                    Ok(ReadOutcome::Found(body))
                }
            }
            Ok(answer) if answer.status() == NOT_FOUND => Ok(ReadOutcome::Absent),
            Err(OutboundFailure::AnswerTooLarge) => Err(corrupt()),
            _ => Err(unavailable()),
        }
    }

    /// The delete of STO-4.12: the delete of an absent name succeeds.
    async fn delete_object(&self, name: &ObjectName) -> Result<(), Failure> {
        let request = UnsignedRequest::new(
            Method::Delete,
            self.location.object_target(name),
            SMALL_ANSWER_BYTES,
        );
        match self
            .send_with_retries(OutboundCall::StorageDelete, &request)
            .await?
        {
            Ok(answer) if is_success(answer.status()) || answer.status() == NOT_FOUND => Ok(()),
            _ => Err(unavailable()),
        }
    }

    /// The list of STO-4.8 and STO-4.18, page by page to the end. A token given again in the
    /// same list is `CYX_STO_UNAVAILABLE`.
    async fn list_objects(&self, prefix: &str) -> Result<Vec<ObjectName>, Failure> {
        let asked_key = self.location.key_of(prefix);
        let base_key = self.location.key_of("");
        let mut names = Vec::new();
        let mut token: Option<String> = None;
        let mut tokens_given = BTreeSet::new();
        loop {
            let mut request = UnsignedRequest::new(
                Method::Get,
                self.location.bucket_target(),
                LIST_ANSWER_BYTES,
            );
            request.query = vec![
                ("list-type".to_owned(), "2".to_owned()),
                ("prefix".to_owned(), asked_key.clone()),
            ];
            if let Some(token) = token.take() {
                request.query.push(("continuation-token".to_owned(), token));
            }
            let page = match self
                .send_with_retries(OutboundCall::StorageList, &request)
                .await?
            {
                Ok(answer) if is_success(answer.status()) => read_list_page(answer.body())?,
                _ => return Err(unavailable()),
            };
            names.extend(page.keys.iter().filter_map(|key| {
                let rest = key.strip_prefix(&base_key)?;
                key.starts_with(&asked_key)
                    .then(|| ObjectName::new(rest).ok())?
            }));
            match page.next_token {
                Some(next) if tokens_given.insert(next.clone()) => token = Some(next),
                Some(_) => return Err(unavailable()),
                None => break,
            }
        }
        names.sort();
        Ok(names)
    }
}

impl ObjectStore for S3Store {
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        Box::pin(self.create_object(name, body))
    }

    fn read<'a>(
        &'a self,
        name: &'a ObjectName,
        maximum_bytes: u64,
    ) -> StoreFuture<'a, ReadOutcome> {
        Box::pin(self.read_object(name, maximum_bytes))
    }

    fn list<'a>(&'a self, prefix: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
        Box::pin(self.list_objects(prefix))
    }

    fn delete<'a>(&'a self, name: &'a ObjectName) -> StoreFuture<'a, ()> {
        Box::pin(self.delete_object(name))
    }
    fn telemetry(&self) -> Option<&StoreTelemetry> {
        Some(&self.telemetry)
    }
}

/// The operation `call` is a request of; none for a call to another neighbor.
const fn operation_of(call: OutboundCall) -> Option<StorageOperation> {
    match call {
        OutboundCall::StorageRead => Some(StorageOperation::Read),
        OutboundCall::StorageCreate => Some(StorageOperation::Create),
        OutboundCall::StorageList => Some(StorageOperation::List),
        OutboundCall::StorageDelete => Some(StorageOperation::Delete),
        _ => None,
    }
}

/// The outcome `reply` is counted with: "exists" and "absent" are clear answers of the store, an
/// answer over its limit is damage (STO-4.12), and anything else is no answer.
fn outcome_of(reply: &Reply) -> Outcome {
    match reply {
        Ok(answer)
            if is_success(answer.status())
                || matches!(answer.status(), NOT_FOUND | PRECONDITION_FAILED) =>
        {
            Outcome::Ok
        }
        Err(OutboundFailure::AnswerTooLarge) => Outcome::Error(corrupt().class()),
        _ => Outcome::Error(ErrorClass::Unavailable),
    }
}

/// Whether `reply` is retried: a failure other than a too large answer, a 5xx or a 429.
fn is_retried(reply: &Reply) -> bool {
    match reply {
        Ok(answer) => is_server_error(answer.status()) || answer.status() == TOO_MANY_REQUESTS,
        Err(failure) => *failure != OutboundFailure::AnswerTooLarge,
    }
}

/// Whether `status` is `2xx`.
fn is_success(status: u16) -> bool {
    (200..300).contains(&status)
}

/// Whether `status` is `5xx`.
fn is_server_error(status: u16) -> bool {
    (500..600).contains(&status)
}
