//! The keys Accipiter publishes, and the time in which each one signs (RCT-2.1).

use ceyx_clock_and_randomness::WallTime;
use ceyx_contracts::document::Node;
use ceyx_crypto::{JsonWebKeySet, JwsRefusal, SignatureAlgorithm, VerifiedJws, verify_compact_jws};

use crate::document::{member, read, text};
use crate::instant::wall_time;
use crate::receipt::SignedReceipt;

/// The type a receipt has (Accipiter RCP-4.1).
const RECEIPT_TYPE: &str = "accipiter-receipt+jws";

/// The time in which a key signs.
#[derive(Clone, Debug, PartialEq, Eq)]
struct KeyTime {
    /// The identifier of the key.
    identifier: String,
    /// The instant from which it signs.
    from: WallTime,
    /// The instant from which it is revoked. Its end does not count: while Accipiter restarts with a
    /// new key both sign, and only a revocation ends one.
    revoked_from: Option<WallTime>,
}

/// The document of the keys.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub(crate) struct PublishedKeys {
    /// The keys.
    keys: JsonWebKeySet,
    /// The time of each one.
    times: Vec<KeyTime>,
}

/// Why no kept key verifies a receipt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NotVerified {
    /// The key that its header names is not one of these: a newer document may have it.
    UnknownKey,
    /// It is not a receipt that Accipiter signed while its key was in force.
    Invalid,
}

impl PublishedKeys {
    /// The keys of `document`; `None` when it is not one of keys.
    pub(crate) fn read(document: &[u8]) -> Option<Self> {
        let keys = JsonWebKeySet::read(document).ok()?;
        let root = read(document)?;
        let Some(Node::List(entries)) = member(&root, "keys") else {
            return None;
        };
        Some(Self {
            keys,
            times: entries.iter().filter_map(key_time).collect(),
        })
    }

    /// What the receipt `jws` says, once its signature and the time of its key are verified.
    pub(crate) fn verify(&self, jws: &str) -> Result<SignedReceipt, NotVerified> {
        let verified = verify_compact_jws(jws, &[SignatureAlgorithm::EdDsa], &self.keys).map_err(
            |refusal| match refusal {
                JwsRefusal::UnknownKey => NotVerified::UnknownKey,
                _ => NotVerified::Invalid,
            },
        )?;
        self.receipt_of(&verified).ok_or(NotVerified::Invalid)
    }

    /// The receipt that `jws` holds, when it is one and its key was in force at its delivery.
    fn receipt_of(&self, jws: &VerifiedJws) -> Option<SignedReceipt> {
        if text(jws.header(), "typ")? != RECEIPT_TYPE {
            return None;
        }
        let identifier = text(jws.header(), "kid")?;
        let time = self
            .times
            .iter()
            .find(|time| time.identifier == identifier)?;
        let receipt = SignedReceipt::read(jws.payload())?;
        let is_in_force = receipt.delivered_at >= time.from
            && time
                .revoked_from
                .is_none_or(|revoked| receipt.delivered_at < revoked);
        is_in_force.then_some(receipt)
    }
}

/// The time of the key `entry`; `None` when it says none that can be read, so that nothing is
/// verified with it.
fn key_time(entry: &Node) -> Option<KeyTime> {
    let instant = |name: &str| match member(entry, name) {
        None => Some(None),
        Some(Node::Text(text)) => wall_time(text).map(Some),
        Some(_) => None,
    };
    Some(KeyTime {
        identifier: text(entry, "kid")?.to_owned(),
        from: instant("accipiter_signs_from")??,
        revoked_from: instant("accipiter_revoked_from")?,
    })
}
