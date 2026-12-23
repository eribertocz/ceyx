//! The steps `configuration` and `secrets` of a command other than `check`: when either fails,
//! the command does not run (ADM-7.6).

use std::path::Path;

use ceyx_configuration::{Configuration, Finding, Secrets, read_file, read_secrets};

use crate::lines::{LastLine, Lines, OutputBroken, Step};
use crate::reach::Reach;
use crate::status::ExitStatus;
use crate::storage_commands::Inputs;

/// What the two steps gave.
pub(crate) struct ReadInputs<'run, 'lookup> {
    /// The configuration.
    pub(crate) configuration: Configuration,
    /// Its secrets.
    pub(crate) secrets: Secrets,
    /// The ports of the command and the client of its calls.
    pub(crate) reach: Reach<'run, 'lookup>,
}

/// Reads the configuration at `path` and its secrets as `inputs` says, printing
/// `ok configuration` and `ok secrets`. When a step fails, prints its `FAIL` lines and
/// `not run`, and answers the status of a command that could not run. A trusted authority that
/// is not a certificate is a failure of `secrets` (REL-3.3).
///
/// # Errors
///
/// [`OutputBroken`] as soon as a line cannot be written.
pub(crate) fn read_inputs<'run, 'lookup>(
    path: &Path,
    inputs: &Inputs<'run, 'lookup>,
    lines: &mut Lines<'_>,
) -> Result<Result<ReadInputs<'run, 'lookup>, ExitStatus>, OutputBroken> {
    let configuration = match read_file(path, inputs.registry) {
        Ok(configuration) => configuration,
        Err(refusal) => return not_run(Step::Configuration, refusal.findings(), lines).map(Err),
    };
    lines.ok(Step::Configuration)?;
    let secrets = match read_secrets(&configuration, inputs.secrets) {
        Ok(secrets) => secrets,
        Err(refusal) => return not_run(Step::Secrets, refusal.findings(), lines).map(Err),
    };
    let reach = match Reach::trusting(inputs.ports, secrets.trusted_authorities()) {
        Ok(reach) => reach,
        Err(finding) => return not_run(Step::Secrets, &[finding], lines).map(Err),
    };
    lines.ok(Step::Secrets)?;
    Ok(Ok(ReadInputs {
        configuration,
        secrets,
        reach,
    }))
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
