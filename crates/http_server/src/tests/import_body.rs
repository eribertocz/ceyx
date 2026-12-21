//! The body of an import: `application/zip`, up to 20 MB, not the 4 MiB of other bodies
//! (EXP-7.8; test case 37 of export).

use super::head;
use crate::RequestBody;

#[tokio::test]
async fn exp_7_8_case_37_a_body_over_20_mb_is_too_large_before_it_is_read_further() {
    let zip = head(
        "POST",
        "/api/v1/entries?way=import",
        &[("Content-Type", "application/zip")],
    );
    let over = RequestBody::from_bytes(vec![0; 20_000_001]);
    let refused = over.read_import_file(&zip).await.unwrap_err();
    assert_eq!(refused.code_text(), "CYX_EXP_IMPORT_TOO_LARGE");
    let at_the_limit = RequestBody::from_bytes(vec![7; 20_000_000]);
    assert_eq!(
        at_the_limit.read_import_file(&zip).await.unwrap().len(),
        20_000_000
    );
}

#[tokio::test]
async fn exp_7_8_case_37_a_body_sent_as_json_is_not_an_import() {
    let json = head(
        "POST",
        "/api/v1/entries?way=import",
        &[("Content-Type", "application/json")],
    );
    let body = RequestBody::from_bytes(b"{}".to_vec());
    let refused = body.read_import_file(&json).await.unwrap_err();
    assert_eq!(refused.code_text(), "CYX_HTTP_BODY_INVALID");
    let none = head("POST", "/api/v1/entries?way=import", &[]);
    let body = RequestBody::from_bytes(b"PK".to_vec());
    assert_eq!(
        body.read_import_file(&none).await.unwrap_err().code_text(),
        "CYX_HTTP_BODY_INVALID"
    );
}
