//! The executable `ceyx`: the composition root of 8.7. It is not a module, may use every module
//! and is used by none.

mod server;

use std::process::ExitCode;
use std::sync::Arc;

use ceyx_clock_and_randomness::{Clock, Randomness, SystemClock};
use ceyx_commands::{Ports, ServerDoor};
use ceyx_configuration::{Registry, SystemSecretSource};
use ceyx_crypto::SystemRandomness;
use ceyx_http_client::HttpClient;
use ceyx_sign_in::attempt::ProviderCalls;

use server::{StopSignal, WebServer, signal_to_stop};

/// The signal to stop of the operating system (ADM-7.14).
fn operating_system_signal() -> StopSignal {
    Box::pin(signal_to_stop())
}

/// Runs the command of the arguments with the registry of this version, the real environment,
/// secrets, ports and standard output, and exits with its code (ADM-7.2). The identity provider
/// is called through the door HTTP client (SGN-2.2); `ceyx serve` hands its start to the
/// [`WebServer`] (ADM-7.13).
fn main() -> ExitCode {
    let variable = |name: &str| std::env::var(name).ok();
    let clock: Arc<dyn Clock> = Arc::new(SystemClock);
    let randomness: Arc<dyn Randomness> = Arc::new(SystemRandomness);
    let provider: Option<Arc<dyn ProviderCalls>> = HttpClient::new(Arc::clone(&clock))
        .ok()
        .map(|client| Arc::new(client) as _);
    let web_server = provider.as_ref().map(|calls| WebServer {
        clock: Arc::clone(&clock),
        randomness: Arc::clone(&randomness),
        calls: Arc::clone(calls),
        signal: Box::new(operating_system_signal),
    });
    let ports = Ports {
        clock,
        randomness,
        variable: &variable,
        identity_provider: provider.as_deref(),
        server: web_server.as_ref().map(|server| server as &dyn ServerDoor),
    };
    let status = ceyx_commands::run(
        std::env::args_os().skip(1),
        &Registry::installation_0_3_0(),
        std::env::var_os,
        &SystemSecretSource,
        &ports,
        &mut std::io::stdout().lock(),
    );
    ExitCode::from(status.code())
}
