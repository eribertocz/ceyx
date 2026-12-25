//! `ceyx storage check`: its steps `configuration` and `secrets`, then the steps of the store
//! (ADM-7.9).

use std::path::Path;

use ceyx_storage::store::named_store;

use crate::arguments::RepairRequest;
use crate::configuration_steps::read_inputs;
use crate::lines::{Lines, OutputBroken};
use crate::status::ExitStatus;
use crate::storage_commands::Inputs;
use crate::store_check_steps::run_store_check;

/// Runs `ceyx storage check` on the configuration at `path`, read and its store opened as
/// `inputs` says, repairing as `repair` asks. When the step `configuration` or `secrets` fails,
/// the command does not run (ADM-7.6).
///
/// # Errors
///
/// [`OutputBroken`] as soon as a line cannot be written; nothing more is tried.
pub(crate) fn storage_check(
    path: &Path,
    repair: RepairRequest,
    inputs: &Inputs<'_, '_>,
    lines: &mut Lines<'_>,
) -> Result<ExitStatus, OutputBroken> {
    let read = match read_inputs(path, inputs, lines)? {
        Ok(read) => read,
        Err(status) => return Ok(status),
    };
    let named = named_store(&read.configuration);
    let passed = run_store_check(named, repair, &read.reach, lines)?;
    lines.verdict(passed)
}
