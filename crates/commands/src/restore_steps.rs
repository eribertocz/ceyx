//! The steps of `ceyx restore` after `secrets`: `archive.read`, `storage.folder` or
//! `storage.credentials`, `storage.empty` and `restore.write` (ADM-7.4, ADM-7.12, STO-11.18),
//! on one `tokio` runtime of the current thread.

use std::path::Path;

use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_storage::backup::{VerifiedArchive, restore_archive, verify_archive};
use ceyx_storage::store::{NamedStore, ObjectStore};

use crate::arguments::Confirmation;
use crate::lines::{Lines, OutputBroken, Step};
use crate::opened_store::{open_store, opening_step};
use crate::reach::Reach;
use crate::runtime::on_current_thread;

/// The steps after the opening of the store.
const AFTER_OPENING: [Step; 2] = [Step::StorageEmpty, Step::RestoreWrite];

/// Runs the steps of `ceyx restore` after `secrets`: the archive at `archive` read whole and
/// verified, then the store `named` opened and found empty, then, as `confirmation` says, the
/// archive written into it. A step that fails makes the later ones `skip`. A store the
/// configuration cannot name fails at `storage.empty`, the first step of every store; a
/// runtime that cannot be built, at `archive.read`. Tells whether every step printed `ok`.
///
/// # Errors
///
/// [`OutputBroken`] as soon as a line cannot be written; nothing more is tried.
pub(crate) fn run_restore(
    named: Result<NamedStore, Failure>,
    archive: &Path,
    confirmation: Confirmation,
    reach: &Reach<'_, '_>,
    lines: &mut Lines<'_>,
) -> Result<bool, OutputBroken> {
    let opening = named.as_ref().ok().map(opening_step);
    let later: Vec<Step> = opening.into_iter().chain(AFTER_OPENING).collect();
    let steps = async {
        let verified = match verify_archive(archive).await {
            Ok(verified) => verified,
            Err(failure) => {
                lines.archive_failure(Step::ArchiveRead, &failure)?;
                return later
                    .iter()
                    .try_for_each(|step| lines.skip(*step))
                    .map(|()| false);
            }
        };
        lines.ok(Step::ArchiveRead)?;
        store_steps(named, &verified, confirmation, reach, lines).await
    };
    on_current_thread(steps).unwrap_or_else(|| {
        lines
            .fail_then_skip(Step::ArchiveRead, &Failure::internal(), &later)
            .map(|()| false)
    })
}

/// The steps of the store `named` once the archive `verified` passed `archive.read`.
///
/// # Errors
///
/// [`OutputBroken`] as soon as a line cannot be written.
async fn store_steps(
    named: Result<NamedStore, Failure>,
    verified: &VerifiedArchive,
    confirmation: Confirmation,
    reach: &Reach<'_, '_>,
    lines: &mut Lines<'_>,
) -> Result<bool, OutputBroken> {
    let named = match named {
        Ok(named) => named,
        Err(failure) => {
            return lines
                .fail_then_skip(Step::StorageEmpty, &failure, &[Step::RestoreWrite])
                .map(|()| false);
        }
    };
    let opening = opening_step(&named);
    let store = match open_store(named, reach).await {
        Ok(store) => store,
        Err(failure) => {
            return lines
                .fail_then_skip(opening, &failure, &AFTER_OPENING)
                .map(|()| false);
        }
    };
    lines.ok(opening)?;
    if let Err(failure) = empty(&*store).await {
        return lines
            .fail_then_skip(Step::StorageEmpty, &failure, &[Step::RestoreWrite])
            .map(|()| false);
    }
    lines.ok(Step::StorageEmpty)?;
    match confirmation {
        Confirmation::Unconfirmed => lines.skip(Step::RestoreWrite).map(|()| false),
        Confirmation::Confirmed => match restore_archive(verified, &*store).await {
            Ok(_) => lines.ok(Step::RestoreWrite).map(|()| true),
            Err(failure) => lines
                .archive_failure(Step::RestoreWrite, &failure)
                .map(|()| false),
        },
    }
}

/// The step `storage.empty`: `store` lists no name (STO-11.18). It writes nothing.
///
/// # Errors
///
/// `CYX_STO_NOT_EMPTY` when the store lists a name; the failure of the listing, unchanged.
async fn empty(store: &dyn ObjectStore) -> Result<(), Failure> {
    if store.list("").await?.is_empty() {
        Ok(())
    } else {
        Err(Failure::new(ErrorCode::STO_NOT_EMPTY))
    }
}
