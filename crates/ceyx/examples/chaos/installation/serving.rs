//! The role `ceyx`: the commands of the composition root (8.7) with the clock the program moves
//! and the invented provider.

use std::process::ExitCode;
use std::sync::Arc;

use ceyx_clock_and_randomness::{Clock, Randomness, SystemClock};
use ceyx_commands::Ports;
use ceyx_configuration::{Registry, SystemSecretSource};
use ceyx_crypto::SystemRandomness;
use ceyx_sign_in::attempt::ProviderCalls;
use ceyx_telemetry::LogLines;

use super::provider::InventedProvider;
use super::server::{StopSignal, WebServer, signal_to_stop};
use super::shifted_clock::{Shift, ShiftedClock};

/// The command whose clock is moved, by lines of its standard input.
const SERVE: &str = "serve";

/// The exit code of a server whose program ended.
const LEFT_ALONE: i32 = 3;

/// Follows the lines of the standard input that move `shift`. When the input ends, the program
/// that started the server is gone: the server stops, so that none is left behind.
fn follow(shift: &Shift) {
    let mut line = String::new();
    while std::io::stdin()
        .read_line(&mut line)
        .is_ok_and(|read| read > 0)
    {
        shift.follow(&line);
        line.clear();
    }
    std::process::exit(LEFT_ALONE);
}

/// The signal to stop of the operating system (ADM-7.14).
fn operating_system_signal() -> StopSignal {
    Box::pin(signal_to_stop())
}

/// Makes `lines` the subscriber of the process, so that the log of a server says why it did what a
/// night or a measurement found (REL-4.7).
fn install_log(lines: LogLines) {
    // It is installed once, by the one server a process serves.
    let _ = tracing::subscriber::set_global_default(lines);
}

/// Runs the command of the arguments.
pub(crate) fn ceyx() -> ExitCode {
    let shift = Shift::default();
    if std::env::args().nth(1).is_some_and(|name| name == SERVE) {
        let shift = shift.clone();
        std::thread::spawn(move || follow(&shift));
    }
    let clock: Arc<dyn Clock> = Arc::new(ShiftedClock::new(SystemClock, shift));
    let randomness: Arc<dyn Randomness> = Arc::new(SystemRandomness);
    let Ok(provider) = InventedProvider::new(Arc::clone(&clock)) else {
        return ExitCode::FAILURE;
    };
    let provider: Arc<dyn ProviderCalls> = Arc::new(provider);
    let web_server = WebServer {
        clock: Arc::clone(&clock),
        randomness: Arc::clone(&randomness),
        signal: Box::new(operating_system_signal),
        install_log,
    };
    let variable = |name: &str| std::env::var(name).ok();
    let ports = Ports {
        clock,
        randomness,
        variable: &variable,
        identity_provider: &|_| Arc::clone(&provider),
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
