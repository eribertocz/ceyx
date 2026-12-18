//! The steps `configuration` and `secrets` of a command other than `check`: when either fails,
//! the command does not run (ADM-7.6).

use std::path::Path;

use ceyx_configuration::{
    Configuration, Finding, Registry, SecretSource, Secrets, read_file, read_secrets,
};

use crate::lines::{LastLine, Lines, OutputBroken, Step};
use crate::status::ExitStatus;

/// Reads the configuration at `path` with `registry` and its secrets from `secrets`, printing
/// `ok configuration` and `ok secrets`. When a step fails, prints its `FAIL` lines and
/// `not run`, and answers the status of a command that could not run.
///
/// # Errors
///
/// [`OutputBroken`] as soon as a line cannot be written.
pub(crate) fn read_configuration(
    path: &Path,
    registry: &Registry,
    secrets: &dyn SecretSource,
    lines: &mut Lines<'_>,
) -> Result<Result<Configuration, ExitStatus>, OutputBroken> {
    read_configuration_and_secrets(path, registry, secrets, lines)
        .map(|read| read.map(|(configuration, _)| configuration))
}

/// [`read_configuration`], giving also the secrets read.
///
/// # Errors
///
/// [`OutputBroken`] as soon as a line cannot be written.
pub(crate) fn read_configuration_and_secrets(
    path: &Path,
    registry: &Registry,
    source: &dyn SecretSource,
    lines: &mut Lines<'_>,
) -> Result<Result<(Configuration, Secrets), ExitStatus>, OutputBroken> {
    let configuration = match read_file(path, registry) {
        Ok(configuration) => configuration,
        Err(refusal) => return not_run(Step::Configuration, refusal.findings(), lines).map(Err),
    };
    lines.ok(Step::Configuration)?;
    let secrets = match read_secrets(&configuration, source) {
        Ok(secrets) => secrets,
        Err(refusal) => return not_run(Step::Secrets, refusal.findings(), lines).map(Err),
    };
    lines.ok(Step::Secrets)?;
    Ok(Ok((configuration, secrets)))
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
