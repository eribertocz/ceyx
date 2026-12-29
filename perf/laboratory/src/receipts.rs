//! The receipts: signed by a test key as Accipiter signs them (Accipiter RCP-2, RCP-4), and the
//! keys that verify them, which can be turned while the laboratory runs.

use std::collections::BTreeMap;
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

/// The keys of the receipts, the first one first, each with the instant it signs from.
pub(crate) struct ReceiptKeys {
    /// The keys.
    keys: Vec<(Key, String)>,
    /// A key that is never published, for a wrong signature.
    stranger: Key,
}

/// The key at `place`.
fn key_at(place: usize) -> Option<Key> {
    Key::of(&format!("ceyx laboratory receipt key {place}"))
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
    /// The meaning of the columns.
    pub(crate) columns: &'a Value,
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
        let mut receipt = self.receipt(self.pinned);
        receipt.extend(laboratory.case().receipt_members.clone());
        keys.sign(&Value::Object(receipt), is_wrong)
            .ok_or_else(|| Problem::of("ACC_RCP_SIGNING_UNAVAILABLE"))
    }

    /// The members of the receipt of a request that `pinned` the model and the publication.
    fn receipt(&self, pinned: &Current) -> Map<String, Value> {
        let receipt = json!({
            "contract": "accipiter.receipt",
            "contract_version": "1.0.0",
            "receipt_id": self.call.request_id,
            "session_id": self.session.map(|session| session.id.as_str()),
            "computed_at": instant::with_microseconds(self.computed_at),
            "delivered_at": instant::with_microseconds(instant::now()),
            "cache": self.is_cached,
            "model": pinned.model,
            "manifest_id": pinned.manifest_id,
            "data_versions_hash": format!("sha256:{}", "ab".repeat(32)),
            "reference_time": self.reference_time,
            "time_zone": self.time_zone,
            "confidence": "verifiable",
            "notices": [],
            "freshness": {"published_at": PUBLISHED_AT, "data_as_of": DATA_AS_OF},
            "repeatable_until": "2027-12-05T06:00:00Z",
            "columns": self.columns,
            "permissions_notice": "This result reflects your access permissions.",
            "result": {
                "rows": self.rows,
                "fingerprint": self.fingerprint,
                "page_fingerprint": null,
            },
            "engine": {"dialect": "duckdb", "version": "2.0.0"},
            "audit_link": {
                "chain_id": "c-01",
                "seq": 1,
                "hash": format!("sha256:{}", "cd".repeat(32)),
            },
        });
        match receipt {
            Value::Object(members) => members,
            _ => Map::new(),
        }
    }
}

impl ReceiptKeys {
    /// The first key alone; nothing when the library refuses.
    pub(crate) fn new() -> Option<Self> {
        Some(Self {
            keys: vec![(key_at(0)?, FIRST_KEY_FROM.to_owned())],
            stranger: Key::of("ceyx laboratory key that nobody publishes")?,
        })
    }

    /// Publishes every key until the one at `place`, each from now on when it is new.
    pub(crate) fn publish_until(&mut self, place: usize) {
        for next in self.keys.len()..=place {
            let from = instant::with_microseconds(instant::now());
            self.keys.extend(key_at(next).map(|key| (key, from)));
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
    pub(crate) fn sign(&self, receipt: &Value, is_wrong: bool) -> Option<String> {
        let (key, _) = self.keys.last()?;
        let signer = if is_wrong { &self.stranger } else { key };
        Some(signer.sign_as(&key.identifier, RECEIPT_TYPE, receipt))
    }

    /// The published keys, the newest first, with those `revoked` from an instant.
    pub(crate) fn document(&self, revoked: &BTreeMap<usize, String>) -> Value {
        let keys = self
            .keys
            .iter()
            .enumerate()
            .rev()
            .map(|(place, (key, from))| {
                let mut entry = key.public();
                entry["accipiter_signs_from"] = json!(from);
                if let Some((_, until)) = self.keys.get(place + 1) {
                    entry["accipiter_signs_until"] = json!(until);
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
