//! The three commands of the archive in a process that may take 512 MiB, on a store of 2 GiB; both
//! are 16 times smaller in a build without optimizations.

use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

use ceyx_clock_and_randomness::SystemClock;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::Uuid;
use ceyx_crypto::{SystemRandomness, sha256};
use ceyx_storage::bundle::{Version, store_application};
use ceyx_storage::removal::CondemnedContent;
use ceyx_storage::sequence::{ContentName, StepWriter};
use ceyx_storage::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture};

use crate::installation::{configuration_of, with_secrets};

/// How many times smaller the store and the memory are in a build without optimizations, where the
/// checksums of 2 GiB take minutes: the store is as many times the memory in both.
const SMALLER: usize = if cfg!(debug_assertions) { 16 } else { 1 };

/// The memory the process may take, in KiB, as `ulimit -d` counts it: 512 MiB.
const MOST_MEMORY_KIB: usize = 512 * 1_024 / SMALLER;

/// The stack of each thread of the process, in bytes: that of the standard library, 2 MiB, as many
/// times smaller as the rest. Left as it is in a build without optimizations, a dozen of them take
/// most of the memory, and a few more on a busy machine take it all.
const STACK_BYTES: usize = 2 * 1_024 * 1_024 / SMALLER;

/// The bytes of a stored file: 2 MB, the most of one that is read back.
const FILE_BYTES: usize = 2_000_000 / SMALLER;

/// The bytes at the head of a stored file, which name it; the others are zeros.
const HEAD_BYTES: usize = 64;

/// The versions stored, each with its files.
const VERSIONS: u16 = 32;

/// The files of a version: with all the versions, 2 GiB.
const FILES: usize = 34;

/// Nothing is condemned.
struct NoneCondemned;

impl CondemnedContent for NoneCondemned {
    fn is_condemned(&self, _: &ContentName) -> Result<bool, Failure> {
        Ok(false)
    }
}

/// The files of a store in a folder, as a local folder is one: the zeros after the head of a stored
/// file take no room on the disk.
struct Files(PathBuf);

impl ObjectStore for Files {
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        Box::pin(async move {
            let path = self.0.join(name.as_str());
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            let mut file = File::create_new(path).unwrap();
            let written = if body.len() == FILE_BYTES {
                &body[..HEAD_BYTES]
            } else {
                &body
            };
            file.write_all(written).unwrap();
            file.set_len(body.len().try_into().unwrap()).unwrap();
            Ok(CreateOutcome::Created)
        })
    }

    fn read<'a>(&'a self, name: &'a ObjectName, _: u64) -> StoreFuture<'a, ReadOutcome> {
        Box::pin(async move {
            Ok(std::fs::read(self.0.join(name.as_str()))
                .map_or(ReadOutcome::Absent, ReadOutcome::Found))
        })
    }

    fn list<'a>(&'a self, prefix: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
        Box::pin(async move {
            // `bundles` alone is listed: its steps are in the one block of its folder.
            let block = format!("{prefix}000000000");
            let Ok(files) = std::fs::read_dir(self.0.join(&block)) else {
                return Ok(Vec::new());
            };
            files
                .map(|file| file.unwrap().file_name().into_string().unwrap())
                .map(|number| ObjectName::new(&format!("{block}/{number}")))
                .collect()
        })
    }

    fn delete<'a>(&'a self, _: &'a ObjectName) -> StoreFuture<'a, ()> {
        Box::pin(async { Err(Failure::internal()) })
    }
}

/// Writes a store of 2 GiB in `folder`: the browser applications of [`VERSIONS`] versions.
async fn fill(folder: &Path) {
    let store = Files(folder.to_owned());
    let writer = StepWriter {
        store: &store,
        clock: &SystemClock,
        randomness: &SystemRandomness,
        server: Uuid::parse("01938f2a-0000-7000-8000-000000000001").unwrap(),
    };
    for version in 0..VERSIONS {
        let files: Vec<(String, Vec<u8>)> = (0..FILES)
            .map(|file| {
                let mut bytes = format!("file {file} of {version}").into_bytes();
                bytes.resize(FILE_BYTES, 0);
                (format!("assets/file-{file:02}.js"), bytes)
            })
            .collect();
        store_application(&writer, &NoneCondemned, Version::new(0, 4, version), &files)
            .await
            .unwrap();
    }
}

/// The configuration of the store `folder`, written in `tests`.
fn configuration(tests: &Path, folder: &str) -> PathBuf {
    let store = tests.join(folder);
    std::fs::create_dir_all(&store).unwrap();
    let path = tests.join(format!("{folder}.toml"));
    std::fs::write(&path, configuration_of(&store)).unwrap();
    path
}

/// Runs `ceyx` with `arguments` in a process that may take [`MOST_MEMORY_KIB`], and fails unless
/// it passes.
fn ceyx(arguments: &[&str], paths: &[(&str, &Path)]) {
    let limited = format!("ulimit -d {MOST_MEMORY_KIB} && exec \"$0\" \"$@\"");
    let mut command = Command::new("sh");
    command.args(["-c", &limited, env!("CARGO_BIN_EXE_ceyx")]);
    command.args(arguments);
    for (option, path) in paths {
        command.arg(option).arg(path);
    }
    if cfg!(debug_assertions) {
        command.env("RUST_MIN_STACK", STACK_BYTES.to_string());
    }
    let output = with_secrets(&mut command).output().unwrap();
    let text = String::from_utf8(output.stdout).unwrap();
    assert_eq!(output.status.code(), Some(0), "{arguments:?}: {text}");
}

/// The SHA-256 of each piece of the file `path`, and its length.
fn pieces_of(path: &Path) -> (Vec<[u8; 32]>, u64) {
    let mut file = File::open(path).unwrap();
    let length = file.metadata().unwrap().len();
    let mut pieces = Vec::new();
    loop {
        let mut piece = Vec::new();
        let read = (&mut file).take(16_000_000).read_to_end(&mut piece);
        if read.unwrap() == 0 {
            return (pieces, length);
        }
        pieces.push(sha256(&piece));
    }
}

#[tokio::test]
async fn sto_11_17_test_case_50_a_store_of_2_gib_is_backed_up_checked_and_restored_in_512_mib() {
    let tests = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("ceyx-large-store");
    let _ = std::fs::remove_dir_all(&tests);
    let source = configuration(&tests, "source");
    fill(&tests.join("source")).await;
    let archive = tests.join("first.zip");
    ceyx(
        &["backup"],
        &[("--config", &source), ("--archive", &archive)],
    );
    let first = pieces_of(&archive);
    let bytes = 4 * 1_024 * u64::try_from(MOST_MEMORY_KIB).unwrap();
    assert!(first.1 > bytes, "{} bytes, not {bytes}", first.1);
    ceyx(&["backup", "verify"], &[("--archive", &archive)]);

    let target = configuration(&tests, "target");
    let paths: [(&str, &Path); 2] = [("--config", &target), ("--archive", &archive)];
    ceyx(&["restore", "--confirm"], &paths);
    std::fs::remove_file(&archive).unwrap();
    ceyx(&["storage", "check"], &[("--config", &target)]);
    let again = tests.join("again.zip");
    ceyx(&["backup"], &[("--config", &target), ("--archive", &again)]);
    assert_eq!(pieces_of(&again), first, "the same archive");
    std::fs::remove_dir_all(&tests).unwrap();
}
