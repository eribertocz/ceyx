//! The verification of the activity log: what proves each chain (CON-15.3, CON-15.11 to
//! CON-15.13, STO-8.4).
//!
//! [`verify_days`] decides that the log of a range of days is whole, as `ceyx activity verify`
//! (ADM-7) and Administration need it, and answers every [`Finding`]: a day without its digest
//! or a gap in the digests, a chain missing or not listed, a chain without its closing record,
//! a wrong count, a broken `previous` and a signature that does not verify. [`ensure_whole`]
//! makes the findings `CYX_ACT_CHAIN_BROKEN`. The command and its lines are not here.
//!
//! Nothing here logs a record.

mod chains;
mod digests;
mod findings;

pub use findings::{Finding, FindingKind, ensure_whole};

use ceyx_contracts::error::Failure;
use ceyx_crypto::JsonWebKeySet;
use ceyx_storage::store::ObjectStore;

use crate::chain::records::Day;

/// The findings of the days `from` to `to`, both included and `YYYY-MM-DD`, in the order of the
/// days, against the published keys `keys` (CON-15.12). No finding means the range is whole.
///
/// # Errors
///
/// [`Failure::internal`] when `from` or `to` is not a day, or `to` is before `from`;
/// `CYX_STO_CORRUPT` when a step is damaged; the failure of the store.
pub async fn verify_days(
    store: &dyn ObjectStore,
    keys: &JsonWebKeySet,
    from: &str,
    to: &str,
) -> Result<Vec<Finding>, Failure> {
    let (Some(from), Some(to)) = (Day::parse(from), Day::parse(to)) else {
        return Err(Failure::internal());
    };
    if to < from {
        return Err(Failure::internal());
    }
    let digests = digests::read_range(store, keys, &from, &to).await?;
    let mut findings = digests.findings;
    findings.extend(chains::verify_chains(store, &digests.days).await?);
    findings.sort_by(|first, second| first.day.cmp(&second.day));
    Ok(findings)
}

#[cfg(test)]
mod tests;
