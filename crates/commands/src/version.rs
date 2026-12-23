//! `ceyx version` (REL-4.1).

use crate::lines::{Lines, OutputBroken};
use crate::status::ExitStatus;

/// The version of this program, as its release names it.
const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Prints `ceyx <version>`, the only line of the command.
///
/// # Errors
///
/// [`OutputBroken`] when the line cannot be written.
pub(crate) fn version(lines: &mut Lines<'_>) -> Result<ExitStatus, OutputBroken> {
    lines.text(&format!("ceyx {VERSION}\n"))?;
    Ok(ExitStatus::Passed)
}
