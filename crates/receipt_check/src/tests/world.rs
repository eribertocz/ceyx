//! A test implementation of what is outside: Accipiter's keys and receipts, and a clock.

use std::num::NonZeroUsize;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use ceyx_accipiter_client::{
    CallFailure, CompactReceipt, JsonResult, RequestIdentifier, SessionIdentifier,
};
use ceyx_clock_and_randomness::{Clock, ManualClock, WallTime};
use ceyx_contracts::document::{AccipiterValue, Node, SafeInteger, canonical_bytes};
use ceyx_crypto::{SignedContent, SigningKey, sign_compact_jws};

use super::vectors::{Vector, vector};
use crate::document::read;
use crate::{
    CheckReceipts, ExpectedReceipt, FingerprintWorkers, KeysFuture, KeysUnavailable,
    ReceiptByIdentifier, ReceiptChecker, ReceiptFuture, ReceiptKeyring, ReceiptKeys,
    ReceiptRefusal, ResultPart, VerifiedReceipt,
};

/// The example of a receipt that Accipiter publishes (`contracts/receipt.md`).
pub(super) const EXAMPLE: &str = include_str!("accipiter/receipt-example.json");

/// The identifier of the request and of the session of the example.
pub(super) const REQUEST: &str = "0193a1b2-7c3d-7e4f-8a5b-6c7d8e9f0a1b";
pub(super) const SESSION: &str = "0193a1b0-1111-7222-8333-444455556666";

/// The instant from which the first key signs, before the `delivered_at` of the example,
/// 2026-11-28T12:07:41.002000Z.
pub(super) const FROM: &str = "2026-11-28T12:00:03.120000Z";

/// The published test keys of RFC 8032, section 7.1: tests 1 and 2. The first one signed the
/// receipt Accipiter publishes.
const SEEDS: [&str; 2] = [
    "9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60",
    "4ccd089b28ff96da9db6c346ec114e0f5b8a319f35aba624da8cf6ed4fb8a6fb",
];

/// The published test key at `place`.
pub(super) fn key(place: usize) -> SigningKey {
    // The PKCS #8 document of an Ed25519 key before its seed (RFC 8410, section 7).
    let document = format!("302e020100300506032b657004220420{}", SEEDS[place]);
    let bytes: Vec<u8> = (0..document.len())
        .step_by(2)
        .map(|digit| u8::from_str_radix(&document[digit..digit + 2], 16).unwrap())
        .collect();
    SigningKey::from_pkcs8(&bytes).unwrap()
}

pub(super) fn text(value: &str) -> Node {
    Node::Text(value.to_owned())
}

/// The member `name` of a key, an instant.
pub(super) type KeyInstant<'a> = (&'a str, &'a str);

/// The document of the keys, each with its instants.
pub(super) fn key_document(keys: &[(usize, &[KeyInstant])]) -> Vec<u8> {
    let entries = keys.iter().map(|(place, instants)| {
        let Node::Object(mut members) = key(*place).public_json_web_key() else {
            panic!("a key is an object");
        };
        let instants = instants.iter();
        members.extend(instants.map(|(name, instant)| ((*name).to_owned(), text(instant))));
        Node::Object(members)
    });
    let keys = ("keys".to_owned(), Node::List(entries.collect()));
    canonical_bytes(&Node::Object(vec![keys]))
}

/// The example with each member of `changes`, named by its path, in the place of its own.
pub(super) fn receipt(changes: &[(&str, Node)]) -> Vec<u8> {
    let mut root = read(EXAMPLE.as_bytes()).unwrap();
    for (path, value) in changes {
        let mut place = &mut root;
        for name in path.split('.') {
            let Node::Object(members) = place else {
                panic!("{path} is in an object");
            };
            let member = members.iter_mut().find(|(member, _)| member == name);
            place = &mut member.unwrap().1;
        }
        *place = value.clone();
    }
    canonical_bytes(&root)
}

/// The receipt `payload` signed by the key at `place`.
pub(super) fn signed(place: usize, payload: &[u8]) -> CompactReceipt {
    let jws = sign_compact_jws(&key(place), SignedContent::AccipiterReceipt, payload);
    CompactReceipt(jws.unwrap())
}

/// The members of a receipt that sign the result of `rows` rows and `fingerprint`.
pub(super) fn signs(rows: usize, fingerprint: &str) -> Vec<(&'static str, Node)> {
    let rows = SafeInteger::new(i64::try_from(rows).unwrap()).unwrap();
    vec![
        ("result.rows", Node::Integer(rows)),
        ("result.fingerprint", text(fingerprint)),
    ]
}

