//! `ceyx serve` from its first step to its stop, with the real clock and randomness: the lines
//! of its start, nothing while it serves, then "leaving" as the last record of its feed and
//! `passed` (ADM-7.13, ADM-7.14, ADM-8.2, ADM-8.6, STO-7.8).

use std::ffi::OsString;
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, ManualClock, Randomness, SystemClock, WallTime};
use ceyx_commands::{ExitStatus, Ports, ServerDoor, run};
use ceyx_configuration::Registry;
use ceyx_crypto::SystemRandomness;
use ceyx_storage::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture};
use tokio::sync::Notify;

use super::library::block_on;
use super::{
    built_on, configuration, configuration_text, folder, folder_store, free_port, provider, secrets,
};
use crate::server::observability::Observability;
use crate::server::stop::{Running, stop};
use crate::server::{StopSignal, WebServer};

/// How long the test waits for the server to open its address, in steps of 20 milliseconds.
const OPEN_STEPS: u32 = 500;

/// Runs `ceyx serve` on the configuration at `path` until `stop` is notified; gives the
/// messages of its records and its status.
fn serve_until(path: &Path, stop: &Arc<Notify>) -> (String, ExitStatus) {
    let clock: Arc<dyn Clock> = Arc::new(SystemClock);
    let randomness: Arc<dyn Randomness> = Arc::new(SystemRandomness);
    let signal = Arc::clone(stop);
    let server = WebServer {
        clock: Arc::clone(&clock),
        randomness: Arc::clone(&randomness),
        signal: Box::new(move || -> StopSignal {
            let signal = Arc::clone(&signal);
            Box::pin(async move { signal.notified().await })
        }),
        install_log: |_| {},
    };
    let no_variable = |_: &str| None;
    let ports = Ports {
        clock,
        randomness,
        variable: &no_variable,
        identity_provider: &|_| provider(),
        server: Some(&server as &dyn ServerDoor),
    };
    let arguments = [
        OsString::from("serve"),
        OsString::from("--config"),
        path.into(),
    ];
    let mut output = Vec::new();
    let status = run(
        arguments,
        &Registry::installation_0_4_0(),
        |_: &str| None,
        &secrets(),
        &ports,
        &mut output,
    );
    let output = String::from_utf8(output).unwrap();
    let messages = output
        .lines()
        .flat_map(|line| {
            let (_, message) = line.split_once("\"message\":\"").unwrap();
            [message.strip_suffix("\"}").unwrap(), "\n"]
        })
        .collect();
    (messages, status)
}

/// Waits until `port` of the loopback address accepts a connection.
fn wait_open(port: u16) {
    for _ in 0..OPEN_STEPS {
        if TcpStream::connect(("127.0.0.1", port)).is_ok() {
            return;
        }
        thread::sleep(Duration::from_millis(20));
    }
    panic!("the server never opened its address");
}

/// The files under `directory`, at every depth.
fn files_under(directory: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for entry in std::fs::read_dir(directory).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files.extend(files_under(&path));
        } else {
            files.push(path);
        }
    }
    files
}

/// The bytes of the last step of the only feed of the store in `folder`: its object names are
/// numbers written with leading zeros, so the last is the greatest.
fn last_feed_step(folder: &Path) -> Vec<u8> {
    let feeds = folder.join("store/feeds");
    assert_eq!(std::fs::read_dir(&feeds).unwrap().count(), 1);
    let last = files_under(&feeds).into_iter().max().unwrap();
    std::fs::read(last).unwrap()
}

#[test]
fn adm_7_14_adm_8_6_adm_8_2_test_case_19_the_signal_stops_with_leaving_then_passed() {
    let folder = folder("stopping");
    let port = free_port();
    let path = configuration(&folder, port);
    let stop = Arc::new(Notify::new());
    let serving = {
        let stop = Arc::clone(&stop);
        thread::spawn(move || serve_until(&path, &stop))
    };
    wait_open(port);
    stop.notify_one();
    let (output, status) = serving.join().unwrap();
    assert_eq!(
        output,
        "ok configuration\nok secrets\nok storage.folder\nok storage.proof\nok storage.layout\n\
         ok identity.discovery\nok server.register\nok server.listen\npassed\n"
    );
    assert_eq!(status, ExitStatus::Passed);
    assert_eq!(status.code(), 0);
    let last = String::from_utf8(last_feed_step(&folder)).unwrap();
    assert!(last.contains("\"leaving\""), "{last}");
}

/// A store that, once silent, takes every operation and answers none.
struct Silent {
    /// The store behind it.
    inner: Arc<dyn ObjectStore>,
    /// Whether it answers nothing.
    silent: AtomicBool,
}

impl Silent {
    /// Waits for ever once the store is silent.
    async fn answer(&self) {
        if self.silent.load(Ordering::SeqCst) {
            std::future::pending::<()>().await;
        }
    }
}

impl ObjectStore for Silent {
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        Box::pin(async move {
            self.answer().await;
            self.inner.create(name, body).await
        })
    }

    fn read<'a>(&'a self, name: &'a ObjectName, most: u64) -> StoreFuture<'a, ReadOutcome> {
        Box::pin(async move {
            self.answer().await;
            self.inner.read(name, most).await
        })
    }

    fn list<'a>(&'a self, prefix: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
        Box::pin(async move {
            self.answer().await;
            self.inner.list(prefix).await
        })
    }

    fn delete<'a>(&'a self, name: &'a ObjectName) -> StoreFuture<'a, ()> {
        Box::pin(async move {
            self.answer().await;
            self.inner.delete(name).await
        })
    }
}

#[test]
fn rel_4_5_a_stop_whose_store_never_answers_ends_20_seconds_after_the_drain() {
    let folder = folder("stopping-silent");
    let clock = Arc::new(ManualClock::new(WallTime::from_unix_nanoseconds(
        1_796_893_200_000_000_000,
    )));
    let (inner, proof) = folder_store(&folder, &clock);
    let store = Arc::new(Silent {
        inner,
        silent: AtomicBool::new(false),
    });
    let text = configuration_text(&folder, free_port());
    let randomness: &'static dyn Randomness = Box::leak(Box::new(SystemRandomness));
    let opened = (Arc::clone(&store) as Arc<dyn ObjectStore>, proof);
    let (shared, _) = built_on(opened, &text, &clock, randomness, provider());
    store.silent.store(true, Ordering::SeqCst);
    // A request that never ends, as one the store does not answer.
    shared.in_course.store(1, Ordering::SeqCst);
    let mut halves = 0;
    block_on(async {
        let log = Observability::default();
        let mut stopping = Box::pin(stop(shared, &log, Running::default()));
        loop {
            tokio::select! {
                biased;
                () = &mut stopping => break,
                () = tokio::task::yield_now() => {}
            }
            clock.advance(Duration::from_millis(500));
            halves += 1;
            assert!(halves <= 2 * 60, "the stop never ends");
        }
    });
    // `server.drain` is 5 seconds in the configuration of the tests.
    assert!((2 * 5..=2 * 26).contains(&halves), "{halves} half seconds");
}
