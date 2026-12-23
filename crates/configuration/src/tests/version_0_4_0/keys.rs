//! The new and changed keys of `server`, `keys` and `accipiter` (REL-3.1, REL-3.2, REL-3.6,
//! REL-3.7), their rules (REL-3.8) and the minimal file (REL-2.4).

use super::super::installation::absolute;
use super::{changed, effective, file, findings, key, one, read_0_4_0, value};
use crate::{KeyPath, Registry, effective_text, schema_text};

#[test]
fn rel_2_4_a_file_with_only_the_keys_bound_and_the_folder_passes() {
    assert!(findings(&file(&[])).is_empty());
}

#[test]
fn rel_3_1_the_registry_of_0_4_0_is_valid() {
    let registry = Registry::installation_0_4_0();
    assert!(Registry::new(registry.keys().to_vec(), Vec::new()).is_ok());
    for spec in registry.keys() {
        assert_eq!(
            KeyPath::parse(spec.path.as_str()).as_ref(),
            Some(&spec.path)
        );
    }
    let names = |registry: &Registry| -> Vec<String> {
        registry
            .keys()
            .iter()
            .map(|spec| spec.path.as_str().to_owned())
            .collect()
    };
    let (before, now) = (names(&Registry::installation_0_3_0()), names(&registry));
    let entered: Vec<&String> = now.iter().filter(|name| !before.contains(name)).collect();
    assert_eq!(
        entered,
        [
            "accipiter.address",
            "accipiter.version",
            "identity.issuers",
            "roles.mapping",
            "server.listen_address",
            "server.listen_port",
            "server.trusted_authorities",
        ]
    );
    let left: Vec<&String> = before.iter().filter(|name| !now.contains(name)).collect();
    assert_eq!(
        left,
        [
            "identity.algorithms",
            "identity.client_id",
            "identity.client_key",
            "identity.client_secret",
            "identity.groups_claim",
            "identity.groups_from",
            "identity.issuer",
            "identity.logout_hint",
            "server.listen",
        ]
    );
}

#[test]
fn rel_3_1_the_server_listens_on_8443_of_this_machine_by_default() {
    let server = effective(&[]);
    assert_eq!(server["server"]["listen_address"], value("\"127.0.0.1\""));
    assert_eq!(server["server"]["listen_port"], value("8443"));
}

#[test]
fn rel_3_1_the_listening_address_is_an_ip_address_never_a_name() {
    for accepted in ["0.0.0.0", "192.0.2.7", "::", "::1", "2001:db8::1"] {
        let line = format!("listen_address = \"{accepted}\"");
        assert!(changed(&[("server", &line)]).is_empty(), "{accepted}");
    }
    for refused in [
        "\"localhost\"",
        "\"127.0.0.1:8443\"",
        "\"[::1]\"",
        "\"10.0.0.0/8\"",
        "\"\"",
        "8443",
    ] {
        let line = format!("listen_address = {refused}");
        assert_eq!(
            changed(&[("server", &line)]),
            one("/server/listen_address", &[]),
            "{refused}"
        );
    }
}

#[test]
fn rel_3_1_the_listening_port_is_from_1_to_65535() {
    for refused in ["0", "65536", "-1", "\"8443\""] {
        let line = format!("listen_port = {refused}");
        assert_eq!(
            changed(&[("server", &line)]),
            one("/server/listen_port", &["1", "65535"])
        );
    }
    assert!(changed(&[("server", "listen_port = 65535")]).is_empty());
}

#[test]
fn rel_3_2_a_path_is_the_same_as_the_file_of_a_secret() {
    let path = absolute("etc/ceyx/tls.pem");
    let short = file(&[("server", &format!("tls_certificate = {path}"))]);
    let long = file(&[("server", &format!("tls_certificate = {{ file = {path} }}"))]);
    let short = effective_text(&read_0_4_0(&short).unwrap());
    assert_eq!(short, effective_text(&read_0_4_0(&long).unwrap()));
    let table: toml::Table = short.parse().unwrap();
    assert_eq!(
        table["server"]["tls_certificate"],
        value(&format!("{{ file = {path} }}"))
    );
    assert!(changed(&[("server", "tls_key = { env = \"TLS_KEY\" }")]).is_empty());
}

