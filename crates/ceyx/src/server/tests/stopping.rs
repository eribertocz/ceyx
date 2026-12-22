//! `ceyx serve` from its first step to its stop, with the real clock and randomness: the lines
//! of its start, nothing while it serves, then "leaving" as the last record of its feed and
//! `passed` (ADM-7.13, ADM-7.14, ADM-8.2, ADM-8.6, STO-7.8).

use std::ffi::OsString;
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, Randomness, SystemClock};
use ceyx_commands::{ExitStatus, Ports, ServerDoor, run};
use ceyx_configuration::Registry;
use ceyx_crypto::SystemRandomness;
use tokio::sync::Notify;

use super::{configuration, folder, free_port, provider, secrets};
use crate::server::{StopSignal, WebServer};

/// How long the test waits for the server to open its address, in steps of 20 milliseconds.
const OPEN_STEPS: u32 = 500;

/// Runs `ceyx serve` on the configuration at `path` until `stop` is notified; gives its output
/// and status.
fn serve_until(path: &Path, stop: &Arc<Notify>) -> (String, ExitStatus) {
    let clock: Arc<dyn Clock> = Arc::new(SystemClock);
    let randomness: Arc<dyn Randomness> = Arc::new(SystemRandomness);
    let calls = provider();
    let signal = Arc::clone(stop);
    let server = WebServer {
        clock: Arc::clone(&clock),
        randomness: Arc::clone(&randomness),
        calls: Arc::clone(&calls),
        signal: Box::new(move || -> StopSignal {
            let signal = Arc::clone(&signal);
            Box::pin(async move { signal.notified().await })
        }),
    };
    let no_variable = |_: &str| None;
    let ports = Ports {
        clock,
        randomness,
        variable: &no_variable,
        identity_provider: Some(calls.as_ref()),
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
        &Registry::installation_0_3_0(),
        |_: &str| None,
        &secrets(),
        &ports,
        &mut output,
    );
    (String::from_utf8(output).unwrap(), status)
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
