//! A stop in time (REL-4.5), its streams ended with `: closing` (CON-33.4) and its telemetry sent to
//! destinations that never answer (ADM-6.10), of the built executable, on every platform: the case is
//! `conformance/security/stop_in_time.py`, whose stand-ins for the identity provider and the store
//! the job `security`, which runs on Linux alone, shares.

use std::path::Path;
use std::process::Command;

/// The interpreter of Python of the platform.
const PYTHON: &str = if cfg!(windows) { "python" } else { "python3" };

#[test]
fn rel_4_5_con_33_4_adm_6_10_test_case_19_a_server_with_100_streams_and_a_silent_store_ends_within_60_seconds()
 {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let output = Command::new(PYTHON)
        .args(["-m", "unittest", "conformance.security.stop_in_time"])
        .current_dir(root)
        .env("CEYX_BINARY", env!("CARGO_BIN_EXE_ceyx"))
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
