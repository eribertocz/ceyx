//! Commands (8.5, number 35): the commands of the administrator.
//!
//! [`run`] runs one command from its inputs: the arguments after the program name, the
//! registry of keys, a lookup of environment variables, the source of secrets, the [`Ports`]
//! (the clock, the randomness and the variables the store reads) and standard output. It prints the lines of ADM-7.6 and gives the [`ExitStatus`] of ADM-7.2.
//!
//! The commands of this version are those of the table of `arguments`, a closed list: `check`
//! with its steps `configuration`, `secrets`, `storage.folder`, `storage.proof` and
//! `storage.clock` (ADM-2.3); `schema`, the schemas of this version embedded at build time with
//! the schema of the registry (ADM-7.7); and `storage check` with its steps `configuration`,
//! `secrets`, `storage.folder` or `storage.credentials`, `storage.contents`,
//! `storage.sequences` and, with `--repair`, `storage.repair` (ADM-7.9). Every other
//! command of ADM-7.1 enters that table with the issue that brings it; until then it is refused
//! as a command not in ADM-7.1 (ADM-7.5).

mod arguments;
mod check;
mod configuration_steps;
mod lines;
mod opened_store;
mod ports;
mod schema;
mod status;
mod storage_check;
mod storage_steps;
mod store_check_steps;

use std::ffi::OsString;
use std::io::Write;

use ceyx_configuration::{Registry, SecretSource};

use crate::arguments::{Invocation, read_arguments};
use crate::lines::Lines;

pub use ports::Ports;
pub use status::ExitStatus;

/// Runs the command written in `arguments`, the arguments after the program name, and prints
/// its lines to `output`. The configuration is read with `registry`; `environment` gives the
/// environment variable of a name (`CEYX_CONFIG`, CFG-1.1); the secrets are read from
/// `secrets`; the store is opened with `ports`.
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
    let mut lines = Lines::new(output);
    let outcome = match read_arguments(arguments, environment) {
        Ok(Invocation::Check {
            configuration,
            print,
        }) => check::check(&configuration, print, registry, secrets, ports, &mut lines),
        Ok(Invocation::Schema) => schema::schema(registry, &mut lines),
        Ok(Invocation::StorageCheck {
            configuration,
            repair,
        }) => storage_check::storage_check(
            &configuration,
            repair,
            registry,
            secrets,
            ports,
            &mut lines,
        ),
        Err(_) => lines.arguments_invalid().map(|()| ExitStatus::CouldNotRun),
    };
    outcome
        .and_then(|status| lines.flush().map(|()| status))
        .unwrap_or(ExitStatus::CouldNotRun)
}

#[cfg(test)]
mod tests;
