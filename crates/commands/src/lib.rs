//! Commands (8.5, number 35): the commands of the administrator.
//!
//! [`run`] runs one command from its inputs: the arguments after the program name, the
//! registry of keys, a lookup of environment variables, the source of secrets, the [`Ports`]
//! (the clock, the randomness, the variables the store reads and the calls to the identity
//! provider) and standard output. It prints the lines of ADM-7.6 and gives the [`ExitStatus`]
//! of ADM-7.2.
//!
//! The commands of this version are those of the table of `arguments`, a closed list: `serve`
//! with the steps of `check`, its folder locked, then `brand.store`, `server.register` and
//! `server.listen`, after which it hands its start to the [`ServerDoor`] of [`Ports`] and
//! serves until the signal to stop (ADM-7.13, ADM-7.14); `check`
//! with its steps `configuration`, `secrets`, `storage.folder`, `storage.proof`,
//! `storage.clock`, `storage.layout`, `identity.discovery` and `brand` (ADM-2.3), the
//! provider called through the port of [`Ports`]; `schema`, the schemas of this version
//! embedded at build time with the schema of the registry (ADM-7.7); `storage check` with its
//! steps `configuration`, `secrets`, `storage.folder` or `storage.credentials`,
//! `storage.contents`, `storage.sequences` and, with `--repair`, `storage.repair` (ADM-7.9);
//! `storage rollback`, refused in this version after `storage.layout` (ADM-7.10); `backup`
//! (ADM-7.11); `restore` (ADM-7.12); `activity verify`, which gives each problem the Activity
//! log finds the name of its object (ADM-7.15); and `storage clean`, one cleaning turn of
//! Maintenance (ADM-7.16); `version` (REL-4.1); `probe`, which asks a running server whether it is
//! ready (REL-4.2); and `backup verify`, which checks an archive by itself (REL-4.4). Every command reads its store on one runtime of the
//! current thread, a local folder without the lock but for `serve`. Every other command of ADM-7.1 enters
//! that table with the issue that brings it; until then it is refused as a command not in
//! ADM-7.1 (ADM-7.5).

mod activity;
mod arguments;
mod backup_verify;
mod calendar;
mod check;
mod clean;
mod configuration_steps;
mod layout_commands;
mod layout_step;
mod lines;
mod opened_store;
mod pem;
mod ports;
mod probe;
mod reach;
mod restore_steps;
mod runtime;
mod schema;
mod serve;
mod status;
mod storage_check;
mod storage_commands;
mod storage_steps;
mod store_check_steps;
mod version;

use std::ffi::OsString;
use std::io::Write;

use ceyx_configuration::{Registry, SecretSource};

use crate::arguments::{Invocation, read_arguments};
use crate::lines::{Lines, OutputBroken};
use crate::storage_commands::Inputs;

pub use check::is_accipiter_supported;
pub use clean::RemovedDays;
pub use ports::{Ports, ProviderDoor, ServerDoor, ServingFuture, StartedServer};
pub use status::ExitStatus;

/// The first word of `ceyx serve`, whose lines are records of the technical log (REL-4.7).
const SERVE: &str = "serve";

/// Runs the command written in `arguments`, the arguments after the program name, and prints
/// its lines to `output`. The configuration is read with `registry`; `environment` gives the
/// environment variable of a name (`CEYX_CONFIG`, CFG-1.1); the secrets are read from
/// `secrets`; the store is opened with `ports`. Each line of `ceyx serve`, its arguments refused
/// included, is a record of the technical log at the time of the clock of `ports` (REL-4.7).
///
/// Arguments that are not those of ADM-7.5 print `FAIL arguments CYX_ADM_ARGUMENTS_INVALID`
/// and `not run`, before anything is read. When `output` cannot be written, the command stops
/// at once with [`ExitStatus::CouldNotRun`] (ADM-7.6).
pub fn run(
    arguments: impl IntoIterator<Item = OsString>,
    registry: &Registry,
    environment: impl Fn(&'static str) -> Option<OsString>,
    secrets: &dyn SecretSource,
    ports: &Ports<'_>,
    output: &mut dyn Write,
) -> ExitStatus {
    let mut arguments = arguments.into_iter().peekable();
    let is_serve = arguments.peek().is_some_and(|first| first == SERVE);
    let mut lines = if is_serve {
        Lines::records(output, std::sync::Arc::clone(&ports.clock))
    } else {
        Lines::new(output)
    };
    let inputs = Inputs {
        registry,
        secrets,
        ports,
    };
    let outcome = match read_arguments(arguments, environment) {
        Ok(invocation) => run_invocation(invocation, &inputs, &mut lines),
        Err(_) => lines.arguments_invalid().map(|()| ExitStatus::CouldNotRun),
    };
    outcome
        .and_then(|status| lines.flush().map(|()| status))
        .unwrap_or(ExitStatus::CouldNotRun)
}

/// Runs the command `invocation` with `inputs`, printing its lines.
///
/// # Errors
///
/// [`OutputBroken`] as soon as a line cannot be written.
fn run_invocation(
    invocation: Invocation,
    inputs: &Inputs<'_, '_>,
    lines: &mut Lines<'_>,
) -> Result<ExitStatus, OutputBroken> {
    match invocation {
        Invocation::Serve { configuration } => serve::serve(&configuration, inputs, lines),
        Invocation::Check {
            configuration,
            print,
        } => check::check(&configuration, print, inputs, lines),
        Invocation::Schema => schema::schema(inputs.registry, lines),
        Invocation::Version => version::version(lines),
        Invocation::Probe { configuration } => {
            probe::probe(configuration.as_deref(), inputs, lines)
        }
        Invocation::StorageCheck {
            configuration,
            repair,
        } => storage_check::storage_check(&configuration, repair, inputs, lines),
        Invocation::StorageRollback { configuration } => {
            storage_commands::storage_rollback(&configuration, inputs, lines)
        }
        Invocation::Backup {
            configuration,
            archive,
        } => storage_commands::backup(&configuration, &archive, inputs, lines),
        Invocation::BackupVerify { archive } => backup_verify::backup_verify(&archive, lines),
        Invocation::Restore {
            configuration,
            archive,
            confirmation,
        } => storage_commands::restore(&configuration, &archive, confirmation, inputs, lines),
        Invocation::ActivityVerify {
            configuration,
            days,
        } => activity::activity_verify(&configuration, days, inputs, lines),
        Invocation::StorageClean { configuration } => {
            clean::storage_clean(&configuration, inputs, lines)
        }
    }
}

#[cfg(test)]
mod tests;
