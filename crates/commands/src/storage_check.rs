//! `ceyx storage check`: its steps `configuration` and `secrets`, then the steps of the store
//! (ADM-7.9).

use std::path::Path;

use ceyx_configuration::{Registry, SecretSource};
use ceyx_storage::store::named_store;

use crate::arguments::RepairRequest;
use crate::configuration_steps::read_configuration;
use crate::lines::{LastLine, Lines, OutputBroken};
use crate::ports::Ports;
use crate::status::ExitStatus;
use crate::store_check_steps::run_store_check;

/// Runs `ceyx storage check` on the configuration at `path`, read with `registry`, its secrets
/// read from `secrets`, its store opened with `ports`, repairing as `repair` asks. When the
/// step `configuration` or `secrets` fails, the command does not run (ADM-7.6).
///
/// # Errors
///
/// [`OutputBroken`] as soon as a line cannot be written; nothing more is tried.
pub(crate) fn storage_check(
    path: &Path,
    repair: RepairRequest,
    registry: &Registry,
    secrets: &dyn SecretSource,
    ports: &Ports<'_>,
    lines: &mut Lines<'_>,
) -> Result<ExitStatus, OutputBroken> {
    let configuration = match read_configuration(path, registry, secrets, lines)? {
        Ok(configuration) => configuration,
        Err(status) => return Ok(status),
    };
    if run_store_check(named_store(&configuration), repair, ports, lines)? {
        lines.last(LastLine::Passed)?;
        Ok(ExitStatus::Passed)
    } else {
        lines.last(LastLine::Failed)?;
        Ok(ExitStatus::Failed)
    }
}
