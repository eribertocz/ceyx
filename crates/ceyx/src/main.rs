//! The executable `ceyx`: the composition root of 8.7. It is not a module, may use every module
//! and is used by none.

mod server;

use std::panic::Location;
use std::process::ExitCode;
use std::sync::Arc;

use ceyx_clock_and_randomness::{Clock, Randomness, SystemClock};
use ceyx_commands::Ports;
use ceyx_configuration::{Registry, SystemSecretSource};
use ceyx_crypto::SystemRandomness;
use ceyx_telemetry::{LineSink, LogLines, StandardOutput, panic_line};

use server::{StopSignal, WebServer, signal_to_stop};

/// The signal to stop of the operating system (ADM-7.14).
fn operating_system_signal() -> StopSignal {
    Box::pin(signal_to_stop())
}

/// The first word of `ceyx serve`, whose every line is a record of the technical log (REL-4.7).
const SERVE: &str = "serve";

/// Makes `lines` the subscriber of the process.
fn install_log(lines: LogLines) {
    // It is installed once, by the one server a process serves.
    let _ = tracing::subscriber::set_global_default(lines);
}

/// Writes each panic of the process as one record on standard output, in place of the text of the
/// standard library on standard error (REL-4.7).
fn write_panics_as_records(clock: &Arc<dyn Clock>) {
    let clock = Arc::clone(clock);
    std::panic::set_hook(Box::new(move |panic| {
        let place = panic.location();
        StandardOutput.write_line(&panic_line(
            clock.wall_time(),
            place.map(Location::file),
            place.map(Location::line),
        ));
    }));
}

/// Runs the command of the arguments with the registry of this version, the real environment,
/// secrets, ports and standard output, and exits with its code (ADM-7.2). The identity provider
/// is called through the door HTTP client (SGN-2.2); `ceyx serve` hands its start to the
/// [`WebServer`] (ADM-7.13).
fn main() -> ExitCode {
    let variable = |name: &str| std::env::var(name).ok();
    let clock: Arc<dyn Clock> = Arc::new(SystemClock);
    let randomness: Arc<dyn Randomness> = Arc::new(SystemRandomness);
    if std::env::args_os()
        .nth(1)
        .is_some_and(|first| first == SERVE)
    {
        write_panics_as_records(&clock);
    }
    let web_server = WebServer {
        clock: Arc::clone(&clock),
        randomness: Arc::clone(&randomness),
        signal: Box::new(operating_system_signal),
        install_log,
    };
    let ports = Ports {
        clock,
        randomness,
        variable: &variable,
        identity_provider: &|client| Arc::new(client),
        server: Some(&web_server),
    };
    let status = ceyx_commands::run(
        std::env::args_os().skip(1),
        &Registry::installation_0_4_0(),
        std::env::var_os,
        &SystemSecretSource,
        &ports,
        &mut std::io::stdout(),
    );
    ExitCode::from(status.code())
}
