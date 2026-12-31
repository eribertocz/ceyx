//! What a receipt says (`accipiter.receipt`), read only once its signature is verified.

use ceyx_accipiter_client::{CompactReceipt, SessionIdentifier};
use ceyx_arrow::ResultColumn;
use ceyx_clock_and_randomness::WallTime;
use ceyx_contracts::document::{Node, patterns};
use ceyx_contracts::generated::{Instant, PanelResultConfidence, PanelResultNoticesItem};

use crate::check::{ExpectedReceipt, ResultPart};
use crate::document::{has_member, member, read, text};
use crate::fingerprint::{RowSum, Signs, fingerprints};
use crate::instant::{contract_instant, wall_time};
use crate::verified::VerifiedReceipt;

/// The contract of a receipt.
const CONTRACT: &str = "accipiter.receipt";

/// The members of a receipt that the check reads and the answer of a panel takes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SignedReceipt {
    /// Its identifier.
    identifier: String,
    /// Its session, none for a request without one.
    session: Option<String>,
    /// When Accipiter delivered the result.
    pub(crate) delivered_at: WallTime,
    /// The rows of the result.
    rows: u64,
    /// The fingerprint of the result.
    fingerprint: String,
    /// The fingerprint of the page, when the result is one.
    page_fingerprint: Option<String>,
    /// The moment of the data, none for live data.
    data_as_of: Option<Instant>,
    /// The confidence.
    confidence: PanelResultConfidence,
    /// The notices.
    notices: Vec<PanelResultNoticesItem>,
    /// Whether the result came from the cache.
    from_cache: bool,
}

/// The result that was found: how many rows, and the fingerprints it can have.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FoundResult {
    /// Its rows.
    rows: u64,
    /// Its fingerprints.
    fingerprints: Vec<String>,
}

impl FoundResult {
    /// The result of `columns` whose rows add up to `sum`; `None` when it can have no fingerprint.
    pub(crate) fn of(columns: &[ResultColumn], signs: Signs, sum: &RowSum) -> Option<Self> {
        Some(Self {
            rows: sum.rows(),
            fingerprints: fingerprints(columns, signs, sum)?,
        })
    }
}

impl SignedReceipt {
    /// The receipt of the document `payload`; `None` when a member it must have is missing or is not
    /// of the contract.
    pub(crate) fn read(payload: &[u8]) -> Option<Self> {
        let root = read(payload)?;
        let version = text(&root, "contract_version")?;
        if text(&root, "contract")? != CONTRACT
            || !patterns::is_contract_version_of_major_1(version)
        {
            return None;
        }
        let result = member(&root, "result")?;
        let Node::Integer(rows) = member(result, "rows")? else {
            return None;
        };
        let Node::Boolean(from_cache) = member(&root, "cache")? else {
            return None;
        };
        // Live data has no moment, and its receipt says so.
        let freshness = member(&root, "freshness")?;
        if !has_member(freshness, "data_as_of") {
            return None;
        }
        let data_as_of = optional_text(freshness, "data_as_of").ok()?;
        Some(Self {
            identifier: text(&root, "receipt_id")?.to_owned(),
            session: optional_text(&root, "session_id").ok()?.map(str::to_owned),
            delivered_at: wall_time(text(&root, "delivered_at")?)?,
            rows: u64::try_from(rows.get()).ok()?,
            fingerprint: text(result, "fingerprint")?.to_owned(),
            page_fingerprint: optional_text(result, "page_fingerprint")
                .ok()?
                .map(str::to_owned),
            data_as_of: match data_as_of {
                Some(text) => Some(contract_instant(text)?),
                None => None,
            },
            confidence: PanelResultConfidence::from_text(text(&root, "confidence")?)?,
            notices: notices_of(member(&root, "notices")?)?,
            from_cache: *from_cache,
        })
    }

    /// The verified receipt, when this one, signed as `compact`, is the one of the request and of
    /// the session `expected` (RCT-2.4) and signs the result `found` (RCT-2.3).
    pub(crate) fn of_result(
        self,
        compact: &CompactReceipt,
        expected: &ExpectedReceipt,
        found: &FoundResult,
    ) -> Option<VerifiedReceipt> {
        let SessionIdentifier(session) = &expected.session;
        let is_of_the_request = self.identifier == expected.request_id.0
            && self.session.as_deref() == Some(session.as_str());
        let signed = match (expected.part, &self.page_fingerprint) {
            (ResultPart::Whole, None) if self.rows == found.rows => &self.fingerprint,
            (ResultPart::Page, Some(page)) => page,
            _ => return None,
        };
        (is_of_the_request && found.fingerprints.contains(signed)).then(|| VerifiedReceipt {
            receipt: compact.clone(),
            request_id: expected.request_id.clone(),
            data_as_of: self.data_as_of,
            confidence: self.confidence,
            notices: self.notices,
            from_cache: self.from_cache,
        })
    }
}

/// A member of a receipt is not of its contract.
struct NotOfTheContract;

/// The text of the member `name` of `node`, none when it is absent or `null`.
fn optional_text<'node>(
    node: &'node Node,
    name: &str,
) -> Result<Option<&'node str>, NotOfTheContract> {
    match member(node, name) {
        None => Ok(None),
        Some(Node::Text(text)) => Ok(Some(text)),
        Some(_) => Err(NotOfTheContract),
    }
}

/// The notices of the list `node`.
fn notices_of(node: &Node) -> Option<Vec<PanelResultNoticesItem>> {
    match node {
        Node::List(items) => items
            .iter()
            .map(PanelResultNoticesItem::from_node)
            .collect(),
        _ => None,
    }
}