/// The receipt of `vector`, with `changes`, signed by the first key.
pub(super) fn receipt_of(vector: &Vector, changes: &[(&'static str, Node)]) -> CompactReceipt {
    let mut members = signs(vector.rows.len(), &vector.fingerprint);
    members.extend_from_slice(changes);
    signed(0, &receipt(&members))
}

/// The answer in `json` that brings `vector` with `receipt`.
pub(super) fn json(vector: Vector, receipt: CompactReceipt) -> Arc<JsonResult> {
    Arc::new(JsonResult {
        request_id: RequestIdentifier(REQUEST.to_owned()),
        receipt,
        columns: vector.columns,
        rows: vector.rows,
    })
}

/// What the receipt of the example must say.
pub(super) fn expected() -> ExpectedReceipt {
    ExpectedReceipt {
        request_id: RequestIdentifier(REQUEST.to_owned()),
        session: SessionIdentifier(SESSION.to_owned()),
        part: ResultPart::Whole,
    }
}

/// The keys as Accipiter publishes them, in the hands of the test.
pub(super) struct Published {
    /// The answer of the next reads; `None` for one that never comes.
    answer: Mutex<Option<Result<Vec<u8>, KeysUnavailable>>>,
    /// The reads.
    reads: AtomicUsize,
}

impl Published {
    pub(super) fn answers(&self, answer: Option<Result<Vec<u8>, KeysUnavailable>>) {
        *self.answer.lock().unwrap() = answer;
    }

    pub(super) fn reads(&self) -> usize {
        self.reads.load(Ordering::SeqCst)
    }
}

impl ReceiptKeys for Published {
    fn fetch(&self) -> KeysFuture<'_> {
        self.reads.fetch_add(1, Ordering::SeqCst);
        let answer = self.answer.lock().unwrap().clone();
        Box::pin(async move {
            // The others come while this one reads.
            tokio::task::yield_now().await;
            match answer {
                Some(answer) => answer,
                None => std::future::pending().await,
            }
        })
    }
}

/// A check, and what is outside it.
pub(super) struct World {
    pub(super) clock: Arc<ManualClock>,
    pub(super) published: Arc<Published>,
    pub(super) checker: ReceiptChecker,
}

impl World {
    /// A world where Accipiter publishes `keys`.
    pub(super) fn with(keys: Vec<u8>) -> Self {
        let clock = Arc::new(ManualClock::new(WallTime::from_unix_nanoseconds(0)));
        let published = Arc::new(Published {
            answer: Mutex::new(Some(Ok(keys))),
            reads: AtomicUsize::new(0),
        });
        let port: Arc<dyn ReceiptKeys> = published.clone();
        let time: Arc<dyn Clock> = clock.clone();
        let workers = FingerprintWorkers::new(NonZeroUsize::new(2).unwrap());
        let checker = ReceiptChecker::new(Arc::new(ReceiptKeyring::new(port, time)), workers);
        Self {
            clock,
            published,
            checker,
        }
    }

    /// A world where Accipiter publishes the first key.
    pub(super) fn new() -> Self {
        Self::with(key_document(&[(0, &[("accipiter_signs_from", FROM)])]))
    }

    /// The verdict of the vector `one-row` with `receipt`.
    pub(super) async fn check(
        &self,
        receipt: CompactReceipt,
    ) -> Result<VerifiedReceipt, ReceiptRefusal> {
        self.check_result(vector("one-row"), receipt).await
    }

    /// The verdict of `vector` with `receipt`.
    pub(super) async fn check_result(
        &self,
        vector: Vector,
        receipt: CompactReceipt,
    ) -> Result<VerifiedReceipt, ReceiptRefusal> {
        self.checker
            .check_json(json(vector, receipt), expected())
            .await
    }

    /// The verdict of `stream`, pushed in pieces of `piece` bytes, whose receipt `receipts` has.
    pub(super) async fn check_stream(
        &self,
        stream: &[u8],
        piece: usize,
        receipts: &Receipts,
    ) -> Result<VerifiedReceipt, ReceiptRefusal> {
        let mut check = self.checker.check_stream(expected());
        for bytes in stream.chunks(piece) {
            check.push(bytes).await?;
        }
        check.finish(receipts).await
    }
}

/// The receipts Accipiter keeps, in the hands of the test, with the identifiers it was asked.
pub(super) struct Receipts {
    answer: Result<Option<CompactReceipt>, CallFailure>,
    asked: Mutex<Vec<RequestIdentifier>>,
}

impl Receipts {
    pub(super) fn answering(answer: Result<Option<CompactReceipt>, CallFailure>) -> Self {
        Self {
            answer,
            asked: Mutex::default(),
        }
    }

    pub(super) fn asked(&self) -> Vec<RequestIdentifier> {
        self.asked.lock().unwrap().clone()
    }
}

impl ReceiptByIdentifier for Receipts {
    fn receipt<'a>(&'a self, request: &'a RequestIdentifier) -> ReceiptFuture<'a> {
        self.asked.lock().unwrap().push(request.clone());
        let answer = self.answer.clone();
        Box::pin(async move { answer })
    }
}

/// The value of a text of a result.
pub(super) fn cell(value: &str) -> AccipiterValue {
    AccipiterValue::Text(value.to_owned())
}
