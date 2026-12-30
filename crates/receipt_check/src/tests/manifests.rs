//! Ceyx never signs a receipt (RCT-1.2): what the tests sign with is in no program.

use std::fs;
use std::path::Path;

#[test]
fn rct_1_2_what_signs_a_receipt_is_only_of_the_tests() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut named = Vec::new();
    for folder in fs::read_dir(crates).unwrap() {
        let manifest = folder.unwrap().path().join("Cargo.toml");
        let text = fs::read_to_string(&manifest).unwrap();
        let shipped = text.split("[dev-dependencies]").next().unwrap();
        for feature in ["\"receipts-of-tests\"", "\"streams-of-tests\""] {
            assert!(!shipped.contains(feature), "{}", manifest.display());
            if text.contains(feature) {
                named.push(feature);
            }
        }
    }
    named.sort_unstable();
    assert_eq!(named, ["\"receipts-of-tests\"", "\"streams-of-tests\""]);
}
