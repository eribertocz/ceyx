//! The steps after `secrets` of `ceyx storage rollback` and `ceyx backup`: `storage.folder` or
//! `storage.credentials`, `storage.layout`, then the last step of the command (ADM-7.10,
//! ADM-7.11), on one `tokio` runtime of the current thread.

use std::path::Path;

use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_storage::backup::{ArchiveFailure, backup_store};
use ceyx_storage::store::{NamedStore, ObjectStore};

use crate::layout_step::read_layout;
use crate::lines::{Lines, OutputBroken, Step};
use crate::opened_store::{open_store, opening_step};
use crate::ports::Ports;
use crate::runtime::on_current_thread;

/// The steps of `ceyx storage rollback` after `secrets` on the store `named`. In this version
/// `storage.rollback` always fails with `CYX_STO_ROLLBACK_REFUSED` and writes nothing, with or
/// without `--confirm` (STO-11.15). Answers `false`: a step failed.
///
/// # Errors
///
/// [`OutputBroken`] as soon as a line cannot be written; nothing more is tried.
pub(crate) fn run_rollback(
    named: Result<NamedStore, Failure>,
    ports: &Ports<'_>,
    lines: &mut Lines<'_>,
) -> Result<bool, OutputBroken> {
    let refuse = async |_: &dyn ObjectStore| {
        Err(ArchiveFailure {
            failure: Failure::new(ErrorCode::STO_ROLLBACK_REFUSED),
            object: None,
        })
    };
    run_after_layout(named, Step::StorageRollback, refuse, ports, lines)
}

/// The steps of `ceyx backup` after `secrets` on the store `named`: `backup.write` writes the
/// archive at `archive` (STO-11.17) and nothing to the store. Tells whether every step printed
/// `ok`.
///
/// # Errors
///
/// [`OutputBroken`] as soon as a line cannot be written; nothing more is tried.
pub(crate) fn run_backup(
    named: Result<NamedStore, Failure>,
    archive: &Path,
    ports: &Ports<'_>,
    lines: &mut Lines<'_>,
) -> Result<bool, OutputBroken> {
    let write = async |store: &dyn ObjectStore| backup_store(store, archive).await.map(|_| ());
    run_after_layout(named, Step::BackupWrite, write, ports, lines)
}

/// The step that opens `named`, `storage.layout`, then `last`, done by `act` on the opened
/// store; a step that fails makes the later ones `skip`. A store the configuration cannot
/// name fails at `storage.layout`, the first step of every store; a runtime that cannot be
/// built, at the step that opens the store. Tells whether every step printed `ok`.
///
/// # Errors
///
/// [`OutputBroken`] as soon as a line cannot be written; nothing more is tried.
fn run_after_layout(
    named: Result<NamedStore, Failure>,
    last: Step,
    act: impl AsyncFnOnce(&dyn ObjectStore) -> Result<(), ArchiveFailure>,
    ports: &Ports<'_>,
    lines: &mut Lines<'_>,
) -> Result<bool, OutputBroken> {
    let named = match named {
        Ok(named) => named,
        Err(failure) => {
            return lines
                .fail_then_skip(Step::StorageLayout, &failure, &[last])
                .map(|()| false);
        }
    };
    let opening = opening_step(&named);
    let steps = async {
        let store = match open_store(named, ports).await {
            Ok(store) => store,
            Err(failure) => {
                return lines
                    .fail_then_skip(opening, &failure, &[Step::StorageLayout, last])
                    .map(|()| false);
            }
        };
        lines.ok(opening)?;
        if let Err(failure) = read_layout(&*store).await {
            return lines
                .fail_then_skip(Step::StorageLayout, &failure, &[last])
                .map(|()| false);
        }
        lines.ok(Step::StorageLayout)?;
        match act(&*store).await {
            Ok(()) => lines.ok(last).map(|()| true),
            Err(failure) => lines.archive_failure(last, &failure).map(|()| false),
        }
    };
    on_current_thread(steps).unwrap_or_else(|| {
        lines
            .fail_then_skip(opening, &Failure::internal(), &[Step::StorageLayout, last])
            .map(|()| false)
    })
}
