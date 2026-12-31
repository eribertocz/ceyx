//! `ceyx serve`: its steps and lines (ADM-7.13), its folder locked (STO-4.3), the server it
//! hands its start to, and its end after the signal to stop (ADM-7.14). The provider and the
//! server are fakes: no test reaches the network beyond the loopback address it opens.

mod brand;
mod broken;
mod pki;

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use ceyx_configuration::Registry;
use ceyx_contracts::error::Failure;
use ceyx_sign_in::attempt::{ProviderCalls, ProviderFuture, ProviderReply, ProviderRequest};
use ceyx_storage::store::{FolderUse, LocalFolder};

use super::{MemorySource, file, messages, ports, randomness, store_folder};
use crate::{ExitStatus, ServerDoor, ServingFuture, StartedServer, run};

/// The configured issuer.
const ISSUER: &str = "https://issuer.example";

/// The key of `keys.sessions`: the bytes 0x20 to 0x3f.
const SESSION_KEY: &str = "202122232425262728292a2b2c2d2e2f303132333435363738393a3b3c3d3e3f";

/// The key of `keys.signing`: that of the test vector 1 of RFC 8032, as an installer writes it
/// (REL-3.6).
const INSTALLED_KEY: &str = "9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60";

/// An address of this machine where nothing listens: that of an Accipiter that is down.
pub(super) const NO_ACCIPITER: &str = "https://127.0.0.1:1";

/// The line of `ceyx check` for [`NO_ACCIPITER`].
pub(super) const ACCIPITER_DOWN: &str =
    "FAIL accipiter.ready CYX_ADM_NEIGHBOR_UNAVAILABLE /accipiter/address\n";

/// The lines of the steps of `ceyx check` that pass on a local folder with an issuer.
const CHECK_PASSES: &str = "ok configuration\nok secrets\nok storage.folder\nok storage.proof\n\
                            ok storage.layout\nok identity.discovery\n";

/// A provider whose discovery document passes SGN-2.2.
struct Provider;

impl ProviderCalls for Provider {
    fn call(&self, _request: ProviderRequest) -> ProviderFuture<'_> {
        let body = format!(
            "{{\"issuer\":\"{ISSUER}\",\"authorization_endpoint\":\"{ISSUER}/authorize\",\
             \"token_endpoint\":\"{ISSUER}/token\",\"jwks_uri\":\"{ISSUER}/keys\"}}"
        );
        Box::pin(async move {
            Ok(Ok(ProviderReply {
                status: 200,
                body: body.into_bytes(),
            }))
        })
    }
}

/// A server that serves nothing and stops at once, keeping the feed identity and the server
/// name of each start; or a server that cannot be built.
#[derive(Default)]
struct Door {
    /// The feed identity and the `server.name` of each start.
    starts: Mutex<Vec<(String, String)>>,
    /// How many futures of the server ended.
    ended: AtomicUsize,
    /// How many of them proved the store again (STO-4.2).
    proved: AtomicUsize,
    /// Whether building the server fails.
    fails: bool,
}

impl ServerDoor for Door {
    fn start(&self, started: StartedServer) -> Result<ServingFuture<'_>, Failure> {
        if self.fails {
            return Err(Failure::internal());
        }
        let name = ceyx_configuration::KeyPath::parse("server.name")
            .and_then(|key| started.configuration.text(&key).map(str::to_owned))
            .unwrap_or_default();
        let identity = started.feed.identity().as_str().to_owned();
        self.starts.lock().unwrap().push((identity, name));
        Ok(Box::pin(async move {
            let proved = started.store.prove(&*started.proof).await;
            if proved.outcome.is_ok() {
                self.proved.fetch_add(1, Ordering::SeqCst);
            }
            drop(started);
            self.ended.fetch_add(1, Ordering::SeqCst);
        }))
    }
}

/// A port of the loopback address that is free now.
fn free_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

/// The configuration of 0.4.0 of the store folder `folder`, its secrets in variables, with
/// the lines `more` at its end.
fn configuration(name: &str, folder: &Path, more: &str) -> PathBuf {
    file(&format!("{name}.toml"), &configuration_text(folder, more))
}

/// The text of [`configuration`].
pub(super) fn configuration_text(folder: &Path, more: &str) -> String {
    format!(
        "[storage]\nfolder = '{}'\n\n\
         [server]\naddress = \"https://ceyx.example\"\nlisten_port = {}\n\
         tls_certificate = {{ env = \"TLS_CERTIFICATE\" }}\ntls_key = {{ env = \"TLS_KEY\" }}\n\n\
         [[identity.issuers]]\nid = \"people\"\nissuer = \"{ISSUER}\"\nclient_id = \"ceyx\"\n\
         client_secret = {{ env = \"CLIENT_SECRET\" }}\n\n\
         [keys]\nsessions = {{ env = \"SESSION_KEY\" }}\n\
         signing = {{ env = \"SIGNING_KEY\" }}\n\n\
         [accipiter]\naddress = \"{NO_ACCIPITER}\"\n{more}",
        folder.display(),
        free_port()
    )
}

/// The secrets of [`configuration`].
pub(super) fn secrets() -> MemorySource {
    let mut source = MemorySource::with_variable("CLIENT_SECRET", "invented-secret");
    for (name, value) in [
        ("SESSION_KEY", SESSION_KEY),
        ("TLS_CERTIFICATE", pki::CERTIFICATE),
        ("SIGNING_KEY", INSTALLED_KEY),
        ("TLS_KEY", pki::KEY),
    ] {
        source.variables.insert(name.to_owned(), value.to_owned());
    }
    source
}

