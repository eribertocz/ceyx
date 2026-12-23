//! `ceyx backup verify` (REL-4.4): an archive read whole and verified as a restore does, without a
//! configuration, a store or the network.

use std::io::ErrorKind;
use std::path::Path;

use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_storage::backup::{ArchiveFailure, verify_backup};

use crate::lines::{Lines, OutputBroken, Step};
use crate::runtime::on_current_thread;
use crate::status::ExitStatus;

/// Runs the one step of the command, `archive.read`, on the archive at `archive`. It writes
/// nothing.
///
/// # Errors
///
/// [`OutputBroken`] as soon as a line cannot be written.
pub(crate) fn backup_verify(
    archive: &Path,
    lines: &mut Lines<'_>,
) -> Result<ExitStatus, OutputBroken> {
    let verified = if is_there(archive) {
        on_current_thread(verify_backup(archive))
            .unwrap_or_else(|| Err(unnamed(Failure::internal())))
            .map(|_| ())
    } else {
        Err(unnamed(Failure::new(ErrorCode::STO_ARCHIVE_INVALID)))
    };
    let passed = verified.is_ok();
    match verified {
        Ok(()) => lines.ok(Step::ArchiveRead)?,
        Err(failure) => lines.archive_failure(Step::ArchiveRead, &failure)?,
    }
    lines.verdict(passed)
}

/// Whether something is at `path`; a path that cannot be looked at is left to its reading.
fn is_there(path: &Path) -> bool {
    !std::fs::metadata(path)
        .is_err_and(|error| matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory))
}

/// `failure`, concerning no entry of the archive.
fn unnamed(failure: Failure) -> ArchiveFailure {
    ArchiveFailure {
        failure,
        object: None,
    }
}
