//! The receipts: signed by a test key as Accipiter signs them (Accipiter RCP-2, RCP-4), and the
//! keys that verify them, which can be turned while the laboratory runs.

use std::collections::BTreeMap;
use std::fmt::Write;
use std::time::Duration;

use serde_json::{Map, Value, json};

use crate::door::Call;
use crate::instant;
use crate::laboratory::Laboratory;
use crate::problem::Problem;
use crate::sessions::{Current, Session};
use crate::signing::Key;

/// The type of a receipt.
const RECEIPT_TYPE: &str = "accipiter-receipt+jws";

/// The instant from which the first key signs.
const FIRST_KEY_FROM: &str = "2026-01-01T00:00:00.000000Z";

/// The instant of the publication the laboratory has.
pub(crate) const PUBLISHED_AT: &str = "2026-11-28T06:00:00Z";

/// The instant its data are of.
pub(crate) const DATA_AS_OF: &str = "2026-11-28T05:40:00Z";

/// The bytes a receipt has beside its columns, with room to spare.
const LONGEST_OF_THE_REST: usize = 1_536;

/// The hash of the link of the audit, the same of every receipt.
const AUDIT_HASH: &str = concat!(
    "sha256:",
    "cdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcd",
    "cdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcd"
);

/// The hash of the versions of the data, the same of every receipt.
const DATA_VERSIONS_HASH: &str = concat!(
    "sha256:",
    "abababababababababababababababab",
    "abababababababababababababababab"
);

/// A published key of the receipts.
struct PublishedKey {
    /// The key.
    key: Key,
    /// The header of what it signs.
    header: String,
    /// The instant it signs from.
    from: String,
}

/// The keys of the receipts, the first one first.
pub(crate) struct ReceiptKeys {
    /// The keys.
    keys: Vec<PublishedKey>,
    /// A key that is never published, for a wrong signature.
    stranger: Key,
}

/// The key at `place`, which signs `from` that instant.
fn key_at(place: usize, from: String) -> Option<PublishedKey> {
    let key = Key::of(&format!("ceyx laboratory receipt key {place}"))?;
    Some(PublishedKey {
        header: key.header(RECEIPT_TYPE),
        key,
        from,
    })
}

/// What makes a receipt the one of a request.
pub(crate) struct Delivery<'a> {
    /// The request.
    pub(crate) call: &'a Call,
    /// Its session, if it is in one.
    pub(crate) session: Option<&'a Session>,
    /// When the result was computed.
    pub(crate) computed_at: Duration,
    /// Whether the result was asked before.
    pub(crate) is_cached: bool,
    /// The model and the publication.
    pub(crate) pinned: &'a Current,
    /// Its time zone.
    pub(crate) time_zone: &'a str,
    /// The "now" of the request.
    pub(crate) reference_time: &'a str,
    /// The meaning of the columns, a document in its canonical form.
    pub(crate) columns: &'a str,
    /// The rows of the result.
    pub(crate) rows: usize,
    /// Its fingerprint.
    pub(crate) fingerprint: &'a str,
}

