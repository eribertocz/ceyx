//! The tests of the commands, on test registries built here (issue #155).

mod arguments;
mod check;
mod schema;

use std::cell::Cell;
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use ceyx_configuration::{KeyDefault, KeyPath, KeySpec, Registry, SecretSource, ValueKind};

use crate::{ExitStatus, run};

/// The key `path`.
fn key(path: &str) -> KeyPath {
    KeyPath::parse(path).unwrap()
}

/// The test registry: `storage.region`, a text of 1 to 63 characters; `observability.traces`,
/// a boolean; `identity.client_secret`, a secret.
fn registry() -> Registry {
    Registry::new(
        vec![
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

/// What one run gave: its exit status and what it wrote.
struct Outcome {
    /// The exit status.
    status: ExitStatus,
    /// The bytes written to standard output, as text.
    output: String,
}

/// Runs the command `arguments` with `registry`, the variable `CEYX_CONFIG` set to
/// `ceyx_config` when given, and `source`.
fn run_with(
    arguments: &[OsString],
    registry: &Registry,
    ceyx_config: Option<&OsString>,
    source: &MemorySource,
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
