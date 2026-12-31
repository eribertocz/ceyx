//! The tests of the commands, on test registries built here (issue #155).

mod accipiter;
mod activity;
mod arguments;
mod backup;
mod brand;
mod brand_files;
mod check;
mod clean;
mod delivery;
mod delivery_commands;
mod identity;
mod issuers;
mod layout;
mod lines;
mod restore;
mod rollback;
mod schema;
mod serve;
mod storage;
mod storage_check;
mod store_cases;
mod version_0_4_0;

use std::cell::Cell;
use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ceyx_clock_and_randomness::{ManualClock, Randomness, ScriptedRandomness, WallTime};
use ceyx_configuration::{KeyDefault, KeyPath, KeySpec, Registry, SecretSource, ValueKind};
use ceyx_http_client::{HttpClient, OutboundFailure};
use ceyx_sign_in::attempt::{ProviderCalls, ProviderFuture, ProviderRequest};

use crate::{ExitStatus, Ports, run};

/// The key `path`.
fn key(path: &str) -> KeyPath {
    KeyPath::parse(path).unwrap()
}

/// The test registry: `storage.folder`, a path; `storage.region`, a text of 1 to 63
/// characters; `observability.traces`, a boolean; `identity.client_secret`, a secret.
fn registry() -> Registry {
    Registry::new(
        vec![
            KeySpec {
                path: key("storage.folder"),
                kind: ValueKind::Path,
                default: KeyDefault::Optional,
            },
            KeySpec {
                path: key("storage.region"),
                kind: ValueKind::Text { least: 1, most: 63 },
                default: KeyDefault::Optional,
            },
            KeySpec {
                path: key("observability.traces"),
                kind: ValueKind::Boolean,
                default: KeyDefault::Optional,
            },
            KeySpec {
                path: key("identity.client_secret"),
                kind: ValueKind::Secret,
                default: KeyDefault::Optional,
            },
        ],
        Vec::new(),
    )
    .unwrap()
}

/// The test registry of the steps of 0.2.0: `storage.folder`; `identity.issuers`, a list of 1 to
/// 8 issuer entries; `brand.logo_light` and
/// `brand.logo_dark`, paths; `brand.name`, a text; `brand.typeface`, a list of 2 to 4 paths.
fn registry_0_2_0() -> Registry {
    let optional = |path: &str, kind| KeySpec {
        path: key(path),
        kind,
        default: KeyDefault::Optional,
    };
    Registry::new(
        vec![
            optional("brand.logo_dark", ValueKind::Path),
            optional("brand.logo_light", ValueKind::Path),
            optional("brand.name", ValueKind::Text { least: 1, most: 64 }),
            optional(
                "brand.typeface",
                ValueKind::List {
                    item: Box::new(ValueKind::Path),
                    least: 2,
                    most: 4,
                },
            ),
            optional(
                "identity.issuers",
                ValueKind::List {
                    item: Box::new(ValueKind::IssuerEntry),
                    least: 1,
                    most: 8,
                },
            ),
            optional("storage.folder", ValueKind::Path),
        ],
        Vec::new(),
    )
    .unwrap()
}

/// A source of secrets held in memory that counts how often it is read.
#[derive(Default)]
struct MemorySource {
    /// The environment variables, by name.
    variables: BTreeMap<String, String>,
    /// How many reads were asked.
    reads: Cell<usize>,
}

impl MemorySource {
    /// The source holding the variable `name` with `value`.
    fn with_variable(name: &str, value: &str) -> Self {
        Self {
            variables: BTreeMap::from([(name.to_owned(), value.to_owned())]),
            reads: Cell::new(0),
        }
    }
}

impl SecretSource for MemorySource {
    fn read_file(&self, _path: &Path) -> Option<Vec<u8>> {
        self.reads.set(self.reads.get() + 1);
        None
    }

    fn read_variable(&self, name: &str) -> Option<String> {
        self.reads.set(self.reads.get() + 1);
        self.variables.get(name).cloned()
    }
}

/// A writer whose every write fails, counting how often it was asked.
#[derive(Default)]
struct BrokenOutput {
    /// How many writes were asked.
    writes: usize,
}

impl Write for BrokenOutput {
    fn write(&mut self, _buffer: &[u8]) -> io::Result<usize> {
        self.writes += 1;
        Err(io::Error::other("broken"))
    }

    fn flush(&mut self) -> io::Result<()> {
        Err(io::Error::other("broken"))
    }
}

/// Writes `contents` to the file `name` of the folder of these tests, and gives its path.
fn file(name: &str, contents: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("ceyx-commands-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let path = folder.join(name);
    std::fs::write(&path, contents).unwrap();
    path
}

/// Makes the empty folder `name` of the folder of these tests, for a store, and gives its path.
fn store_folder(name: &str) -> PathBuf {
    let folder = std::env::temp_dir()
        .join(format!("ceyx-commands-{}", std::process::id()))
        .join(name);
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    folder
}

/// The line `folder = '<path>'` of the table `storage`, for a new store folder `name`.
fn folder_line(name: &str) -> String {
    format!("folder = '{}'\n", store_folder(name).display())
}

/// The lines of the storage steps of a local folder that pass.
const FOLDER_PASSES: &str = "ok storage.folder\nok storage.proof\nok storage.layout\n";

/// The randomness of the tests: a fixed script of bytes.
fn randomness() -> Arc<dyn Randomness> {
    let bytes = (0..16_384_u32)
        .map(|index| u8::try_from(index % 251).unwrap())
        .collect();
    Arc::new(ScriptedRandomness::new(bytes))
}

/// The time of the clock of the commands in the tests, in nanoseconds since 1970.
const START_NANOSECONDS: i128 = 1_796_893_200_000_000_000;

/// The ports of the tests: a manual clock, the scripted randomness and `variable`, with a
/// provider that answers nothing and no server.
fn ports(variable: &dyn Fn(&str) -> Option<String>) -> Ports<'_> {
    Ports {
        clock: Arc::new(ManualClock::new(WallTime::from_unix_nanoseconds(
            START_NANOSECONDS,
        ))),
        randomness: randomness(),
        variable,
        identity_provider: &|_| Arc::new(NoProvider),
        server: None,
    }
}