#[test]
fn rel_3_2_test_case_8_a_string_that_is_not_an_absolute_path_is_refused_and_not_written() {
    for written in ["\"MARKED PRIVATE KEY\"", "\"tls.pem\"", "\"\"", "7"] {
        let refused = changed(&[("server", &format!("tls_key = {written}"))]);
        assert_eq!(refused, one("/server/tls_key", &["env", "file"]));
    }
    let key =
        "tls_key = \"\"\"-----BEGIN PRIVATE KEY-----\nMARKED\n-----END PRIVATE KEY-----\"\"\"";
    let refusal = read_0_4_0(&file(&[("server", key)])).unwrap_err();
    assert_eq!(refusal.findings()[0].place(), "/server/tls_key");
    assert!(!format!("{refusal:?}").contains("MARKED"));
}

#[test]
fn rel_3_2_only_the_two_keys_of_tls_take_a_path() {
    let path = absolute("run/ceyx/sessions.key");
    assert_eq!(
        changed(&[("keys", &format!("sessions = {path}"))]),
        one("/keys/sessions", &["env", "file"])
    );
}

#[test]
fn rel_3_3_the_trusted_authorities_are_one_path() {
    let path = absolute("etc/ceyx/authorities.pem");
    let line = format!("trusted_authorities = {path}");
    assert!(changed(&[("server", &line)]).is_empty());
    assert_eq!(
        changed(&[("server", "trusted_authorities = \"authorities.pem\"")]),
        one("/server/trusted_authorities", &[])
    );
    assert!(
        effective(&[])["server"]
            .get("trusted_authorities")
            .is_none()
    );
}

#[test]
fn rel_3_6_one_secret_alone_is_a_list_of_one() {
    let alone = file(&[("keys", "signing = { env = \"SIGNING\" }")]);
    let list = file(&[("keys", "signing = [{ env = \"SIGNING\" }]")]);
    assert_eq!(
        effective_text(&read_0_4_0(&alone).unwrap()),
        effective_text(&read_0_4_0(&list).unwrap())
    );
    for name in ["sessions", "signing"] {
        let place = format!("/keys/{name}");
        assert_eq!(
            changed(&[("keys", &format!("{name} = \"abc\""))]),
            one(&place, &["env", "file"])
        );
        assert_eq!(
            changed(&[("keys", &format!("{name} = []"))]),
            one(&place, &[])
        );
        let five = ["{ env = \"K\" }"; 5].join(", ");
        assert_eq!(
            changed(&[("keys", &format!("{name} = [{five}]"))]),
            one(&place, &["4"])
        );
    }
}

#[test]
fn rel_3_1_the_resource_of_accipiter_is_its_address_unless_it_is_written() {
    assert_eq!(
        effective(&[])["accipiter"]["resource"],
        value("\"https://accipiter.example.com\"")
    );
    let written = effective(&[("accipiter", "resource = \"accipiter\"")]);
    assert_eq!(written["accipiter"]["resource"], value("\"accipiter\""));
}

#[test]
fn rel_3_9_the_table_accipiter_may_be_left_out_or_hold_what_0_3_0_wrote() {
    assert!(changed(&[("accipiter", "-")]).is_empty());
    let of_0_3_0 = [
        ("accipiter", "-address"),
        ("accipiter", "resource = \"accipiter\""),
    ];
    assert!(changed(&of_0_3_0).is_empty());
    let neither = [
        ("accipiter", "-address"),
        ("accipiter", "version = \"0.2.0\""),
    ];
    assert_eq!(changed(&neither), one("/accipiter/address", &[]));
    let schema = schema_text(&Registry::installation_0_4_0());
    assert!(schema.contains("\"required\":[\"identity\",\"keys\",\"server\",\"storage\"]"));
}

