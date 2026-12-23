//! `ceyx serve` (ADM-7.13): the steps of `ceyx check` with their needs, `storage.folder` taking
//! the lock of its folder (STO-4.3), then `brand.store`, `server.register` and
//! `server.listen`, each needing every step before it. When `configuration` or `secrets`
//! fails, the command does not run (ADM-7.6).

mod brand_store;
mod start;

use std::path::Path;

use ceyx_storage::store::{FolderUse, named_store};

use crate::check::{brand_step, identity_step};
use crate::configuration_steps::{ReadInputs, read_inputs};
use crate::lines::{Lines, OutputBroken, Step};
use crate::status::ExitStatus;
use crate::storage_commands::Inputs;
use crate::storage_steps::run_storage_steps;

use brand_store::BRAND;

/// Runs `ceyx serve` on the configuration at `path`: when every step passed, serves until the
/// signal to stop, then prints `passed` (ADM-7.14).
///
/// # Errors
///
/// [`OutputBroken`] as soon as a line cannot be written; nothing more is tried.
pub(crate) fn serve(
    path: &Path,
    inputs: &Inputs<'_, '_>,
    lines: &mut Lines<'_>,
) -> Result<ExitStatus, OutputBroken> {
    let ReadInputs {
        configuration,
        secrets,
        reach,
    } = match read_inputs(path, inputs, lines)? {
        Ok(read) => read,
        Err(status) => return Ok(status),
    };
    let named = named_store(&configuration);
    let store = run_storage_steps(named, FolderUse::Server, &reach, lines)?;
    let provider = reach.provider();
    let identity_passed =
        identity_step(&configuration, Some(&secrets), provider.as_deref(), lines)?;
    let brand_passed = brand_step(&configuration, lines)?;
    match store {
        Some(store) if identity_passed && brand_passed => {
            let passed = start::PassedSteps {
                configuration,
                secrets,
                store,
                provider,
            };
            start::start(passed, reach.ports, lines)
        }
        _ => {
            if configuration.is_table_written(BRAND) {
                lines.skip(Step::BrandStore)?;
            }
            lines.skip(Step::ServerRegister)?;
            lines.skip(Step::ServerListen)?;
            lines.verdict(false)
        }
    }
}