/// A provider no test asks: each request ends as one nothing answers.
struct NoProvider;

impl ProviderCalls for NoProvider {
    fn call(&self, _request: ProviderRequest) -> ProviderFuture<'_> {
        Box::pin(async { Ok(Err(OutboundFailure::Unreachable)) })
    }
}

/// What one run gave: its exit status and what it wrote.
struct Outcome {
    /// The exit status.
    status: ExitStatus,
    /// The bytes written to standard output, as text.
    output: String,
}

/// Runs the command `arguments` with `registry`, the variable `CEYX_CONFIG` set to
/// `ceyx_config` when given, and `source`; the store reads no variable.
fn run_with(
    arguments: &[OsString],
    registry: &Registry,
    ceyx_config: Option<&OsString>,
    source: &MemorySource,
) -> Outcome {
    run_with_variables(arguments, registry, ceyx_config, source, &|_: &str| None)
}

/// [`run_with`], the store reading its variables through `variable`.
fn run_with_variables(
    arguments: &[OsString],
    registry: &Registry,
    ceyx_config: Option<&OsString>,
    source: &MemorySource,
    variable: &dyn Fn(&str) -> Option<String>,
) -> Outcome {
    let mut output = Vec::new();
    let status = run(
        arguments.iter().cloned(),
        registry,
        |name: &str| {
            (name == "CEYX_CONFIG")
                .then(|| ceyx_config.cloned())
                .flatten()
        },
        source,
        &ports(variable),
        &mut output,
    );
    Outcome {
        status,
        output: String::from_utf8(output).unwrap(),
    }
}

/// Runs `ceyx check --config <path>` with `registry` and `source`, its calls to the identity
/// provider made by `provider`.
fn run_check_with_provider(
    path: &Path,
    registry: &Registry,
    source: &MemorySource,
    provider: &Arc<dyn ProviderCalls>,
) -> Outcome {
    let mut output = Vec::new();
    let no_variable = |_: &str| None;
    let mut ports = ports(&no_variable);
    let provider = Arc::clone(provider);
    let door = move |_: HttpClient| Arc::clone(&provider);
    ports.identity_provider = &door;
    let status = run(
        check_arguments(path, &[]),
        registry,
        |_: &str| None,
        source,
        &ports,
        &mut output,
    );
    Outcome {
        status,
        output: String::from_utf8(output).unwrap(),
    }
}

/// The arguments `words`.
fn words(words: &[&str]) -> Vec<OsString> {
    words.iter().map(OsString::from).collect()
}

/// The arguments `ceyx check --config <path>` followed by `more`.
fn check_arguments(path: &Path, more: &[&str]) -> Vec<OsString> {
    let mut arguments = words(&["check", "--config"]);
    arguments.push(path.as_os_str().to_owned());
    arguments.extend(words(more));
    arguments
}

/// A new store folder `name` and the configuration that names it.
fn folder_store(name: &str) -> (PathBuf, PathBuf) {
    let folder = store_folder(name);
    let text = format!("[storage]\nfolder = '{}'\n", folder.display());
    let configuration = file(&format!("{name}.toml"), &text);
    (folder, configuration)
}

/// The arguments `command`, then `--config <configuration>`, then `more`.
fn command_arguments(command: &[&str], configuration: &Path, more: &[&OsStr]) -> Vec<OsString> {
    let mut arguments = words(command);
    arguments.push(OsString::from("--config"));
    arguments.push(configuration.as_os_str().to_owned());
    arguments.extend(more.iter().map(|argument| (*argument).to_owned()));
    arguments
}

/// Runs `arguments` with the registry of this version and no secret.
fn run_installation(arguments: &[OsString]) -> Outcome {
    run_with(
        arguments,
        &Registry::installation(),
        None,
        &MemorySource::default(),
    )
}

/// The path of the file `name` of the folder of these tests, removed if it exists.
fn absent_file(name: &str) -> PathBuf {
    let path = file(name, "");
    std::fs::remove_file(&path).unwrap();
    path
}

/// The lines `ceyx serve` wrote as records in `output`, as the text any other command would print.
/// Each is one JSON object with `timestamp`, `level` and `message` alone, of level `error` for
/// `FAIL`, `failed` and `not run` and `info` for the rest (REL-4.7).
fn messages(output: &str) -> String {
    let mut text = String::new();
    for line in output.split_inclusive('\n') {
        let (timestamp, rest) = line
            .strip_prefix("{\"timestamp\":\"")
            .and_then(|rest| rest.split_once("\",\"level\":\""))
            .unwrap_or_else(|| panic!("{line}"));
        assert_eq!(timestamp, "2026-12-10T09:00:00.000Z", "{line}");
        let (level, rest) = rest.split_once("\",\"message\":\"").unwrap();
        let message = rest.strip_suffix("\"}\n").unwrap();
        assert!(!message.contains(['"', '\\']), "{line}");
        let failed = message.starts_with("FAIL ") || ["failed", "not run"].contains(&message);
        assert_eq!(level, if failed { "error" } else { "info" }, "{line}");
        text.push_str(message);
        text.push('\n');
    }
    text
}