impl Delivery<'_> {
    /// The signed receipt, with the members the case adds; with a signature that is not of its
    /// key when it `is_wrong`.
    ///
    /// # Errors
    ///
    /// `ACC_RCP_SIGNING_UNAVAILABLE` when there is no key, as Accipiter.
    pub(crate) fn signed(
        &self,
        laboratory: &Laboratory,
        is_wrong: bool,
    ) -> Result<String, Problem> {
        // The instant of the delivery is taken while the key in force cannot change, so it is
        // always inside the time in which that key signs (Accipiter RCP-4.3).
        let keys = laboratory.keys();
        let receipt = self.receipt();
        let added = laboratory.case().receipt_members.clone();
        let receipt = if added.is_empty() {
            Some(receipt)
        } else {
            with_members(&receipt, added)
        };
        receipt
            .and_then(|receipt| keys.sign(receipt.as_bytes(), is_wrong))
            .ok_or_else(|| Problem::of("ACC_RCP_SIGNING_UNAVAILABLE"))
    }

    /// The receipt, in its canonical form (RFC 8785): its members are written here in their order, since
    /// a tree of them costs more than the rest of an answer but its signature (PRF-2.12).
    fn receipt(&self) -> String {
        let session = self.session.map(|session| session.id.as_str());
        let mut receipt = String::with_capacity(self.columns.len() + LONGEST_OF_THE_REST);
        // A text takes everything that is written in it.
        let _ = write!(
            receipt,
            "{{\"audit_link\":{{\"chain_id\":\"c-01\",\"hash\":\"{AUDIT_HASH}\",\"seq\":1}},\
             \"cache\":{},\"columns\":{},\"computed_at\":\"{}\",\"confidence\":\"verifiable\",\
             \"contract\":\"accipiter.receipt\",\"contract_version\":\"1.0.0\",\
             \"data_versions_hash\":\"{DATA_VERSIONS_HASH}\",\"delivered_at\":\"{}\",\
             \"engine\":{{\"dialect\":\"duckdb\",\"version\":\"2.0.0\"}},\
             \"freshness\":{{\"data_as_of\":\"{DATA_AS_OF}\",\"published_at\":\"{PUBLISHED_AT}\"}},\
             \"manifest_id\":{},\"model\":{},\"notices\":[],\
             \"permissions_notice\":\"This result reflects your access permissions.\",\
             \"receipt_id\":{},\"reference_time\":{},\"repeatable_until\":\"2027-12-05T06:00:00Z\",\
             \"result\":{{\"fingerprint\":{},\"page_fingerprint\":null,\"rows\":{}}},\
             \"session_id\":{},\"time_zone\":{}}}",
            self.is_cached,
            self.columns,
            instant::with_microseconds(self.computed_at),
            instant::with_microseconds(instant::now()),
            written(&self.pinned.manifest_id),
            written(&self.pinned.model),
            written(&self.call.request_id),
            written(self.reference_time),
            written(self.fingerprint),
            self.rows,
            session.map_or_else(|| "null".to_owned(), written),
            written(self.time_zone),
        );
        receipt
    }
}

/// `text` as a string of JSON.
fn written(text: &str) -> String {
    let is_plain = |byte: u8| (b' '..0x7F).contains(&byte) && byte != b'"' && byte != b'\\';
    if text.bytes().all(is_plain) {
        format!("\"{text}\"")
    } else {
        json!(text).to_string()
    }
}

/// `receipt` with the members `added`, each in the place of its own when it has it; nothing when it is
/// no object.
fn with_members(receipt: &str, added: Map<String, Value>) -> Option<String> {
    let mut members: Map<String, Value> = serde_json::from_str(receipt).ok()?;
    members.extend(added);
    Some(Value::Object(members).to_string())
}

impl ReceiptKeys {
    /// The first key alone; nothing when the library refuses.
    pub(crate) fn new() -> Option<Self> {
        Some(Self {
            keys: vec![key_at(0, FIRST_KEY_FROM.to_owned())?],
            stranger: Key::of("ceyx laboratory key that nobody publishes")?,
        })
    }

    /// Publishes every key until the one at `place`, each from now on when it is new.
    pub(crate) fn publish_until(&mut self, place: usize) {
        for next in self.keys.len()..=place {
            let from = instant::with_microseconds(instant::now());
            self.keys.extend(key_at(next, from));
        }
    }

    /// How many keys are published.
    pub(crate) const fn count(&self) -> usize {
        self.keys.len()
    }

    /// Leaves the first key alone, as at the start.
    pub(crate) fn start_again(&mut self) {
        self.keys.truncate(1);
    }

    /// The JWS of `receipt` by the key in force, the newest one; with a signature that is not of
    /// the key when it `is_wrong`.
    pub(crate) fn sign(&self, receipt: &[u8], is_wrong: bool) -> Option<String> {
        let last = self.keys.last()?;
        let signer = if is_wrong { &self.stranger } else { &last.key };
        Some(signer.sign_with(&last.header, receipt))
    }

    /// The published keys, the newest first, with those `revoked` from an instant.
    pub(crate) fn document(&self, revoked: &BTreeMap<usize, String>) -> Value {
        let keys = self
            .keys
            .iter()
            .enumerate()
            .rev()
            .map(|(place, published)| {
                let mut entry = published.key.public();
                entry["accipiter_signs_from"] = json!(published.from);
                if let Some(next) = self.keys.get(place + 1) {
                    entry["accipiter_signs_until"] = json!(next.from);
                }
                if let Some(revoked) = revoked.get(&place) {
                    entry["accipiter_revoked_from"] = json!(revoked);
                }
                entry
            });
        let mut document = Map::new();
        document.insert("keys".to_owned(), keys.collect());
        Value::Object(document)
    }
}
