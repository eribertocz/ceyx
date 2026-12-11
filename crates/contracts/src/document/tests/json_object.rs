//! The reader of a JSON object that is not a contract (technology 9.2, STO-4.21).

use super::{every_text_is_nfc, limits, read_limited, version};
use crate::document::{
    ContractName, Findings, Node, Rejection, SafeInteger, read_document, read_json_object,
};

/// The findings of `read_json_object` on `bytes`, which the test knows to be refused.
fn json_findings(bytes: &[u8]) -> Findings {
    match read_json_object(bytes, limits(64, 4)) {
        Ok(node) => panic!("accepted: {node:?}"),
        Err(rejection) => rejection.findings().clone(),
    }
}

/// The findings `read_document` gives for `bytes`, without those of its envelope.
fn document_findings(bytes: &[u8]) -> Findings {
    let rejection: Rejection = read_limited(bytes, limits(64, 4)).err().unwrap();
    Findings::new(
        rejection
            .findings()
            .as_slice()
            .iter()
            .filter(|finding| {
                !matches!(finding.place().as_str(), "/contract" | "/contract_version")
            })
            .cloned(),
    )
}

#[test]
fn sto_4_21_an_object_is_read_with_its_members_in_order() {
    let node = read_json_object(br#"{"a":"x","b":{"c":1}}"#, limits(64, 4)).unwrap();
    let Node::Object(members) = node else {
        panic!("not an object")
    };
    let names: Vec<&str> = members.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, ["a", "b"]);
    assert_eq!(members[0].1, Node::Text("x".to_owned()));
    let one = Node::Integer(SafeInteger::new(1).unwrap());
    assert_eq!(members[1].1, Node::Object(vec![("c".to_owned(), one)]));
}

#[test]
fn sto_4_21_each_refusal_is_the_finding_of_strict_reading() {
    let over_limit = format!(r#"{{"a":"{}"}}"#, "x".repeat(64));
    let bodies: [&[u8]; 5] = [
        b"[1]",
        br#"{"a":null}"#,
        br#"{"a":1.5}"#,
        br#"{"a":1,"a":2}"#,
        over_limit.as_bytes(),
    ];
    for body in bodies {
        let found = json_findings(body);
        assert!(!found.is_empty());
        assert_eq!(
            found,
            document_findings(body),
            "{}",
            String::from_utf8_lossy(body)
        );
    }
}

#[test]
fn sto_4_21_a_text_not_in_nfc_is_accepted() {
    let body = "{\"a\":\"e\u{301}\"}";
    let refused = read_document(
        body.as_bytes(),
        ContractName::Error,
        &[version("1.0.0")],
        limits(64, 4),
        &|text: &str| text.is_ascii() && every_text_is_nfc(text),
    );
    assert!(refused.is_err());
    let node = read_json_object(body.as_bytes(), limits(64, 4)).unwrap();
    assert_eq!(
        node,
        Node::Object(vec![("a".to_owned(), Node::Text("e\u{301}".to_owned()))])
    );
}
