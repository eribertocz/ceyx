//! A token read from a file at each attempt (STO-4.20, STO-4.21): one final line end removed.

use std::path::Path;

use super::temporary_set::AttemptFailed;

/// The content of the file at `path`, read now, without one final `\n` or `\r\n`.
///
/// # Errors
///
/// [`AttemptFailed`] when the file is missing or cannot be read, or is not UTF-8.
pub(super) async fn read_token_file(path: &Path) -> Result<String, AttemptFailed> {
    let bytes = tokio::fs::read(path).await.map_err(|_| AttemptFailed)?;
    let text = String::from_utf8(bytes).map_err(|_| AttemptFailed)?;
    let kept = text
        .strip_suffix("\r\n")
        .or_else(|| text.strip_suffix('\n'))
        .map_or(text.len(), str::len);
    let mut token = text;
    token.truncate(kept);
    Ok(token)
}
