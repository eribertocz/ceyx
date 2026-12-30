//! The check of a result as Ceyx does it while it passes (PRF-1.6, RCT-2.6): the stream of a fixture
//! with a receipt that signs the fingerprint the fixtures computed on their own.

use std::error::Error;
use std::sync::Arc;
use std::time::{Duration, Instant};

use ceyx_accipiter_client::{CompactReceipt, RequestIdentifier, SessionIdentifier};
use ceyx_clock_and_randomness::SystemClock;
use ceyx_contracts::document::canonical_bytes;
use ceyx_crypto::{SignedContent, SigningKey, public_key_set, sign_compact_jws};
use ceyx_perf_fixtures::{Built, Question};
use ceyx_receipt_check::{
    CheckReceipts, ExpectedReceipt, FingerprintWorkers, KeysFuture, ReceiptByIdentifier,
    ReceiptChecker, ReceiptFuture, ReceiptKeyring, ReceiptKeys, ReceiptRefusal, ResultPart,
};
use serde_json::{Value, json};

/// The bytes of a piece of the stream, as a connection gives them.
const PIECE_BYTES: usize = 64 * 1_024;

/// The key that signs, a test key everybody can read: the PKCS #8 document of the one of RFC 8037,
/// appendix A.1.
const KEY: &[u8] = b"\x30\x2e\x02\x01\x00\x30\x05\x06\x03\x2b\x65\x70\x04\x22\x04\x20\
    \x9d\x61\xb1\x9d\xef\xfd\x5a\x60\xba\x84\x4a\xf4\x92\xec\x2c\xc4\
    \x44\x49\xc5\x69\x7b\x32\x69\x19\x70\x3b\xac\x03\x1c\xae\x7f\x60";

/// The request and its session.
const REQUEST: &str = "0193a1b2-7c3d-7e4f-8a5b-6c7d8e9f0a1b";
const SESSION: &str = "0193a1b0-1111-7222-8333-444455556666";

/// A result ready to be checked, with its receipt.
pub(crate) struct SignedResult {
    /// Its Arrow stream.
    stream: Vec<u8>,
    /// Its rows.
    rows: usize,
    /// The workers of the check.
    workers: usize,
    /// The check.
    checker: ReceiptChecker,
    /// Its receipt.
    receipts: OneReceipt,
}

/// The document of the published key.
struct OneKey(Vec<u8>);

impl ReceiptKeys for OneKey {
    fn fetch(&self) -> KeysFuture<'_> {
        Box::pin(async { Ok(self.0.clone()) })
    }
}

/// The one receipt there is.
struct OneReceipt(CompactReceipt);

impl ReceiptByIdentifier for OneReceipt {
    fn receipt<'a>(&'a self, _: &'a RequestIdentifier) -> ReceiptFuture<'a> {
        Box::pin(async { Ok(Some(self.0.clone())) })
    }
}

impl SignedResult {
    /// The result of `question`, whose receipt signs its fingerprint.
    pub(crate) fn of(question: &Question) -> Result<Self, Box<dyn Error>> {
        Self::signed(question.built()?)
    }

    /// `built`, whose receipt signs the fingerprint it says.
    fn signed(built: Built) -> Result<Self, Box<dyn Error>> {
        let key = SigningKey::from_pkcs8(KEY).map_err(|_| "the test key is refused")?;
        let payload = receipt(&built).to_string();
        let content = SignedContent::AccipiterReceipt;
        let receipt = sign_compact_jws(&key, content, payload.as_bytes())?;
        let mut keys: Value = serde_json::from_slice(&canonical_bytes(&public_key_set(&[key])))?;
        keys["keys"][0]["accipiter_signs_from"] = json!("2026-01-01T00:00:00Z");
        let port = Arc::new(OneKey(keys.to_string().into_bytes()));
        let keyring = ReceiptKeyring::new(port, Arc::new(SystemClock));
        let workers = FingerprintWorkers::half_of_the_cores();
        Ok(Self {
            stream: built.arrow,
            rows: built.rows,
            workers: workers.size().get(),
            checker: ReceiptChecker::new(Arc::new(keyring), workers),
            receipts: OneReceipt(CompactReceipt(receipt)),
        })
    }

