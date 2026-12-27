//! What a whole life of the built executable sends to an OTLP destination (REL-4.9, ADM-6.3,
//! ADM-6.11 to ADM-6.15), on every platform: the case is
//! `conformance/security/observed_life.py`, whose stand-ins for the identity provider and the
//! store the job `security`, which runs on Linux alone, shares.

use std::path::Path;
use std::process::Command;

/// The interpreter of Python of the platform.
const PYTHON: &str = if cfg!(windows) { "python" } else { "python3" };

#[test]
fn rel_4_9_adm_6_11_adm_6_15_adm_6_3_every_metric_and_span_of_a_life_reaches_the_destination() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let output = Command::new(PYTHON)
        .args(["-m", "unittest", "conformance.security.observed_life"])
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
