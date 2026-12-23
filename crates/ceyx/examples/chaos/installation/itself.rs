//! The roles of the executable of a program: the program itself, which trusts the invented
//! authority of the servers, and `ceyx`, which it runs as processes of their own.

use std::process::{Command, ExitCode};

/// The variable that says the process is `ceyx`.
const CHILD: &str = "CEYX_MEASURED_ROLE";

/// Its value.
const CEYX: &str = "ceyx";

/// The variable the door HTTP client reads the authorities it trusts from.
const TRUSTED: &str = "SSL_CERT_FILE";

/// The invented authority that signed the certificate of the servers.
const AUTHORITY: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/examples/chaos/installation/invented/authority.pem"
);

/// The exit code of a program that could not run itself.
const CANNOT_RUN: u8 = 2;

/// Runs `ceyx` when the process is one, or `program` once the process trusts the authority: a
/// process cannot change what it trusts, so it runs itself again with it.
pub(crate) fn as_role(program: impl FnOnce() -> ExitCode) -> ExitCode {
    let role = std::env::var(CHILD).unwrap_or_default();
    if role == CEYX {
        return super::serving::ceyx();
    }
    if role.is_empty() && std::env::var_os(TRUSTED).is_some_and(|trusted| trusted == AUTHORITY) {
        return program();
    }
    let run = std::env::current_exe().and_then(|executable| {
        Command::new(executable)
            .args(std::env::args_os().skip(1))
            .env(TRUSTED, AUTHORITY)
            .status()
    });
    let code = run.ok().and_then(|status| status.code());
    ExitCode::from(
        code.and_then(|code| u8::try_from(code).ok())
            .unwrap_or(CANNOT_RUN),
    )
}

/// The command that runs this executable as `ceyx`, with the secrets of the installation.
///
/// # Errors
///
/// The error of the operating system that hides the path of the executable.
pub(crate) fn ceyx() -> std::io::Result<Command> {
    let mut command = Command::new(std::env::current_exe()?);
    command
        .env(CHILD, CEYX)
        .envs(super::configuration::SECRETS)
        .env_remove("CEYX_CONFIG");
    Ok(command)
}
