//! `ceyx check`: its steps `configuration` and `secrets`, then the storage steps, then the
//! steps of 0.2.0, `identity.discovery` and `brand`, each needing only `configuration`
//! (ADM-2.3, CFG-1.6).

mod brand;
mod client_key;
mod identity;

use std::path::Path;

use ceyx_configuration::{
    Configuration, Registry, SecretSource, Secrets, effective_text, read_file, read_secrets,
};
use ceyx_sign_in::attempt::ProviderCalls;
use ceyx_storage::store::{FolderUse, named_store};

use crate::lines::{LastLine, Lines, OutputBroken, Step};
use crate::ports::Ports;
use crate::status::ExitStatus;
use crate::storage_steps::{run_storage_steps, skip_storage_steps};

/// The steps after `configuration`, each printing `skip` when `configuration` failed.
const AFTER_CONFIGURATION: [Step; 7] = [
    Step::Secrets,
    Step::StorageFolder,
    Step::StorageProof,
    Step::StorageClock,
    Step::StorageLayout,
    Step::IdentityDiscovery,
    Step::Brand,
];

/// Runs `ceyx check` on the configuration at `path`, read with `registry`, its secrets read
/// from `secrets`, its store opened and its identity provider called with `ports`. With
/// `print`, the effective configuration follows the last line when the step `configuration`
/// passed.
///
/// # Errors
///
/// [`OutputBroken`] as soon as a line cannot be written; nothing more is tried.
pub(crate) fn check(
    path: &Path,
    print: bool,
    registry: &Registry,
    secrets: &dyn SecretSource,
    ports: &Ports<'_>,
    lines: &mut Lines<'_>,
) -> Result<ExitStatus, OutputBroken> {
    let configuration = match read_file(path, registry) {
        Ok(configuration) => {
            lines.ok(Step::Configuration)?;
            configuration
        }
        Err(refusal) => {
            lines.problems(Step::Configuration, refusal.findings())?;
            for step in AFTER_CONFIGURATION {
                lines.skip(step)?;
            }
            lines.last(LastLine::Failed)?;
            return Ok(ExitStatus::Failed);
        }
    };
    let named = named_store(&configuration);
    let (read, storage_passed) = match read_secrets(&configuration, secrets) {
        Ok(read) => {
            lines.ok(Step::Secrets)?;
            (
                Some(read),
                run_storage_steps(named, FolderUse::Command, ports, lines)?.is_some(),
            )
        }
        Err(refusal) => {
            lines.problems(Step::Secrets, refusal.findings())?;
            skip_storage_steps(&named, lines)?;
            (None, false)
        }
    };
    let identity_passed = identity::identity_discovery(
        &configuration,
        read.as_ref(),
        ports.identity_provider,
        lines,
    )?;
    let brand_passed = brand::brand(&configuration, lines)?;
    let status = lines.verdict(storage_passed && identity_passed && brand_passed)?;
    if print {
        lines.text(&effective_text(&configuration))?;
    }
    Ok(status)
}

/// The step `identity.discovery` of `ceyx check`, for `ceyx serve` (ADM-7.13): runs when
/// `configuration` names an issuer and tells whether it passed.
///
/// # Errors
///
/// [`OutputBroken`] as soon as a line cannot be written.
pub(crate) fn identity_step(
    configuration: &Configuration,
    secrets: Option<&Secrets>,
    provider: Option<&dyn ProviderCalls>,
    lines: &mut Lines<'_>,
) -> Result<bool, OutputBroken> {
    identity::identity_discovery(configuration, secrets, provider, lines)
}

/// The step `brand` of `ceyx check`, for `ceyx serve` (ADM-7.13): runs when `configuration`
/// writes the table `brand` and tells whether it passed.
///
/// # Errors
///
/// [`OutputBroken`] as soon as a line cannot be written.
pub(crate) fn brand_step(
    configuration: &Configuration,
    lines: &mut Lines<'_>,
) -> Result<bool, OutputBroken> {
    brand::brand(configuration, lines)
}
