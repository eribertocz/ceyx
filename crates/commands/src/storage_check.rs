//! `ceyx storage check`: its steps `configuration` and `secrets`, then the steps of the store
//! (ADM-7.9).

use std::path::Path;

use ceyx_configuration::{Finding, Registry, SecretSource, read_file, read_secrets};
use ceyx_storage::store::named_store;

use crate::arguments::RepairRequest;
use crate::lines::{LastLine, Lines, OutputBroken, Step};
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
    let configuration = match read_file(path, registry) {
        Ok(configuration) => configuration,
        Err(refusal) => return not_run(Step::Configuration, refusal.findings(), lines),
    };
    lines.ok(Step::Configuration)?;
    if let Err(refusal) = read_secrets(&configuration, secrets) {
        return not_run(Step::Secrets, refusal.findings(), lines);
    }
    lines.ok(Step::Secrets)?;
    if run_store_check(named_store(&configuration), repair, ports, lines)? {
        lines.last(LastLine::Passed)?;
        Ok(ExitStatus::Passed)
    } else {
        lines.last(LastLine::Failed)?;
        Ok(ExitStatus::Failed)
    }
}

/// The `FAIL` lines of `findings` for `step`, then `not run`: the command could not run.
///
/// # Errors
///
/// [`OutputBroken`] as soon as a line cannot be written.
fn not_run(
    step: Step,
    findings: &[Finding],
    lines: &mut Lines<'_>,
) -> Result<ExitStatus, OutputBroken> {
    lines.problems(step, findings)?;
    lines.last(LastLine::NotRun)?;
    Ok(ExitStatus::CouldNotRun)
}
