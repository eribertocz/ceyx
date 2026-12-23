//! `ceyx storage rollback`, `ceyx backup` and `ceyx restore`: their steps `configuration` and
//! `secrets`, then the steps of the store (ADM-7.10 to ADM-7.12). When the step
//! `configuration` or `secrets` fails, the command does not run (ADM-7.6).

use std::path::Path;

use ceyx_configuration::{Configuration, Registry, SecretSource};
use ceyx_storage::store::named_store;

use crate::arguments::Confirmation;
use crate::configuration_steps::read_inputs;
use crate::layout_commands::{run_backup, run_rollback};
use crate::lines::{Lines, OutputBroken};
use crate::ports::Ports;
use crate::reach::Reach;
use crate::restore_steps::run_restore;
use crate::status::ExitStatus;

/// What a command reads: the configuration and its secrets, its store opened with the ports.
pub(crate) struct Inputs<'run, 'lookup> {
    /// The registry of keys the configuration is read with.
    pub(crate) registry: &'run Registry,
    /// The source of the secrets.
    pub(crate) secrets: &'run dyn SecretSource,
    /// The ports the store is opened with.
    pub(crate) ports: &'run Ports<'lookup>,
}

/// Runs `ceyx storage rollback` on the configuration at `path` (ADM-7.10).
///
/// # Errors
///
/// [`OutputBroken`] as soon as a line cannot be written; nothing more is tried.
pub(crate) fn storage_rollback(
    path: &Path,
    inputs: &Inputs<'_, '_>,
    lines: &mut Lines<'_>,
) -> Result<ExitStatus, OutputBroken> {
    with_configuration(path, inputs, lines, |configuration, reach, lines| {
        run_rollback(named_store(configuration), reach, lines)
    })
}

/// Runs `ceyx backup` on the configuration at `path` to the archive at `archive` (ADM-7.11).
///
/// # Errors
///
/// [`OutputBroken`] as soon as a line cannot be written; nothing more is tried.
pub(crate) fn backup(
    path: &Path,
    archive: &Path,
    inputs: &Inputs<'_, '_>,
    lines: &mut Lines<'_>,
) -> Result<ExitStatus, OutputBroken> {
    with_configuration(path, inputs, lines, |configuration, reach, lines| {
        run_backup(named_store(configuration), archive, reach, lines)
    })
}

/// Runs `ceyx restore` of the archive at `archive` on the configuration at `path`, writing as
/// `confirmation` says (ADM-7.4, ADM-7.12).
///
/// # Errors
///
/// [`OutputBroken`] as soon as a line cannot be written; nothing more is tried.
pub(crate) fn restore(
    path: &Path,
    archive: &Path,
    confirmation: Confirmation,
    inputs: &Inputs<'_, '_>,
    lines: &mut Lines<'_>,
) -> Result<ExitStatus, OutputBroken> {
    with_configuration(path, inputs, lines, |configuration, reach, lines| {
        run_restore(
            named_store(configuration),
            archive,
            confirmation,
            reach,
            lines,
        )
    })
}

/// The steps `configuration` and `secrets` of the configuration at `path`, then `steps` on it
/// with what the command reaches the world through, then the last line.
///
/// # Errors
///
/// [`OutputBroken`] as soon as a line cannot be written.
fn with_configuration(
    path: &Path,
    inputs: &Inputs<'_, '_>,
    lines: &mut Lines<'_>,
    steps: impl FnOnce(&Configuration, &Reach<'_, '_>, &mut Lines<'_>) -> Result<bool, OutputBroken>,
) -> Result<ExitStatus, OutputBroken> {
    match read_inputs(path, inputs, lines)? {
        Ok(read) => {
            let passed = steps(&read.configuration, &read.reach, lines)?;
            lines.verdict(passed)
        }
        Err(status) => Ok(status),
    }
}
