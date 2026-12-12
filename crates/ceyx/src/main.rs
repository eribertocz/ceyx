//! The executable `ceyx`: the composition root of 8.7. It is not a module, may use every module
//! and is used by none.

use std::process::ExitCode;

use ceyx_configuration::{Registry, SystemSecretSource};

/// Runs the command of the arguments with the real registry, environment, secrets and
/// standard output, and exits with its code (ADM-7.2).
fn main() -> ExitCode {
    let status = ceyx_commands::run(
        std::env::args_os().skip(1),
        &Registry::installation(),
        std::env::var_os,
        &SystemSecretSource,
        &mut std::io::stdout().lock(),
    );
    ExitCode::from(status.code())
}