/// Runs `ceyx serve --config <path>` with the registry of 0.4.0, `source`, the provider and
/// `door`; gives the messages of its records and the status.
fn serve(path: &Path, source: &MemorySource, door: Option<&Door>) -> (String, ExitStatus) {
    let mut output = Vec::new();
    let status = serve_to(path, source, door, &mut output);
    (messages(&String::from_utf8(output).unwrap()), status)
}

/// Runs `ceyx serve --config <path>` as [`serve`] does, its lines written to `output`.
fn serve_to(
    path: &Path,
    source: &MemorySource,
    door: Option<&Door>,
    output: &mut dyn std::io::Write,
) -> ExitStatus {
    let arguments = [
        OsString::from("serve"),
        OsString::from("--config"),
        path.into(),
    ];
    let no_variable = |_: &str| None;
    let mut ports = ports(&no_variable);
    ports.identity_provider = &|_| Arc::new(Provider);
    ports.server = door.map(|door| door as &dyn ServerDoor);
    run(
        arguments,
        &Registry::installation_0_4_0(),
        |_: &str| None,
        source,
        &ports,
        output,
    )
}

#[test]
fn rel_4_7_adm_7_13_every_step_passes_then_the_server_serves_and_ends_with_passed() {
    let folder = store_folder("serve-passes");
    let path = configuration("serve-passes", &folder, "");
    let door = Door::default();
    let (output, status) = serve(&path, &secrets(), Some(&door));
    assert_eq!(
        output,
        format!("{CHECK_PASSES}ok server.register\nok server.listen\npassed\n")
    );
    assert_eq!(status, ExitStatus::Passed);
    assert_eq!(door.ended.load(Ordering::SeqCst), 1);
    assert_eq!(door.proved.load(Ordering::SeqCst), 1);
    let starts = door.starts.lock().unwrap();
    assert_eq!(starts.len(), 1);
    assert_eq!(starts[0].0, starts[0].1, "server.name is the feed identity");
}

#[test]
fn adm_7_13_server_register_creates_the_step_of_the_registry() {
    let folder = store_folder("serve-registry");
    let path = configuration("serve-registry", &folder, "");
    let (_, status) = serve(&path, &secrets(), Some(&Door::default()));
    assert_eq!(status, ExitStatus::Passed);
    let registry = std::fs::read_dir(folder.join("registry")).unwrap().count();
    assert_eq!(registry, 1);
}

#[test]
fn adm_7_13_sto_4_3_test_case_17_a_second_serve_on_the_same_folder_is_refused() {
    let folder = store_folder("serve-in-use");
    let _first = LocalFolder::open(&folder, randomness(), FolderUse::Server).unwrap();
    let path = configuration("serve-in-use", &folder, "");
    let door = Door::default();
    let (output, status) = serve(&path, &secrets(), Some(&door));
    assert_eq!(
        output,
        "ok configuration\nok secrets\nFAIL storage.folder CYX_STO_FOLDER_IN_USE\n\
         skip storage.proof\nskip storage.layout\nok identity.discovery\n\
         skip server.register\nskip server.listen\nfailed\n"
    );
    assert_eq!(status, ExitStatus::Failed);
    assert_eq!(status.code(), 1);
    assert!(door.starts.lock().unwrap().is_empty());
}

#[test]
fn rel_4_7_adm_7_13_adm_7_6_a_failed_configuration_or_secret_does_not_run() {
    let folder = store_folder("serve-not-run");
    let path = file(
        "serve-not-run.toml",
        &format!("[storage]\nfolder = '{}'\n", folder.display()),
    );
    let (output, status) = serve(&path, &secrets(), Some(&Door::default()));
    assert!(
        output.starts_with("FAIL configuration CYX_ADM_CONFIG_INVALID"),
        "{output}"
    );
    assert!(output.ends_with("\nnot run\n"), "{output}");
    assert_eq!(status, ExitStatus::CouldNotRun);
    let path = configuration("serve-no-secret", &folder, "");
    let (output, status) = serve(&path, &MemorySource::default(), Some(&Door::default()));
    assert!(output.starts_with("ok configuration\nFAIL secrets CYX_ADM_SECRET_UNREADABLE"));
    assert!(output.ends_with("\nnot run\n"), "{output}");
    assert_eq!(status.code(), 2);
}

#[test]
fn adm_7_13_a_server_that_cannot_be_built_fails_server_listen() {
    let folder = store_folder("serve-no-door");
    let path = configuration("serve-no-door", &folder, "");
    let door = Door {
        fails: true,
        ..Door::default()
    };
    let (output, status) = serve(&path, &secrets(), Some(&door));
    assert_eq!(
        output,
        format!("{CHECK_PASSES}ok server.register\nFAIL server.listen CYX_INTERNAL\nfailed\n")
    );
    assert_eq!(status, ExitStatus::Failed);
    let (output, _) = serve(
        &configuration("serve-no-port", &store_folder("serve-no-port"), ""),
        &secrets(),
        None,
    );
    assert!(
        output.ends_with("FAIL server.listen CYX_INTERNAL\nfailed\n"),
        "{output}"
    );
}

#[test]
fn adm_7_13_an_address_in_use_fails_server_listen() {
    let taken = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = taken.local_addr().unwrap().port();
    let folder = store_folder("serve-address-in-use");
    let text = std::fs::read_to_string(configuration("serve-address-in-use", &folder, ""))
        .unwrap()
        .lines()
        .map(|line| {
            if line.starts_with("listen_port = ") {
                format!("listen_port = {port}")
            } else {
                line.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    let path = file("serve-address-in-use.toml", &text);
    let door = Door::default();
    let (output, status) = serve(&path, &secrets(), Some(&door));
    assert!(output.ends_with("ok server.register\nFAIL server.listen CYX_INTERNAL\nfailed\n"));
    assert_eq!(status, ExitStatus::Failed);
    assert!(door.starts.lock().unwrap().is_empty());
}
