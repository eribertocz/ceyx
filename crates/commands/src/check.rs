//! `ceyx check`: its steps `configuration` and `secrets`, then the storage steps, then the
//! steps of 0.2.0, `identity.discovery` and `brand`, and those of 0.5.0, `accipiter.version` and
//! `accipiter.ready`, each needing only `configuration` (ADM-2.3, CFG-1.6).

mod accipiter;
mod brand;
mod client_key;
mod compatibility;
mod identity;

use std::path::Path;

use ceyx_configuration::{
    Configuration, Finding, SecretSource, Secrets, effective_text, read_file, read_secrets,
    read_trusted_authorities,
};
use ceyx_sign_in::attempt::ProviderCalls;
use ceyx_storage::store::{FolderUse, named_store};

pub use compatibility::is_accipiter_supported;
pub(crate) use identity::IdentityOutcome;

use crate::lines::{LastLine, Lines, OutputBroken, Step};
use crate::ports::Ports;
use crate::reach::Reach;
use crate::status::ExitStatus;
use crate::storage_commands::Inputs;
use crate::storage_steps::{run_storage_steps, skip_storage_steps};

/// The steps after `configuration`, each printing `skip` when `configuration` failed.
const AFTER_CONFIGURATION: [Step; 9] = [
    Step::Secrets,
    Step::StorageFolder,
    Step::StorageProof,
    Step::StorageClock,
    Step::StorageLayout,
    Step::IdentityDiscovery,
    Step::Brand,
    Step::AccipiterVersion,
    Step::AccipiterReady,
];

/// Runs `ceyx check` on the configuration at `path`, read, its store opened and its identity
/// provider called as `inputs` says. With `print`, the effective configuration follows the last
/// line when the step `configuration` passed.
///
/// # Errors
///
/// [`OutputBroken`] as soon as a line cannot be written; nothing more is tried.
pub(crate) fn check(
    path: &Path,
    print: bool,
    inputs: &Inputs<'_, '_>,
    lines: &mut Lines<'_>,
) -> Result<ExitStatus, OutputBroken> {
    let configuration = match read_file(path, inputs.registry) {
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
    let (read, reach) = secrets_and_reach(&configuration, inputs.secrets, inputs.ports);
    let (secrets, storage_passed) = match read {
        Ok(secrets) => {
            lines.ok(Step::Secrets)?;
            let proved = run_storage_steps(named, FolderUse::Command, &reach, lines)?;
            (Some(secrets), proved.is_some())
        }
        Err(findings) => {
            lines.problems(Step::Secrets, &findings)?;
            skip_storage_steps(&named, lines)?;
            (None, false)
        }
    };
    let provider = reach.provider();
    let identity =
        identity::identity_discovery(&configuration, secrets.as_ref(), provider.as_deref(), lines)?;
    let identity_passed = identity == IdentityOutcome::Passed;
    let brand_passed = brand::brand(&configuration, lines)?;
    let version_passed = accipiter::version(&configuration, lines)?;
    let accipiter_passed = accipiter::ready(&configuration, &reach, lines)? && version_passed;
    let status =
        lines.verdict(storage_passed && identity_passed && brand_passed && accipiter_passed)?;
    if print {
        lines.text(&effective_text(&configuration))?;
    }
    Ok(status)
}

/// The secrets of `configuration` read from `source`, or the findings of the step `secrets`; and
/// what the steps after it reach the world through with `ports`. Those steps run whether or not
/// `secrets` passed (ADM-2.3), so they trust the authorities of the configuration whenever these
/// can be read, whatever other secret failed (REL-3.3).
fn secrets_and_reach<'run, 'lookup>(
    configuration: &Configuration,
    source: &dyn SecretSource,
    ports: &'run Ports<'lookup>,
) -> (Result<Secrets, Vec<Finding>>, Reach<'run, 'lookup>) {
    let authorities = read_trusted_authorities(configuration, source).unwrap_or_default();
    let secrets =
        read_secrets(configuration, source).map_err(|refusal| refusal.findings().to_vec());
    match Reach::trusting(ports, &authorities) {
        Ok(reach) => (secrets, reach),
        Err(finding) => {
            let mut findings = secrets.err().unwrap_or_default();
            findings.push(finding);
            (Err(findings), Reach::of_the_platform(ports))
        }
    }
}

/// The step `identity.discovery` of `ceyx check`, for `ceyx serve` (ADM-7.13): runs when
/// `configuration` names an issuer and tells what it found of its entries (REL-5.7).
///
/// # Errors
///
/// [`OutputBroken`] as soon as a line cannot be written.
pub(crate) fn identity_step(
    configuration: &Configuration,
    secrets: Option<&Secrets>,
    provider: Option<&dyn ProviderCalls>,
    lines: &mut Lines<'_>,
) -> Result<IdentityOutcome, OutputBroken> {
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

/// The step `accipiter.version` of `ceyx check`, for `ceyx serve` (ADM-7.13), which starts with
/// Accipiter down and so never asks whether it is ready: runs when `configuration` writes the
/// version and tells whether it passed.
///
/// # Errors
///
/// [`OutputBroken`] as soon as a line cannot be written.
pub(crate) fn accipiter_version_step(
    configuration: &Configuration,
    lines: &mut Lines<'_>,
) -> Result<bool, OutputBroken> {
    accipiter::version(configuration, lines)
}
