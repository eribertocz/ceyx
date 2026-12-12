//! The steps of the store of `ceyx storage check`: `storage.folder` or `storage.credentials`,
//! `storage.contents`, `storage.sequences` and `storage.repair` (ADM-7.9, STO-11.13,
//! STO-11.14), on one `tokio` runtime of the current thread. They print object names and codes
//! only, never the content of an object (ADM-7.6).

use std::sync::Arc;

use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_http_client::HttpClient;
use ceyx_storage::check::{StoreReport, check_store, repair_store};
use ceyx_storage::store::{FolderUse, NamedStore, ObjectName, ObjectStore, StoreOpening};

use crate::arguments::RepairRequest;
use crate::lines::{Lines, OutputBroken, Step};
use crate::ports::Ports;

/// The steps that read the store, in their order, after the step that opens it.
const READING_STEPS: [Step; 3] = [
    Step::StorageContents,
    Step::StorageSequences,
    Step::StorageRepair,
];

/// The step that opens `named`: `storage.folder` for a local folder, `storage.credentials` for
/// object storage.
const fn opening_step(named: &NamedStore) -> Step {
    match named {
        NamedStore::Folder(_) => Step::StorageFolder,
        NamedStore::ObjectStorage(_) => Step::StorageCredentials,
    }
}

/// Runs the steps of the store `named` with `ports`, repairing as `repair` asks, and tells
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
    ports: &Ports<'_>,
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
        Ok(runtime) => runtime.block_on(store_steps(named, repair, ports, lines)),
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
    ports: &Ports<'_>,
    lines: &mut Lines<'_>,
) -> Result<bool, OutputBroken> {
    let opening = opening_step(&named);
    let store = match open_store(named, ports).await {
        Ok(store) => store,
        Err(failure) => return fail_and_skip(opening, &failure, repair, lines),
    };
    lines.ok(opening)?;
    let report = match check_store(&*store).await {
        Ok(report) => report,
        Err(failure) => return fail_and_skip(Step::StorageContents, &failure, repair, lines),
    };
    print_listed(Step::StorageContents, report.damaged_contents(), lines)?;
    print_listed(Step::StorageSequences, report.dropped_steps(), lines)?;
    let repaired = repair_step(&*store, &report, repair, ports, lines).await?;
    Ok(report.is_clean() && repaired)
}

/// Opens the store `named` without writing to it: a local folder without the lock (STO-4.3),
/// object storage with its first credentials (STO-4.19).
///
/// # Errors
///
/// The failure of the step that opens the store.
async fn open_store(named: NamedStore, ports: &Ports<'_>) -> Result<Arc<dyn ObjectStore>, Failure> {
    let http = match &named {
        NamedStore::Folder(_) => None,
        NamedStore::ObjectStorage(_) => Some(Arc::new(HttpClient::new(Arc::clone(&ports.clock))?)),
    };
    let mut opening = StoreOpening::new(
        named,
        Arc::clone(&ports.clock),
        Arc::clone(&ports.randomness),
        http,
    );
    if let Some(opened) = opening.open_folder(FolderUse::Command) {
        opened?;
    } else if let Some(obtaining) = opening.obtain_credentials(ports.variable) {
        obtaining.await?;
    }
    opening.store().ok_or_else(Failure::internal)
}

/// `ok <step>` when `listed` is empty, else `FAIL <step> CYX_STO_CORRUPT <name>` for each of
/// its names, in their order.
///
/// # Errors
///
/// [`OutputBroken`] as soon as a line cannot be written.
fn print_listed(
    step: Step,
    listed: &[ObjectName],
    lines: &mut Lines<'_>,
) -> Result<(), OutputBroken> {
    if listed.is_empty() {
        return lines.ok(step);
    }
    let corrupt = Failure::new(ErrorCode::STO_CORRUPT);
    listed
        .iter()
        .try_for_each(|name| lines.failure_at(step, &corrupt, name))
}

/// The step `storage.repair`, as `repair` asks: nothing without `--repair`; `skip` without
/// `--confirm` (ADM-7.4); else the repair of `store` by `report` with the clock of `ports`.
/// Tells whether the step printed `ok` or does not apply.
///
/// # Errors
///
/// [`OutputBroken`] as soon as a line cannot be written.
async fn repair_step(
    store: &dyn ObjectStore,
    report: &StoreReport,
    repair: RepairRequest,
    ports: &Ports<'_>,
    lines: &mut Lines<'_>,
) -> Result<bool, OutputBroken> {
    match repair {
        RepairRequest::None => Ok(true),
        RepairRequest::Unconfirmed => lines.skip(Step::StorageRepair).map(|()| false),
        RepairRequest::Confirmed => match repair_store(store, report, &*ports.clock).await {
            Ok(()) => lines.ok(Step::StorageRepair).map(|()| true),
            Err((failure, Some(object))) => lines
                .failure_at(Step::StorageRepair, &failure, &object)
                .map(|()| false),
            Err((failure, None)) => lines.failure(Step::StorageRepair, &failure).map(|()| false),
        },
    }
}
