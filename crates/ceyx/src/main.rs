//! The executable `ceyx`: the composition root of 8.7. It is not a module, may use every module
//! and is used by none.

use std::process::ExitCode;
use std::sync::Arc;

use ceyx_clock_and_randomness::SystemClock;
use ceyx_commands::Ports;
use ceyx_configuration::{Registry, SystemSecretSource};
use ceyx_crypto::SystemRandomness;

/// Runs the command of the arguments with the real registry, environment, secrets, ports and
/// standard output, and exits with its code (ADM-7.2).
fn main() -> ExitCode {
    let variable = |name: &str| std::env::var(name).ok();
    let ports = Ports {
        clock: Arc::new(SystemClock),
        randomness: Arc::new(SystemRandomness),
        variable: &variable,
    };
    let status = ceyx_commands::run(
        std::env::args_os().skip(1),
        &Registry::installation(),
        std::env::var_os,
        &SystemSecretSource,
        &ports,
        &mut std::io::stdout().lock(),
    );
    ExitCode::from(status.code())
}
