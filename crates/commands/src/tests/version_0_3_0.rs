//! A configuration of 0.3.0 over a store folder, with its secrets, and a command run on it with
//! the registry of 0.3.0.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ceyx_clock_and_randomness::Clock;
use ceyx_configuration::Registry;

use super::serve::{CONFIGURED_KEYS, configuration_text, secrets};
use super::{Outcome, file, ports, run, words};

/// An invented Ed25519 key in PKCS #8, as PEM: the key of `keys.signing`.
pub(super) const SIGNING_KEY: &str = "-----BEGIN PRIVATE KEY-----\n\
                                      MC4CAQAwBQYDK2VwBCIEIAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8g\n\
                                      -----END PRIVATE KEY-----\n";

/// The configuration `name` of 0.3.0 of the store folder `folder`, its secrets in variables,
/// with the lines `more` at its end.
pub(super) fn configuration_0_3_0(name: &str, folder: &Path, more: &str) -> PathBuf {
    let signing = format!("{CONFIGURED_KEYS}signing = [{{ env = \"SIGNING_KEY\" }}]\n");
    let text = configuration_text(folder, more).replace(CONFIGURED_KEYS, &signing);
    file(&format!("{name}.toml"), &text)
}

/// Runs `command --config <configuration>` with `more`, at the time of `clock`.
pub(super) fn run_0_3_0(
    command: &[&str],
    configuration: &Path,
    clock: Arc<dyn Clock>,
    more: &[&str],
) -> Outcome {
    let mut arguments = words(command);
    arguments.push(OsString::from("--config"));
    arguments.push(configuration.as_os_str().to_owned());
    arguments.extend(more.iter().map(OsString::from));
    let mut source = secrets();
    source
        .variables
        .insert("SIGNING_KEY".to_owned(), SIGNING_KEY.to_owned());
    let mut output = Vec::new();
    let no_variable = |_: &str| None;
    let mut ports = ports(&no_variable);
    ports.clock = clock;
    let status = run(
        arguments,
        &Registry::installation_0_3_0(),
        |_: &str| None,
        &source,
        &ports,
        &mut output,
    );
    Outcome {
        status,
        output: String::from_utf8(output).unwrap(),
    }
}
