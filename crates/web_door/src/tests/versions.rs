//! The version a client speaks (CON-1.17): the major a request names is the one the web door
//! answers in, with the real table.

use ceyx_http_server::{ContractMajor, RequestHead, check};
use uuid::Uuid;

use crate::contract_version::document_version;
use crate::route_table;

/// The request identifier of every test.
const REQUEST_ID: Uuid = Uuid::from_u128(0x0193_8f2a_5b6c_7d8e_9f01_2345_6789_abcd);

/// The origin of the server of every test.
const OWN_ORIGIN: &str = "https://ceyx.example";

/// The head of `GET /api/v1/capabilities` with the anti-forgery header and `headers`.
fn head(headers: &[(&str, &str)]) -> RequestHead {
    RequestHead {
        method: "GET".to_owned(),
        target: "/api/v1/capabilities".to_owned(),
        headers: [("Ceyx-Request", "act")]
            .iter()
            .chain(headers)
            .map(|(name, value)| ((*name).to_owned(), value.as_bytes().to_vec()))
            .collect(),
    }
}

#[test]
fn con_1_17_a_supported_major_never_fails_the_version_check() {
    let table = route_table().unwrap();
    for major in ContractMajor::SUPPORTED {
        let number = major.number().to_string();
        let named = head(&[("Ceyx-Contract-Version", &number)]);
        let answer = check(&table, &named, OWN_ORIGIN, REQUEST_ID);
        let body = answer.map_or_else(
            |answer| String::from_utf8_lossy(&answer.body).into_owned(),
            |_| String::new(),
        );
        assert!(!body.contains("CYX_HTTP_VERSION_UNSUPPORTED"), "{body}");
    }
}

#[test]
fn con_1_17_a_major_the_server_does_not_speak_is_refused_with_the_supported_ones() {
    let table = route_table().unwrap();
    let named = head(&[("Ceyx-Contract-Version", "2")]);
    let answer = check(&table, &named, OWN_ORIGIN, REQUEST_ID).err().unwrap();
    let body = String::from_utf8_lossy(&answer.body).into_owned();
    assert!(
        body.contains("\"code\":\"CYX_HTTP_VERSION_UNSUPPORTED\""),
        "{body}"
    );
    assert!(body.contains("\"accepted\":[1]"), "{body}");
}

#[test]
fn con_1_17_a_document_is_written_in_the_major_the_client_speaks() {
    for major in ContractMajor::SUPPORTED {
        let version = document_version(major);
        let (written_major, rest) = version.split_once('.').unwrap();
        assert_eq!(written_major, major.number().to_string());
        assert_eq!(rest.split('.').count(), 2);
    }
    assert_eq!(document_version(ContractMajor::NEWEST), "1.0.0");
}
