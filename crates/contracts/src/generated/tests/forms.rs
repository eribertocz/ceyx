//! What the tests of the forms share, and the rules every contract follows (CON-1.8, CON-1.22,
//! CON-13.2, CON-13.5).

use crate::document::{
    ContractName, ContractVersion, DocumentLimits, MaxDepth, MaxDocumentBytes, Node, ReadDocument,
    Rejection, canonical_bytes, read_document,
};
use crate::error::ErrorCode;
use crate::generated::{marked_places_of, read_and_write, read_error};

/// `body` read strictly as `contract`, or the rejection of the part without a schema.
pub(super) fn read(contract: ContractName, body: &str) -> Result<ReadDocument, Rejection> {
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(256 * 1024).unwrap(),
        depth: MaxDepth::new(32).unwrap(),
    };
    let versions = [ContractVersion::parse("1.0.0").unwrap()];
    read_document(body.as_bytes(), contract, &versions, limits, &|_| true)
}

/// The findings of `body` as `contract`, as (code, place), in their order; none when it is valid:
/// then what is written again is the same document.
pub(super) fn findings(contract: ContractName, body: &str) -> Vec<(String, String)> {
    let read = read(contract, body);
    let written = match &read {
        Ok(document) => read_and_write(document).unwrap(),
        Err(rejection) => Err(rejection.clone()),
    };
    match written {
        Ok(node) => {
            assert_eq!(
                canonical_bytes(&node),
                canonical_bytes(read.unwrap().tree())
            );
            Vec::new()
        }
        Err(rejection) => rejection
            .findings()
            .as_slice()
            .iter()
            .map(|finding| {
                (
                    finding.code().as_str().to_owned(),
                    finding.place().as_str().to_owned(),
                )
            })
            .collect(),
    }
}

/// The finding `code` at `place`.
pub(super) fn one(code: &str, place: &str) -> Vec<(String, String)> {
    vec![(code.to_owned(), place.to_owned())]
}

#[test]
fn con_1_8_only_the_result_of_a_panel_carries_values() {
    let carrying: Vec<&str> = ContractName::ALL
        .into_iter()
        .filter(|contract| marked_places_of(*contract).is_some())
        .map(ContractName::as_str)
        .collect();
    assert_eq!(carrying, ["ceyx.panel_result"]);
}

#[test]
fn con_1_22_a_document_of_a_neighbor_is_none_of_ceyx() {
    for contract in ContractName::ALL {
        assert!(contract.as_str().starts_with("ceyx."));
    }
    for name in ["accipiter.catalog", "accipiter.result", "menura.query"] {
        let body = format!("{{\"contract\":\"{name}\",\"contract_version\":\"1.0.0\"}}");
        assert_eq!(
            findings(ContractName::PanelResult, &body),
            one("CYX_CON_UNKNOWN_CONTRACT", "/contract")
        );
    }
}

#[test]
fn con_13_2_a_message_is_the_fixed_text_of_its_code_without_a_place_for_a_value() {
    for code in ErrorCode::ALL {
        assert!(!code.message().contains(['{', '}', '%', '<', '>']));
    }
}

/// An error of Accipiter as Ceyx passes it on, its class beside that of Ceyx.
const OF_ACCIPITER: &str = r#"{"contract":"ceyx.error","contract_version":"1.0.0",
    "code":"ACC_JOB_NOT_READY","class":"internal","source":"accipiter","message":"Any.",
    "request_id":"01938f2a-5b6c-7d8e-9f01-23456789abcd","upstream":{"code":"ACC_JOB_NOT_READY",
    "class":"conflict","request_id":"r1","location":"/query","diagnostics":[
    {"code":"MEN_ANY","message":"Any.","location":"/metrics/0"}]}}"#;

#[test]
fn con_13_5_the_code_the_class_and_the_diagnostics_of_a_neighbor_travel_unchanged() {
    assert_eq!(findings(ContractName::Error, OF_ACCIPITER), []);
    let document = read(ContractName::Error, OF_ACCIPITER).unwrap();
    let error = read_error(&document).unwrap();
    let upstream = error.upstream.unwrap();
    assert_eq!(error.code, upstream.code);
    assert_eq!(upstream.class.to_node(), Node::Text("conflict".to_owned()));
    assert_eq!(upstream.location.as_deref(), Some("/query"));
    let diagnostics = upstream.diagnostics.unwrap();
    assert_eq!(diagnostics[0].code, "MEN_ANY");
    assert_eq!(diagnostics[0].location.as_deref(), Some("/metrics/0"));
}