#[test]
fn rel_3_7_the_version_of_accipiter_may_be_left_out() {
    let left_out = read_0_4_0(&file(&[])).unwrap();
    assert!(left_out.value(&key("accipiter.version")).is_none());
    let longest = format!("1.2.{}", "3".repeat(36));
    for accepted in ["0.2.0", "10.20.30", longest.as_str()] {
        let line = format!("version = \"{accepted}\"");
        assert!(changed(&[("accipiter", &line)]).is_empty(), "{accepted}");
    }
    let long = format!("1.2.{}", "3".repeat(37));
    for refused in [
        "0.2", "0.2.0.1", "v0.2.0", "00.2.0", "0.2.x", "0..2", "", &long,
    ] {
        let line = format!("version = \"{refused}\"");
        assert_eq!(
            changed(&[("accipiter", &line)]),
            one("/accipiter/version", &[]),
            "{refused}"
        );
    }
}

#[test]
fn rel_3_8_development_mode_listens_only_on_this_machine() {
    let local = ["localhost", "127.0.0.1", "::1"];
    let development = |address: &str| {
        changed(&[
            ("server", "development = true"),
            ("server", "address = \"http://localhost:8443\""),
            ("server", &format!("listen_address = \"{address}\"")),
        ])
    };
    for refused in ["0.0.0.0", "::", "192.0.2.7"] {
        assert_eq!(development(refused), one("/server/listen_address", &local));
    }
    for accepted in ["127.0.0.1", "127.9.9.9", "::1"] {
        assert!(development(accepted).is_empty(), "{accepted}");
    }
    let public = changed(&[
        ("server", "development = true"),
        ("server", "address = \"http://ceyx.example.com\""),
        ("server", "listen_address = \"0.0.0.0\""),
    ]);
    assert_eq!(
        public,
        [
            one("/server/address", &local),
            one("/server/listen_address", &local)
        ]
        .concat()
    );
}

#[test]
fn rel_3_1_each_missing_table_accepts_the_keys_0_4_0_requires() {
    let cases: [(&str, &str, &[&str]); 3] = [
        (
            "server",
            "/server",
            &["address", "tls_certificate", "tls_key"],
        ),
        ("identity", "/identity", &["issuers"]),
        ("keys", "/keys", &["sessions", "signing"]),
    ];
    for (table, place, required) in cases {
        assert_eq!(changed(&[(table, "-")]), one(place, required));
    }
}

#[test]
fn rel_3_1_the_schema_writes_the_new_types() {
    let schema = schema_text(&Registry::installation_0_4_0());
    let secret = "{\"additionalProperties\":false,\"maxProperties\":1,\"minProperties\":1,\
                  \"properties\":{\"env\":{\"pattern\":\"^[A-Z_][A-Z0-9_]*$\",\
                  \"type\":\"string\"},\"file\":{\"minLength\":1,\"type\":\"string\"}},\
                  \"type\":\"object\"}";
    let path = "{\"minLength\":1,\"type\":\"string\"}";
    for expected in [
        "\"listen_address\":{\"default\":\"127.0.0.1\",\"type\":\"string\"}".to_owned(),
        "\"listen_port\":{\"default\":8443,\"maximum\":65535,\"minimum\":1,\"type\":\"integer\"}"
            .to_owned(),
        format!("\"tls_key\":{{\"anyOf\":[{path},{secret}]}}"),
        format!(
            "\"signing\":{{\"anyOf\":[{secret},{{\"items\":{secret},\"maxItems\":4,\
             \"minItems\":1,\"type\":\"array\"}}]}}"
        ),
        "\"version\":{\"maxLength\":40,\"pattern\":\
         \"^(0|[1-9][0-9]*)\\\\.(0|[1-9][0-9]*)\\\\.(0|[1-9][0-9]*)$\",\"type\":\"string\"}"
            .to_owned(),
        "\"mapping\":{\"additionalProperties\":{\"enum\":[\"administrator\",\"author\",\
         \"reader\"]},\"default\":{},\"maxProperties\":1000,\"propertyNames\":{\"maxLength\":256,\
         \"minLength\":1},\"type\":\"object\"}"
            .to_owned(),
        "\"required\":[\"client_id\",\"id\",\"issuer\"]".to_owned(),
        "\"group_prefix\":{\"default\":\"\",\"maxLength\":64,\"minLength\":0,\"type\":\"string\"}"
            .to_owned(),
        "\"id\":{\"pattern\":\"^[a-z][a-z0-9_]{1,63}$\",\"type\":\"string\"}".to_owned(),
    ] {
        assert!(schema.contains(&expected), "{expected}\n{schema}");
    }
}
