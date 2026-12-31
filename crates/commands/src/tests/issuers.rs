//! The step `identity.discovery` over several issuer entries (REL-5.7): one problem for each that
//! fails, `ceyx check` failed by any, and `ceyx serve` that goes on while one passed and the others
//! are only unavailable. The providers are fakes: no test reaches the network.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use ceyx_configuration::Registry;
use ceyx_contracts::error::Failure;
use ceyx_sign_in::attempt::{ProviderCalls, ProviderFuture, ProviderReply, ProviderRequest};

use super::serve::{ACCIPITER_DOWN, configuration_text, secrets};
use super::{MemorySource, file, messages, ports, store_folder};
use crate::{ExitStatus, ServerDoor, ServingFuture, StartedServer, run};

/// The issuers of the three entries of the tests.
const ISSUERS: [&str; 3] = [
    "https://issuer.example",
    "https://partner.example",
    "https://third.example",
];

/// Providers that answer a valid discovery document each, but those that are down, with `more` in
/// that of the third.
struct Providers {
    /// The places of those that are down.
    down: Vec<usize>,
    /// The members added to the document of the third.
    more: &'static str,
}

impl ProviderCalls for Providers {
    fn call(&self, request: ProviderRequest) -> ProviderFuture<'_> {
        let place = ISSUERS
            .iter()
            .position(|issuer| request.address.starts_with(issuer))
            .unwrap();
        let (issuer, status) = (
            ISSUERS[place],
            if self.down.contains(&place) { 503 } else { 200 },
        );
        let more = if place == 2 { self.more } else { "" };
        let body = format!(
            "{{\"issuer\":\"{issuer}\",\"authorization_endpoint\":\"{issuer}/authorize\",\
             \"token_endpoint\":\"{issuer}/token\",\"jwks_uri\":\"{issuer}/keys\"{more}}}"
        );
        Box::pin(async move {
            Ok(Ok(ProviderReply {
                status,
                body: body.into_bytes(),
            }))
        })
    }
}

/// A server that stops at once.
struct Door;

impl ServerDoor for Door {
    fn start(&self, _: StartedServer) -> Result<ServingFuture<'_>, Failure> {
        Ok(Box::pin(std::future::ready(())))
    }
}

/// The configuration `name` with the three entries, the third proved by a client key.
fn configuration(name: &str) -> PathBuf {
    let entry = |id: &str, issuer: &str, proof: &str| {
        format!(
            "[[identity.issuers]]\nid = \"{id}\"\nissuer = \"{issuer}\"\nclient_id = \"ceyx\"\n\
             {proof} = {{ env = \"{}\" }}\n\n",
            if proof == "client_key" {
                "SIGNING_PEM"
            } else {
                "CLIENT_SECRET"
            }
        )
    };
    let more =
        entry("partner", ISSUERS[1], "client_secret") + &entry("third", ISSUERS[2], "client_key");
    let text = configuration_text(&store_folder(name), &format!("\n{more}"));
    file(&format!("{name}.toml"), &text)
}

/// The secrets of the three entries.
fn all_secrets() -> MemorySource {
    let mut source = secrets();
    let key = "-----BEGIN PRIVATE KEY-----\n\
               MC4CAQAwBQYDK2VwBCIEIAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8g\n\
               -----END PRIVATE KEY-----\n";
    source
        .variables
        .insert("SIGNING_PEM".to_owned(), key.to_owned());
    source
}

/// Runs `ceyx <command>` on the configuration at `path` with `providers`: the lines from
/// `identity.discovery` on, those of `serve` the messages of its records (REL-4.7), and the status.
fn run_on(command: &str, path: &Path, providers: Providers) -> (String, ExitStatus) {
    let no_variable = |_: &str| None;
    let mut ports = ports(&no_variable);
    let providers: Arc<dyn ProviderCalls> = Arc::new(providers);
    let given = move |_: ceyx_http_client::HttpClient| Arc::clone(&providers);
    ports.identity_provider = &given;
    ports.server = Some(&Door);
    let mut output = Vec::new();
    let status = run(
        [command.into(), "--config".into(), path.into()],
        &Registry::installation_0_4_0(),
        |_: &str| None,
        &all_secrets(),
        &ports,
        &mut output,
    );
    let output = String::from_utf8(output).unwrap();
    let output = if command == "serve" {
        messages(&output)
    } else {
        output
    };
    let Some((_, lines)) = output.split_once("ok storage.layout\n") else {
        panic!("{output}");
    };
    (lines.to_owned(), status)
}

/// The line of the entry `place` that is down.
fn down(place: usize) -> String {
    format!(
        "FAIL identity.discovery CYX_SIGN_PROVIDER_UNAVAILABLE /identity/issuers/{place}/issuer\n"
    )
}

#[test]
fn rel_5_7_every_entry_is_read_and_the_step_passes_once() {
    let path = configuration("issuers-all");
    let all = || Providers {
        down: Vec::new(),
        more: "",
    };
    let (output, status) = run_on("check", &path, all());
    let expected = format!("ok identity.discovery\n{ACCIPITER_DOWN}failed\n");
    assert_eq!(output, expected);
    assert_eq!(status, ExitStatus::Failed);
}

#[test]
fn rel_5_7_test_case_28_check_fails_and_serve_goes_on_while_one_entry_passes() {
    for (name, places) in [("issuers-second", vec![1]), ("issuers-others", vec![0, 2])] {
        let lines: String = places.iter().map(|place| down(*place)).collect();
        let providers = || Providers {
            down: places.clone(),
            more: "",
        };
        let (output, status) = run_on("check", &configuration(name), providers());
        assert_eq!(output, format!("{lines}{ACCIPITER_DOWN}failed\n"));
        assert_eq!(status, ExitStatus::Failed);
        let (output, status) = run_on("serve", &configuration(name), providers());
        assert_eq!(
            output,
            format!("{lines}ok server.register\nok server.listen\npassed\n")
        );
        assert_eq!(status, ExitStatus::Passed);
    }
}

#[test]
fn rel_5_7_test_case_28_serve_does_not_start_with_every_entry_down_or_one_failed_otherwise() {
    let skipped = "skip server.register\nskip server.listen\nfailed\n";
    let none = Providers {
        down: vec![0, 1, 2],
        more: "",
    };
    let (output, status) = run_on("serve", &configuration("issuers-none"), none);
    assert_eq!(
        output,
        format!("{}{}{}{skipped}", down(0), down(1), down(2))
    );
    assert_eq!(status, ExitStatus::Failed);
    let wrong = Providers {
        down: vec![1],
        more: ",\"token_endpoint_auth_signing_alg_values_supported\":[\"RS256\"]",
    };
    let (output, status) = run_on("serve", &configuration("issuers-wrong"), wrong);
    let key = "FAIL identity.discovery CYX_ADM_CONFIG_INVALID /identity/issuers/2/client_key \
               accepted RS256\n";
    assert_eq!(output, format!("{}{key}{skipped}", down(1)));
    assert_eq!(status, ExitStatus::Failed);
}
