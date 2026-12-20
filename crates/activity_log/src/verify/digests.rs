//! The digests of a range of days: one per day, one chain by `previous`, each signature
//! verified (STO-8.4, STO-8.6, CON-15.12).

use std::collections::BTreeMap;

use ceyx_contracts::document::{Node, canonical_bytes};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{ActivityRecordDocument, write_activity_record};
use ceyx_crypto::{JsonWebKeySet, SignatureAlgorithm, SignedContent, verify_compact_jws};
use ceyx_storage::store::ObjectStore;

use super::findings::{Finding, FindingKind};
use crate::chain::records::Day;
use crate::day::{day_of_digest, read_digests};

/// The algorithms of the signing keys (SGN-11.1).
const SIGNING_ALGORITHMS: [SignatureAlgorithm; 2] =
    [SignatureAlgorithm::EdDsa, SignatureAlgorithm::Es256];

/// The digests of a range, and what is wrong with them.
pub(super) struct RangeDigests {
    /// Each day of the range that has its digest, with it, in order.
    pub(super) days: Vec<(Day, ActivityRecordDocument)>,
    /// The findings of the digests.
    pub(super) findings: Vec<Finding>,
}

/// The digests of the days `from` to `to` against `keys`.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when a step of the digests is damaged; the failure of the store.
pub(super) async fn read_range(
    store: &dyn ObjectStore,
    keys: &JsonWebKeySet,
    from: &Day,
    to: &Day,
) -> Result<RangeDigests, Failure> {
    let mut by_day: BTreeMap<Day, ActivityRecordDocument> = BTreeMap::new();
    let mut broken: Vec<Day> = Vec::new();
    let mut checksum_before = None;
    for (step, record) in read_digests(store).await? {
        let Some(day) = day_of_digest(&record) else {
            checksum_before = Some(step.document().checksum.clone());
            continue;
        };
        if record.previous != checksum_before {
            broken.push(day.clone());
        }
        checksum_before = Some(step.document().checksum.clone());
        by_day.entry(day).or_insert(record);
    }
    let mut days = Vec::new();
    let mut findings = Vec::new();
    let mut day = Some(from.clone());
    while let Some(current) = day.filter(|current| current <= to) {
        match by_day.remove(&current) {
            None => findings.push(Finding::new(
                current.as_str(),
                None,
                FindingKind::MissingDay,
            )),
            Some(record) => {
                if broken.contains(&current) {
                    findings.push(Finding::new(
                        current.as_str(),
                        None,
                        FindingKind::MissingDay,
                    ));
                }
                if !signature_verifies(&record, keys) {
                    findings.push(Finding::new(
                        current.as_str(),
                        None,
                        FindingKind::SignatureInvalid,
                    ));
                }
                days.push((current.clone(), record));
            }
        }
        day = current.next();
    }
    Ok(RangeDigests { days, findings })
}

/// Whether the signature of `record` verifies (CON-15.12): a key of `keys` with its `kid`
/// verifies it, its `typ` is `ceyx-day-digest+jws`, and its payload is the record without
/// `signature`.
fn signature_verifies(record: &ActivityRecordDocument, keys: &JsonWebKeySet) -> bool {
    let Some(signature) = record.signature.as_deref() else {
        return false;
    };
    let Ok(verified) = verify_compact_jws(signature, &SIGNING_ALGORITHMS, keys) else {
        return false;
    };
    let typ = match verified.header() {
        Node::Object(members) => members
            .iter()
            .find(|(name, _)| name == "typ")
            .map(|(_, value)| value),
        _ => None,
    };
    let typed = typ
        == Some(&Node::Text(
            SignedContent::DayDigest.media_type().to_owned(),
        ));
    let mut unsigned = record.clone();
    unsigned.signature = None;
    typed && verified.payload() == canonical_bytes(&write_activity_record(&unsigned)).as_slice()
}
