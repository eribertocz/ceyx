//! How an executable of a program is told that it is `ceyx`.

use std::path::Path;
use std::process::Command;

/// The variable that says the process is `ceyx`.
pub(crate) const CHILD: &str = "CEYX_MEASURED_ROLE";

/// Its value.
pub(crate) const CEYX: &str = "ceyx";

/// The command that runs `executable` as `ceyx`, with the secrets of the installation: this
/// program, or the same one of another commit.
pub(crate) fn ceyx_of(executable: &Path) -> Command {
    let mut command = Command::new(executable);
    command
        .env(CHILD, CEYX)
        .envs(super::configuration::SECRETS)
        .env_remove("CEYX_CONFIG");
    command
}
