//! The repair of a store (STO-11.1, STO-11.14).

use std::collections::BTreeSet;

use ceyx_clock_and_randomness::Clock;
use ceyx_contracts::error::{ErrorCode, Failure};

use super::alive::server_alive;
use super::names::Listing;
use super::report::StoreReport;
use crate::named::named_contents;
use crate::sequence::{StepRead, read_step};
use crate::store::{ObjectName, ObjectStore, corrupt};

/// Repairs `store` by `report`, the report of its check (STO-11.14). It refuses when a server
/// is alive by the wall time of `clock` (STO-7.5) and deletes nothing then. Otherwise it
/// deletes every step the report drops, then every damaged content object, each in the order
/// of their names; a damaged content object that a step it keeps names, as the store holds
/// them when the repair starts, is not deleted. The first delete that fails stops the repair;
/// what was deleted stays deleted.
///
/// # Errors
///
/// A failure, with the name of the object whose delete failed when a delete fails (ADM-7.9),
/// else without a name: `CYX_STO_STORE_IN_USE` when a server is alive; the failure of the
/// store when the reading before the deletes or a delete fails; [`Failure::internal`] when the
/// clock is outside the years 0000 to 9999.
pub async fn repair_store(
    store: &dyn ObjectStore,
    report: &StoreReport,
    clock: &dyn Clock,
) -> Result<(), (Failure, Option<ObjectName>)> {
    let unnamed = |failure| (failure, None);
    if server_alive(store, clock).await.map_err(unnamed)? {
        return Err(unnamed(Failure::new(ErrorCode::STO_STORE_IN_USE)));
    }
    let named = named_by_kept_steps(store, report).await.map_err(unnamed)?;
    let deletable = report
        .damaged_contents()
        .iter()
        .filter(|content| !named.contains(*content));
    for object in report.dropped_steps().iter().chain(deletable) {
        store
            .delete(object)
            .await
            .map_err(|failure| (failure, Some(object.clone())))?;
    }
    Ok(())
}

/// The content objects named by the steps of `store` that `report` does not drop. A step that
/// is absent or damaged when read names nothing: it is never used (CON-37.3).
///
/// # Errors
///
/// The failure of the store, other than a damaged step.
async fn named_by_kept_steps(
    store: &dyn ObjectStore,
    report: &StoreReport,
) -> Result<BTreeSet<ObjectName>, Failure> {
    let dropped: BTreeSet<&ObjectName> = report.dropped_steps().iter().collect();
    let listing = Listing::of(store.list("").await?);
    let mut named = BTreeSet::new();
    for (sequence, numbers) in &listing.sequences {
        for number in numbers {
            if dropped.contains(&sequence.step_object(*number)?) {
                continue;
            }
            match read_step(store, sequence, *number).await {
                Ok(StepRead::Found(step)) => {
                    for content in named_contents(store, &step).await? {
                        named.insert(content.object_name()?);
                    }
                }
                Ok(StepRead::Absent) => {}
                Err(failure) if failure == corrupt() => {}
                Err(failure) => return Err(failure),
            }
        }
    }
    Ok(named)
}