    /// What each row took of a core when the whole result took `time`: the time of every worker,
    /// by the rows (PRF-1.6).
    pub(crate) fn of_a_row_and_core(&self, time: Duration) -> Duration {
        let (rows, workers) = (self.rows.max(1), self.workers);
        Duration::from_secs_f64(time.as_secs_f64() * count(workers) / count(rows))
    }

    /// The time from the first bytes of the stream to its verdict, which must be that it is
    /// verified.
    pub(crate) async fn checked(&self) -> Result<Duration, Box<dyn Error>> {
        let start = Instant::now();
        let mut check = self.checker.check_stream(ExpectedReceipt {
            request_id: RequestIdentifier(REQUEST.to_owned()),
            session: SessionIdentifier(SESSION.to_owned()),
            part: ResultPart::Whole,
        });
        for piece in self.stream.chunks(PIECE_BYTES) {
            check
                .push(piece)
                .await
                .map_err(|refusal| refused(&refusal))?;
        }
        check
            .finish(&self.receipts)
            .await
            .map_err(|refusal| refused(&refusal))?;
        Ok(start.elapsed())
    }
}

/// A count of a measurement.
#[expect(
    clippy::cast_precision_loss,
    reason = "no result has as many rows as a binary64 value counts exactly"
)]
const fn count(value: usize) -> f64 {
    value as f64
}

/// The result was refused, for this reason.
fn refused(refusal: &ReceiptRefusal) -> String {
    format!("the result was refused: {refusal:?}")
}

/// The receipt of `built`, with the members the check reads.
fn receipt(built: &Built) -> Value {
    json!({
        "contract": "accipiter.receipt",
        "contract_version": "1.0.0",
        "receipt_id": REQUEST,
        "session_id": SESSION,
        "delivered_at": "2026-11-28T12:07:41.002000Z",
        "cache": false,
        "confidence": "verifiable",
        "notices": [],
        "freshness": {"published_at": "2026-11-28T06:00:00Z", "data_as_of": null},
        "result": {
            "rows": built.rows,
            "fingerprint": built.fingerprint,
            "page_fingerprint": null,
        },
    })
}

#[cfg(test)]
mod tests {
    use ceyx_perf_fixtures::Fixture;

    use super::*;

    #[tokio::test]
    async fn rct_2_3_the_results_of_the_dashboards_are_those_their_receipts_sign() {
        // Two implementations of the fingerprint that share no code agree on each one.
        for fixture in [Fixture::DashboardA, Fixture::DashboardB] {
            for question in fixture.questions() {
                let result = SignedResult::of(&question).unwrap();
                let checked = result.checked().await;
                assert!(checked.is_ok(), "{}: {checked:?}", question.name);
            }
        }
    }

    #[test]
    fn prf_1_6_the_cost_of_a_row_and_core_counts_every_worker() {
        let question = &Fixture::DashboardA.questions()[0];
        let mut result = SignedResult::of(question).unwrap();
        (result.rows, result.workers) = (1_000_000, 2);
        let cost = result.of_a_row_and_core(Duration::from_secs(30));
        assert_eq!(cost, Duration::from_micros(60));
    }

    #[tokio::test]
    async fn rct_2_3_a_result_with_one_value_changed_is_refused() {
        for question in Fixture::DashboardA.questions() {
            let signed = question.built().unwrap().fingerprint;
            let changed = question.built_with_a_changed_value(&signed).unwrap();
            let checked = SignedResult::signed(changed).unwrap().checked().await;
            assert!(checked.is_err(), "{}", question.name);
        }
    }
}
