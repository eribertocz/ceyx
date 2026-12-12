//! `ceyx check`: its steps `configuration` and `secrets` (ADM-2.3, CFG-1.6).

use std::path::Path;

use ceyx_configuration::{Registry, SecretSource, effective_text, read_file, read_secrets};

use crate::lines::{LastLine, Lines, OutputBroken, Step};
use crate::status::ExitStatus;

/// Runs `ceyx check` on the configuration at `path`, read with `registry`, its secrets read
/// from `secrets`. With `print`, the effective configuration follows the last line when the
/// step `configuration` passed.
///
/// # Errors
///
/// [`OutputBroken`] as soon as a line cannot be written; nothing more is tried.
pub(crate) fn check(
    path: &Path,
    print: bool,
    registry: &Registry,
    secrets: &dyn SecretSource,
    lines: &mut Lines<'_>,
) -> Result<ExitStatus, OutputBroken> {
    let configuration = match read_file(path, registry) {
        Ok(configuration) => {
            lines.ok(Step::Configuration)?;
            configuration
        }
        Err(refusal) => {
            lines.problems(Step::Configuration, refusal.findings())?;
            lines.skip(Step::Secrets)?;
            lines.last(LastLine::Failed)?;
            return Ok(ExitStatus::Failed);
        }
    };
    let status = match read_secrets(&configuration, secrets) {
        Ok(_) => {
            lines.ok(Step::Secrets)?;
            lines.last(LastLine::Passed)?;
            ExitStatus::Passed
        }
        Err(refusal) => {
            lines.problems(Step::Secrets, refusal.findings())?;
            lines.last(LastLine::Failed)?;
            ExitStatus::Failed
        }
    };
    if print {
        lines.text(&effective_text(&configuration))?;
    }
    Ok(status)
}
