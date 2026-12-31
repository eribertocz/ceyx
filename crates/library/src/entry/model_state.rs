//! The broken references of an entry for one person (CON-16.16).

use std::collections::BTreeSet;

use ceyx_contracts::document::SafeInteger;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{EntryModelState, EntryStateDocument};
use ceyx_index::library::CatalogItems;
use ceyx_roles::{Action, Actions};

/// The `model_state` of the entry `state` for a person who may do `may` on it and whose catalog is
/// `catalog`: how many different items its published version uses that are not in that catalog. It
/// is worked out for each request and never stored: a broken item and one the person may not see
/// look the same.
///
/// `None` for an entry never published and for whoever does not hold `edit`: only an author is told
/// that something is not available (CON-6.10).
///
/// # Errors
///
/// [`Failure::internal`] when the count is not an integer of the contracts, which it is: an entry
/// names at most 200 items (CON-48.4).
pub fn model_state(
    state: &EntryStateDocument,
    may: &Actions,
    catalog: &CatalogItems,
) -> Result<Option<EntryModelState>, Failure> {
    if state.published.is_none() || !may.contains(Action::Edit) {
        return Ok(None);
    }
    let used = state
        .search
        .as_ref()
        .and_then(|search| search.catalog.as_ref());
    let broken: BTreeSet<(&str, Option<&str>)> = used
        .into_iter()
        .flatten()
        .map(|item| (item.reference.as_str(), item.id.as_deref()))
        .filter(|(reference, id)| !catalog.holds(reference, *id))
        .collect();
    let broken = i64::try_from(broken.len())
        .ok()
        .and_then(SafeInteger::new)
        .ok_or_else(Failure::internal)?;
    Ok(Some(EntryModelState { broken }))
}
