//! What the verification finds (CON-15.12), and the failure it makes.

use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::Uuid;

/// What is wrong (CON-15.12).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FindingKind {
    /// The day has no step in the digests, or the digests do not form one chain by `previous`
    /// up to it.
    MissingDay,
    /// A chain the digest lists is not in storage, or a chain in storage is not listed.
    MissingChain,
    /// The chain does not end with `chain_closed`.
    ChainNotClosed,
    /// The `count` of `chain_closed` is not the number of records before it, or the digest
    /// lists another count or head.
    WrongCount,
    /// A record does not name the identity of the record before it.
    BrokenPrevious,
    /// The signature of the digest does not verify, or its payload is not the record.
    SignatureInvalid,
}

/// One finding: the day, the chain when it is about one, and what is wrong.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    /// The day, `YYYY-MM-DD`.
    pub day: String,
    /// The server of the chain, when the finding is about one.
    pub server: Option<Uuid>,
    /// What is wrong.
    pub kind: FindingKind,
}

impl Finding {
    /// A finding of `kind` on `day`, about the chain of `server` when given.
    pub(crate) fn new(day: &str, server: Option<&Uuid>, kind: FindingKind) -> Self {
        Self {
            day: day.to_owned(),
            server: server.cloned(),
            kind,
        }
    }
}

/// `Ok` when `findings` is empty: the log is whole.
///
/// # Errors
///
/// `CYX_ACT_CHAIN_BROKEN` when it holds a finding (CON-15.12).
pub fn ensure_whole(findings: &[Finding]) -> Result<(), Failure> {
    if findings.is_empty() {
        Ok(())
    } else {
        Err(Failure::new(ErrorCode::ACT_CHAIN_BROKEN))
    }
}
