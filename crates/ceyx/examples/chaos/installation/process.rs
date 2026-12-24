//! A server of the installation as a process, and the commands of `ceyx` that end.

use std::fs::File;
use std::io::Write;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};

use super::itself::ceyx;
use super::role::ceyx_of;
use super::shifted_clock::Shift;

/// A running server.
pub(crate) struct ServerProcess {
    /// The process.
    child: Child,
    /// Its standard input, which moves its clock and ends with the program.
    input: ChildStdin,
}

impl ServerProcess {
    /// Starts `ceyx serve` of this executable on the configuration at `configuration`, writing
    /// what it prints at the end of `log`.
    ///
    /// # Errors
    ///
    /// The error of the operating system.
    pub(crate) fn start(configuration: &Path, log: &Path) -> std::io::Result<Self> {
        Self::serve(ceyx()?, configuration, log)
    }

    /// The same of `executable`, the program of another commit (PRF-8.3).
    ///
    /// # Errors
    ///
    /// The error of the operating system.
    pub(crate) fn start_of(
        executable: &Path,
        configuration: &Path,
        log: &Path,
    ) -> std::io::Result<Self> {
        Self::serve(ceyx_of(executable), configuration, log)
    }

    /// Starts the server of `ceyx`.
    fn serve(mut ceyx: Command, configuration: &Path, log: &Path) -> std::io::Result<Self> {
        let output = File::options().create(true).append(true).open(log)?;
        let errors = output.try_clone()?;
        let mut child = ceyx
            .arg("serve")
            .arg("--config")
            .arg(configuration)
            .stdin(Stdio::piped())
            .stdout(output)
            .stderr(errors)
            .spawn()?;
        let input = child.stdin.take().ok_or(std::io::ErrorKind::BrokenPipe)?;
        Ok(Self { child, input })
    }

    /// Whether the process still runs.
    pub(crate) fn is_running(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }

    /// Moves its clock to `milliseconds` ahead of the right time.
    pub(crate) fn move_clock(&mut self, milliseconds: i64) {
        // A server that ended has no clock to move.
        let _ = self.input.write_all(Shift::line(milliseconds).as_bytes());
    }

    /// Kills it without a warning (`SIGKILL`), and waits until it is gone.
    pub(crate) fn kill(&mut self) {
        // One that ended by itself is gone already.
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Drop for ServerProcess {
    fn drop(&mut self) {
        self.kill();
    }
}

/// Runs the command of `arguments` on the configuration at `configuration` and answers whether
/// it passed (ADM-7.2), with what it printed.
///
/// # Errors
///
/// The error of the operating system.
pub(crate) fn run_to_end(
    arguments: &[&str],
    configuration: &Path,
) -> std::io::Result<(bool, String)> {
    let output = ceyx()?
        .args(arguments)
        .arg("--config")
        .arg(configuration)
        .stdin(Stdio::null())
        .output()?;
    let printed = String::from_utf8_lossy(&output.stdout).into_owned();
    Ok((output.status.success(), printed))
}

/// A port of the loopback address that is free now.
///
/// # Errors
///
/// The error of the operating system.
pub(crate) fn free_port() -> std::io::Result<u16> {
    Ok(TcpListener::bind("127.0.0.1:0")?.local_addr()?.port())
}

/// Writes `text` as the configuration `name` in `folder`, and gives its path.
///
/// # Errors
///
/// The error of the operating system.
pub(crate) fn write_configuration(
    folder: &Path,
    name: &str,
    text: &str,
) -> std::io::Result<PathBuf> {
    let path = folder.join(name);
    std::fs::write(&path, text)?;
    Ok(path)
}
