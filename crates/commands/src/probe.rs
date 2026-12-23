//! `ceyx probe` (REL-4.2): whether the server that runs with the same configuration is ready, asked
//! at the address it listens on. It reads the two keys that say where and no secret, and says no
//! reason.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, within};
use ceyx_configuration::{Registry, read_listening_address};
use ceyx_http_client::ProbeClient;

use crate::lines::{Lines, OutputBroken};
use crate::status::ExitStatus;
use crate::storage_commands::Inputs;

/// How long the whole command may take, so that it ends within the 5 seconds of REL-4.2 with the
/// start and the end of its process.
const PROBE_LIMIT: Duration = Duration::from_millis(4_500);

/// Runs `ceyx probe` on the configuration at `path`: prints `passed` when the server is ready and
/// `failed` otherwise, whatever the reason, without a configuration included.
///
/// # Errors
///
/// [`OutputBroken`] when the line cannot be written.
pub(crate) fn probe(
    path: Option<&Path>,
    inputs: &Inputs<'_, '_>,
    lines: &mut Lines<'_>,
) -> Result<ExitStatus, OutputBroken> {
    let ready = path.is_some_and(|path| is_ready(path, inputs));
    lines.verdict(ready)
}

/// Whether the server of the configuration at `path` answers "ready" in time. What is still under
/// way when the time ends, a file that never answers included, is left with the process.
fn is_ready(path: &Path, inputs: &Inputs<'_, '_>) -> bool {
    let Ok(runtime) = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    else {
        return false;
    };
    let clock = Arc::clone(&inputs.ports.clock);
    let asked = ask(path.to_owned(), inputs.registry.clone(), Arc::clone(&clock));
    let ready = runtime
        .block_on(within(&*clock, PROBE_LIMIT, asked))
        .is_ok_and(|ready| ready == Some(true));
    runtime.shutdown_background();
    ready
}

/// Asks the server of the configuration at `path`, the limit of the call counted on `clock`:
/// whether it is ready, `None` when it could not be asked.
async fn ask(path: PathBuf, registry: Registry, clock: Arc<dyn Clock>) -> Option<bool> {
    let read = tokio::task::spawn_blocking(move || read_listening_address(&path, &registry));
    let address = asked_address(read.await.ok()??);
    let client = ProbeClient::new(clock).ok()?;
    Some(client.is_ready(address).await)
}

/// The address a server that listens at `listening` answers this machine at: its own, or the
/// loopback address of its family when it listens on every address.
pub(crate) fn asked_address(listening: SocketAddr) -> SocketAddr {
    let address = match listening.ip() {
        IpAddr::V4(address) if address.is_unspecified() => IpAddr::V4(Ipv4Addr::LOCALHOST),
        IpAddr::V6(address) if address.is_unspecified() => IpAddr::V6(Ipv6Addr::LOCALHOST),
        other => other,
    };
    SocketAddr::new(address, listening.port())
}
