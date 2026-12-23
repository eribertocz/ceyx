//! The steps of the store of `ceyx storage check`: `storage.folder` or `storage.credentials`,
//! `storage.contents`, `storage.sequences` and `storage.repair` (ADM-7.9, STO-11.13,
//! STO-11.14), on one `tokio` runtime of the current thread. They print object names and codes
//! only, never the content of an object (ADM-7.6).

use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_storage::check::{StoreReport, check_store, repair_store};
use ceyx_storage::store::{NamedStore, ObjectStore};

use crate::arguments::RepairRequest;
use crate::lines::{Lines, OutputBroken, Step};
use crate::opened_store::{open_store, opening_step};
use crate::reach::Reach;

/// The steps that read the store, in their order, after the step that opens it.
const READING_STEPS: [Step; 3] = [
    Step::StorageContents,
    Step::StorageSequences,
    Step::StorageRepair,
];

/// Runs the steps of the store `named` with `reach`, repairing as `repair` asks, and tells
/// whether every step printed `ok` and nothing was listed. A store the configuration cannot
/// name is a failure of `storage.contents`; a runtime that cannot be built, of the step that
/// opens the store.
///
/// # Errors
///
/// [`OutputBroken`] as soon as a line cannot be written; nothing more is tried.
pub(crate) fn run_store_check(
    named: Result<NamedStore, Failure>,
    repair: RepairRequest,
    reach: &Reach<'_, '_>,
    lines: &mut Lines<'_>,
) -> Result<bool, OutputBroken> {
    let named = match named {
        Ok(named) => named,
        Err(failure) => return fail_and_skip(Step::StorageContents, &failure, repair, lines),
    };
    match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime.block_on(store_steps(named, repair, reach, lines)),
        Err(_) => fail_and_skip(opening_step(&named), &Failure::internal(), repair, lines),
    }
}

/// `FAIL <step> <code>` for `failed`, then `skip <step>` for each later step that applies.
/// Answers `false`: a step failed.
///
/// # Errors
///
/// [`OutputBroken`] as soon as a line cannot be written.
fn fail_and_skip(
    failed: Step,
    failure: &Failure,
    repair: RepairRequest,
    lines: &mut Lines<'_>,
) -> Result<bool, OutputBroken> {
    lines.failure(failed, failure)?;
    let first_later = READING_STEPS
        .iter()
        .position(|step| *step == failed)
        .map_or(0, |index| index + 1);
    READING_STEPS
        .iter()
        .skip(first_later)
        .filter(|step| **step != Step::StorageRepair || repair != RepairRequest::None)
        .try_for_each(|step| lines.skip(*step))?;
    Ok(false)
}

/// The steps of the store `named`, in their order (ADM-7.9).
///
/// # Errors
///
/// [`OutputBroken`] as soon as a line cannot be written.
async fn store_steps(
    named: NamedStore,
    repair: RepairRequest,
    reach: &Reach<'_, '_>,
    lines: &mut Lines<'_>,
) -> Result<bool, OutputBroken> {
    let opening = opening_step(&named);
    let store = match open_store(named, reach).await {
        Ok(store) => store,
        Err(failure) => return fail_and_skip(opening, &failure, repair, lines),
    };
    lines.ok(opening)?;
    let report = match check_store(&*store).await {
        Ok(report) => report,
        Err(failure) => return fail_and_skip(Step::StorageContents, &failure, repair, lines),
    };
    let corrupt = Failure::new(ErrorCode::STO_CORRUPT);
    lines.listed(Step::StorageContents, &corrupt, report.damaged_contents())?;
    lines.listed(Step::StorageSequences, &corrupt, report.dropped_steps())?;
    let repaired = repair_step(&*store, &report, repair, reach, lines).await?;
    Ok(report.is_clean() && repaired)
}

/// The step `storage.repair`, as `repair` asks: nothing without `--repair`; `skip` without
/// `--confirm` (ADM-7.4); else the repair of `store` by `report` with the clock of `reach`.
/// Tells whether the step printed `ok` or does not apply.
///
/// # Errors
///
/// [`OutputBroken`] as soon as a line cannot be written.
async fn repair_step(
    store: &dyn ObjectStore,
    report: &StoreReport,
    repair: RepairRequest,
    reach: &Reach<'_, '_>,
    lines: &mut Lines<'_>,
) -> Result<bool, OutputBroken> {
    match repair {
        RepairRequest::None => Ok(true),
        RepairRequest::Unconfirmed => lines.skip(Step::StorageRepair).map(|()| false),
        RepairRequest::Confirmed => match repair_store(store, report, &*reach.ports.clock).await {
            Ok(()) => lines.ok(Step::StorageRepair).map(|()| true),
            Err((failure, Some(object))) => lines
                .failure_at(Step::StorageRepair, &failure, &object)
                .map(|()| false),
            Err((failure, None)) => lines.failure(Step::StorageRepair, &failure).map(|()| false),
        },
    }
}
