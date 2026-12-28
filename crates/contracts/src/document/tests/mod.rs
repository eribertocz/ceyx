//! The tests of strict reading, findings, identifiers and the canonical form (CON-1).

mod accipiter_values;
mod generated;
mod generated_names;
mod json_object;
mod names;
mod open_json_object;
mod patterns;
mod read_tree;
mod reading;
mod samples;
mod schema_check;
mod writing;

use super::{
    AcceptedValue, ContractName, ContractVersion, DocumentLimits, Findings, MaxDepth,
    MaxDocumentBytes, ReadDocument, Rejection, read_document,
};

/// The version `text`, which the test knows to be valid.
fn version(text: &str) -> ContractVersion {
    ContractVersion::parse(text).unwrap()
}

/// The limits of `bytes` bytes and a depth of `depth`.
fn limits(bytes: u64, depth: u32) -> DocumentLimits {
    DocumentLimits {
        bytes: MaxDocumentBytes::new(bytes).unwrap(),
        depth: MaxDepth::new(depth).unwrap(),
    }
}

/// Accepts every string as NFC.
fn every_text_is_nfc(_: &str) -> bool {
    true
}

/// Reads `bytes` with `limits`, as `ceyx.error`, supporting only `1.0.0`.
fn read_limited(bytes: &[u8], limits: DocumentLimits) -> Result<ReadDocument, Rejection> {
    read_document(
        bytes,
        ContractName::Error,
        &[version("1.0.0")],
        limits,
        &every_text_is_nfc,
    )
}

/// Reads `bytes` with the default limits of the tests.
fn read(bytes: &[u8]) -> Result<ReadDocument, Rejection> {
    read_limited(bytes, limits(1_048_576, 100))
}

/// A `ceyx.error` document of version `1.0.0` with the properties `rest` after the envelope.
fn with_envelope(rest: &str) -> String {
    format!(r#"{{"contract":"ceyx.error","contract_version":"1.0.0",{rest}}}"#)
}

/// The findings of a rejection, as (code, place).
fn codes_and_places(findings: &Findings) -> Vec<(&'static str, String)> {
    findings
        .as_slice()
        .iter()
        .map(|finding| (finding.code().as_str(), finding.place().as_str().to_owned()))
        .collect()
}

/// The findings of `result`, which the test knows to be a rejection.
fn rejection(result: Result<ReadDocument, Rejection>) -> Findings {
    match result {
        Ok(_) => panic!("the document was accepted"),
        Err(rejection) => rejection.findings().clone(),
    }
}

/// The only finding of `result`, as (code, place, accepted).
fn only_finding(
    result: Result<ReadDocument, Rejection>,
) -> (&'static str, String, Vec<AcceptedValue>) {
    let findings = rejection(result);
    assert_eq!(
        findings.as_slice().len(),
        1,
        "{:?}",
        codes_and_places(&findings)
    );
    let finding = &findings.as_slice()[0];
    (
        finding.code().as_str(),
        finding.place().as_str().to_owned(),
        finding.accepted().to_vec(),
    )
}
