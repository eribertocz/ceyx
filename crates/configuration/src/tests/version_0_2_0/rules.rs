//! The rules over several keys of 0.2.0 (CFG-1.9, CFG-3.11) and what a refusal says
//! (ADM-1.5).

use super::{changed, file, one, places, read_0_2_0};

#[test]
fn cfg_1_9_the_minimal_file_is_valid() {
    assert!(read_0_2_0(&file(&[])).is_ok());
}

#[test]
fn cfg_1_9_test_case_9a_each_missing_table_is_a_finding_accepting_its_required_keys() {
    assert_eq!(changed(&[("keys", "-")]), one("/keys", &["sessions"]));
    assert_eq!(
        changed(&[("server", "-")]),
        one("/server", &["address", "tls_certificate", "tls_key"])
    );
    assert_eq!(
        changed(&[("identity", "-")]),
        one("/identity", &["client_id", "issuer"])
    );
    assert_eq!(
        changed(&[("accipiter", "-")]),
        one("/accipiter", &["resource"])
    );
    let every = places(&[
        ("server", "-"),
        ("identity", "-"),
        ("keys", "-"),
        ("accipiter", "-"),
    ]);
    assert_eq!(every, ["/accipiter", "/identity", "/keys", "/server"]);
}

#[test]
fn cfg_1_9_a_table_written_without_a_required_key_is_a_finding_at_the_key() {
    assert_eq!(places(&[("server", "-tls_key")]), ["/server/tls_key"]);
    assert_eq!(places(&[("identity", "-issuer")]), ["/identity/issuer"]);
}

#[test]
fn cfg_1_9_test_case_9b_one_finding_at_identity_for_both_proofs_or_neither() {
    let both = changed(&[(
        "identity",
        "client_key = { file = \"/run/ceyx/client.pem\" }",
    )]);
    assert_eq!(both, one("/identity", &["client_secret", "client_key"]));
    let neither = changed(&[("identity", "-client_secret")]);
    assert_eq!(neither, one("/identity", &["client_secret", "client_key"]));
    let key_alone = file(&[
        ("identity", "-client_secret"),
        (
            "identity",
            "client_key = { file = \"/run/ceyx/client.pem\" }",
        ),
    ]);
    assert!(read_0_2_0(&key_alone).is_ok());
}

#[test]
fn cfg_1_9_test_case_9c_an_http_address_outside_development_mode_is_refused() {
    let http = changed(&[("server", "address = \"http://ceyx.example.com\"")]);
    assert_eq!(http, one("/server/address", &["https"]));
    let off = changed(&[
        ("server", "address = \"http://ceyx.example.com\""),
        ("server", "development = false"),
    ]);
    assert_eq!(off, one("/server/address", &["https"]));
}

#[test]
fn cfg_1_9_test_case_9d_development_mode_with_a_public_address_is_refused_at_the_key() {
    let local = ["localhost", "127.0.0.1", "::1"];
    let address = changed(&[
        ("server", "development = true"),
        ("server", "address = \"http://ceyx.example.com\""),
    ]);
    assert_eq!(address, one("/server/address", &local));
    let listen = changed(&[
        ("server", "development = true"),
        ("server", "address = \"http://localhost:8443\""),
        ("server", "listen = \"0.0.0.0:8443\""),
    ]);
    assert_eq!(listen, one("/server/listen", &local));
    let https_public = changed(&[("server", "development = true")]);
    assert_eq!(https_public, one("/server/address", &local));
}

#[test]
fn cfg_1_9_test_case_9e_development_mode_on_this_machine_is_accepted() {
    for (address, listen) in [
        ("http://localhost:8443", "127.0.0.1:8443"),
        ("http://127.0.0.9", "127.1.2.3:80"),
        ("https://[::1]:8443/", "[::1]:8443"),
    ] {
        let text = file(&[
            ("server", "development = true"),
            ("server", &format!("address = \"{address}\"")),
            ("server", &format!("listen = \"{listen}\"")),
        ]);
        assert!(read_0_2_0(&text).is_ok(), "{address} {listen}");
    }
}

#[test]
fn cfg_3_11_test_case_3_the_longest_life_under_the_idle_time_is_refused() {
    let under = changed(&[
        ("session", "longest = \"1h\""),
        ("session", "idle = \"2h\""),
    ]);
    assert_eq!(under, one("/session/longest", &[]));
    let equal = file(&[
        ("session", "longest = \"2h\""),
        ("session", "idle = \"2h\""),
    ]);
    assert!(read_0_2_0(&equal).is_ok());
}

#[test]
fn adm_1_5_a_configuration_that_cannot_be_honored_says_every_place_that_is_wrong() {
    let wrong = places(&[
        ("session", "idel = \"2h\""),
        ("identity", "client_secret = \"abc\""),
        ("server", "drain = \"1s\""),
    ]);
    assert_eq!(
        wrong,
        ["/identity/client_secret", "/server/drain", "/session/idel"]
    );
}
