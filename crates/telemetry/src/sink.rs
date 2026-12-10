//! Where finished log lines go.

use std::io::Write;

/// Receives finished log lines.
pub trait LineSink: Send + Sync {
    /// Writes one finished line, given without its line end. It never fails: a line that cannot
    /// be written is lost.
    fn write_line(&self, line: &str);
}

/// The standard output of the process.
#[derive(Clone, Copy, Debug, Default)]
pub struct StandardOutput;

impl LineSink for StandardOutput {
    /// Writes the line and one `\n` in one write on the locked standard output. A write error is
    /// ignored: no retry and no wait.
    fn write_line(&self, line: &str) {
        let mut bytes = Vec::with_capacity(line.len() + 1);
        bytes.extend_from_slice(line.as_bytes());
        bytes.push(b'\n');
        // A log line that cannot be written is lost on purpose: logging never fails a request.
        let _ = std::io::stdout().lock().write_all(&bytes);
    }
}
