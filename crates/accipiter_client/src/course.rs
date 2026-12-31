//! The course of one call: its requests, their failures and the retries of PRF-5.

use std::time::Duration;

use ceyx_clock_and_randomness::MonotonicInstant;
use ceyx_contracts::error::{ErrorCode, Failure, RetryAfterErrorCode};
use ceyx_http_client::{OpenAnswer, OutboundCall, OutboundFailure};

use crate::ask::Ask;
use crate::client::AccipiterClient;
use crate::document::MOST_BYTES;
use crate::failure::CallFailure;
use crate::outcome::{CallReport, Called, Retries};
use crate::problem::{UNSTATED_WAIT, read_problem, wait_before_retry};
use crate::retry_budget::pause;

/// The most retries of a call (PRF-5.1).
const MOST_RETRIES: u32 = 2;

/// The time the retries of a call must fit in, from its first failure (PRF-5.1).
const RETRY_TIME: Duration = Duration::from_secs(15);

/// A call while it lasts.
pub(crate) struct Course<'client> {
    /// The client that makes it.
    client: &'client AccipiterClient,
    /// When it started.
    start: MonotonicInstant,
    /// When a request of it first failed.
    first_failure: Option<MonotonicInstant>,
    /// Its retries.
    retries: Retries,
}

impl<'client> Course<'client> {
    /// A call that `client` starts now.
    pub(crate) fn new(client: &'client AccipiterClient) -> Self {
        Self {
            client,
            start: client.clock.monotonic(),
            first_failure: None,
            retries: Retries::default(),
        }
    }

    /// What came of the call, `outcome`, with what it cost.
    pub(crate) fn end<T>(self, outcome: Result<T, CallFailure>) -> Called<T> {
        let now = self.client.clock.monotonic();
        Called {
            outcome,
            report: CallReport {
                waited: now.duration_since(self.start).unwrap_or_default(),
                retries: self.retries,
            },
        }
    }

    /// Sends `ask`, and again after a failure as PRF-5.1 says, and gives the answer that has what
    /// was asked, its body still arriving.
    ///
    /// # Errors
    ///
    /// The last failure.
    pub(crate) async fn open(&mut self, ask: &Ask<'_>) -> Result<OpenAnswer, CallFailure> {
        let mut is_retry = false;
        loop {
            match self.attempt(ask, is_retry).await {
                Ok(answer) => return Ok(answer),
                Err(failure) => {
                    if !self.waits_to_retry(&failure).await {
                        return Err(failure);
                    }
                }
            }
            is_retry = true;
        }
    }

    /// Sends `ask` as [`Course::open`] does and reads the whole body of its answer.
    ///
    /// # Errors
    ///
    /// The last failure.
    pub(crate) async fn whole(&mut self, ask: &Ask<'_>) -> Result<Vec<u8>, CallFailure> {
        let answer = self.open(ask).await?;
        let body = answer.read_whole().await;
        body.map_err(|failure| ended_as(ask.call, failure))
    }

    /// Sends `ask` once, a retry already counted when it `is_retry`.
    async fn attempt(&self, ask: &Ask<'_>, is_retry: bool) -> Result<OpenAnswer, CallFailure> {
        let client = self.client;
        let request = ask.request(&client.address).map_err(CallFailure::Call)?;
        let now = client.clock.monotonic();
        client
            .brake
            .admit(ask.caller, now)
            .map_err(CallFailure::Call)?;
        if !is_retry {
            client.budget.count_request(now);
        }
        let answer = client.http.open(ask.call, request).await;
        let answer = answer.map_err(|failure| ended_as(ask.call, failure))?;
        if ask.is_answered_by(answer.status()) {
            return Ok(answer);
        }
        let header = answer.header("retry-after").map(<[u8]>::to_vec);
        let body = read_error(answer).await;
        let body = body.map_err(|failure| ended_as(ask.call, failure))?;
        let error = read_problem(&body, header.as_deref()).ok_or_else(|| unreadable(ask.call))?;
        client.brake.heard(&error, client.clock.monotonic());
        Err(CallFailure::Neighbor(Box::new(error)))
    }

    /// Whether the request that ended with `failure` is sent again, once the time to wait before it
    /// passed; the retry is then counted.
    async fn waits_to_retry(&mut self, failure: &CallFailure) -> bool {
        let CallFailure::Neighbor(error) = failure else {
            return false;
        };
        let Some(stated) = wait_before_retry(error) else {
            return false;
        };
        let now = self.client.clock.monotonic();
        let first = *self.first_failure.get_or_insert(now);
        // Without randomness there is no retry: the failure is the answer.
        let Ok(wait) = pause(stated, &*self.client.randomness) else {
            return false;
        };
        let used = now.duration_since(first).unwrap_or_default();
        if self.retries.made >= MOST_RETRIES || used.saturating_add(wait) > RETRY_TIME {
            return false;
        }
        let is_sent = match self.client.budget.reserve(now) {
            None => false,
            Some(waiting) => {
                self.client.clock.sleep(wait).await;
                waiting.take(self.client.clock.monotonic())
            }
        };
        if is_sent {
            self.retries.made += 1;
        } else {
            self.retries.refused += 1;
        }
        is_sent
    }
}

/// The body of an answer that is an error, of which no more than a small document is read.
async fn read_error(mut answer: OpenAnswer) -> Result<Vec<u8>, OutboundFailure> {
    let mut body = Vec::new();
    while let Some(bytes) = answer.next().await? {
        body.extend_from_slice(&bytes);
        if u64::try_from(body.len()).unwrap_or(u64::MAX) > MOST_BYTES {
            return Err(OutboundFailure::AnswerTooLarge);
        }
    }
    Ok(body)
}

/// What a request sent as `call` that ended with `failure` becomes (PRF-4.1, "Ends as").
pub(crate) fn ended_as(call: OutboundCall, failure: OutboundFailure) -> CallFailure {
    match (call, failure) {
        (OutboundCall::AccipiterResult(_), OutboundFailure::TimedOut) => {
            CallFailure::Call(Failure::new(ErrorCode::ADM_CALL_TIMEOUT))
        }
        _ => unreadable(call),
    }
}

/// The failure of a request sent as `call` whose answer never came, or is no answer of Accipiter.
pub(crate) fn unreadable(call: OutboundCall) -> CallFailure {
    let code = match call {
        OutboundCall::AccipiterReceiptKeys => RetryAfterErrorCode::RCT_KEYS_UNAVAILABLE,
        _ => RetryAfterErrorCode::ADM_NEIGHBOR_UNAVAILABLE,
    };
    CallFailure::Call(Failure::retry_after(code, UNSTATED_WAIT))
}
