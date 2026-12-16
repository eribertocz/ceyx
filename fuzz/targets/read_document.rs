//! `read_document` of Contracts: the JSON reader with its limits (CON-1.19), and the patterns
//! of CON-1.26 over the input as text. The first byte of the input chooses the contract.
#![no_main]

use ceyx_contracts::document::patterns::{
    is_brand_path, is_color, is_contract_version_of_major_1, is_date, is_decimal,
    is_draft_identifier, is_error_code, is_identifier, is_identity, is_instant, is_language,
    is_sha256_hex, is_uuid_version_7, is_version,
};
use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentLimits, MaxDepth, MaxDocumentBytes, read_document,
};
use ceyx_text::normalization::is_nfc;
use libfuzzer_sys::fuzz_target;

/// The patterns of CON-1.26.
const PATTERNS: [fn(&str) -> bool; 14] = [
    is_identifier,
    is_draft_identifier,
    is_identity,
    is_uuid_version_7,
    is_decimal,
    is_date,
    is_instant,
    is_language,
    is_contract_version_of_major_1,
    is_version,
    is_error_code,
    is_sha256_hex,
    is_color,
    is_brand_path,
];

fuzz_target!(|input: &[u8]| {
    let Some((choice, document)) = input.split_first() else {
        return;
    };
    let contract = ContractName::ALL[usize::from(*choice) % ContractName::ALL.len()];
    let (Some(bytes), Some(depth), Some(version)) = (
        MaxDocumentBytes::new(64 * 1024),
        MaxDepth::new(32),
        ContractVersion::parse("1.0.0"),
    ) else {
        return;
    };
    let limits = DocumentLimits { bytes, depth };
    let _ = read_document(document, contract, &[version], limits, &is_nfc);
    if let Ok(text) = std::str::from_utf8(document) {
        for pattern in PATTERNS {
            let _ = pattern(text);
        }
    }
});
