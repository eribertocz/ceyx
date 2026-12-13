//! The keys of 0.2.0, their defaults and their bounds (CFG-2, CFG-3, CFG-4.2, CFG-7.6,
//! CFG-7.19, CFG-9) and the items of SGN-2 they configure.

use uuid::Uuid;

use super::{changed, file, one, places, read_0_2_0};
use crate::{Configuration, KeyPath, Registry, effective_text, schema_text};

/// The key `text`.
fn key(text: &str) -> KeyPath {
    KeyPath::parse(text).unwrap()
}

/// The minimal file of 0.2.0, read.
fn minimal() -> Configuration {
    read_0_2_0(&file(&[])).unwrap()
}

/// The effective configuration of the minimal file, as TOML.
fn effective() -> toml::Table {
    effective_text(&minimal()).parse().unwrap()
}

/// The value of `table.key` in the effective configuration of the minimal file.
fn default_of(path: &str) -> toml::Value {
    let (table, name) = path.split_once('.').unwrap();
    effective()[table][name].clone()
}

/// The TOML value `text`.
fn value(text: &str) -> toml::Value {
    format!("v = {text}").parse::<toml::Table>().unwrap()["v"].clone()
}

#[test]
fn cfg_1_9_the_registry_of_0_2_0_is_valid() {
    let registry = Registry::installation_0_2_0();
    assert!(Registry::new(registry.keys().to_vec(), Vec::new()).is_ok());
    for spec in registry.keys() {
        assert_eq!(
            KeyPath::parse(spec.path.as_str()).as_ref(),
            Some(&spec.path)
        );
    }
    assert_eq!(registry.keys().len(), 20 + 9 + 8 + 3 + 8 + 3 + 8);
    assert_eq!(
        registry.required_tables(),
        ["accipiter", "identity", "keys", "server", "storage"]
    );
    let schema = schema_text(&registry);
    assert_eq!(schema, schema_text(&Registry::installation_0_2_0()));
    assert!(schema.contains("\"tls_certificate\""));
}

#[test]
fn cfg_2_1_cfg_2_4_cfg_2_10_cfg_2_12_cfg_2_13_the_defaults_of_the_server() {
    assert_eq!(
        default_of("server.address"),
        value("\"https://ceyx.example.com\"")
    );
    assert_eq!(default_of("server.drain"), value("\"30s\""));
    assert_eq!(default_of("server.listen"), value("\"127.0.0.1:8443\""));
    assert_eq!(default_of("server.tls_1_2"), value("false"));
    assert_eq!(default_of("server.development"), value("false"));
    assert_eq!(default_of("server.trusted_proxies"), value("[]"));
}

#[test]
fn cfg_2_4_the_drain_is_from_5_to_300_seconds() {
    assert_eq!(
        changed(&[("server", "drain = \"4s\"")]),
        one("/server/drain", &["5s", "300s"])
    );
    assert!(read_0_2_0(&file(&[("server", "drain = \"300s\"")])).is_ok());
    assert_eq!(places(&[("server", "drain = \"301s\"")]), ["/server/drain"]);
}

#[test]
fn cfg_2_1_the_address_is_absolute_with_no_path() {
    assert_eq!(
        changed(&[("server", "address = \"https://ceyx.example.com/ceyx\"")]),
        one("/server/address", &["http", "https"])
    );
}

#[test]
fn cfg_2_2_cfg_2_15_test_case_9i_without_a_name_the_server_takes_its_feed_identity() {
    let mut configuration = minimal();
    assert_eq!(configuration.text(&key("server.name")), None);
    let feed_identity = Uuid::from_u128(0x0190_5c4b_7e00_7abc_8def_0123_4567_89ab);
    configuration.name_server(feed_identity);
    assert_eq!(
        effective()["server"].get("name"),
        None,
        "the name is not a default of the file"
    );
    let shown: toml::Table = effective_text(&configuration).parse().unwrap();
    assert_eq!(
        shown["server"]["name"],
        value("\"01905c4b-7e00-7abc-8def-0123456789ab\"")
    );
    let mut named = read_0_2_0(&file(&[("server", "name = \"ceyx-1\"")])).unwrap();
    named.name_server(feed_identity);
    assert_eq!(named.text(&key("server.name")), Some("ceyx-1"));
    assert_eq!(
        changed(&[("server", &format!("name = \"{}\"", "n".repeat(65)))]),
        one("/server/name", &["1", "64"])
    );
}

#[test]
fn cfg_2_11_cfg_2_12_the_tls_files_are_secrets_and_tls_1_2_is_a_boolean() {
    assert_eq!(
        changed(&[("server", "tls_key = \"/run/ceyx/key.pem\"")]),
        one("/server/tls_key", &["env", "file"])
    );
    assert_eq!(
        changed(&[("server", "tls_1_2 = \"yes\"")]),
        one("/server/tls_1_2", &["false", "true"])
    );
    assert_eq!(
        places(&[("server", "development = 1")]),
        ["/server/development"]
    );
}

#[test]
fn cfg_3_1_cfg_3_2_sgn_2_3_the_issuer_of_people_and_how_ceyx_proves_itself() {
    let configuration = minimal();
    assert_eq!(
        configuration.address(&key("identity.issuer")),
        Some("https://id.example.com")
    );
    assert_eq!(configuration.text(&key("identity.client_id")), Some("ceyx"));
    assert!(
        configuration
            .secret(&key("identity.client_secret"))
            .is_some()
    );
    assert_eq!(
        changed(&[("identity", "client_id = \"\"")]),
        one("/identity/client_id", &["1", "64"])
    );
}

#[test]
fn cfg_3_3_cfg_3_4_sgn_2_3_the_algorithms_and_the_logout_hint_by_default() {
    assert_eq!(
        default_of("identity.algorithms"),
        value("[\"RS256\", \"PS256\", \"ES256\", \"EdDSA\"]")
    );
    assert_eq!(default_of("identity.logout_hint"), value("false"));
}

#[test]
fn cfg_3_5_cfg_3_6_sgn_2_4_the_groups_come_from_the_claim_groups_of_the_id_token() {
    assert_eq!(default_of("identity.groups_claim"), value("\"groups\""));
    assert_eq!(default_of("identity.groups_from"), value("\"id_token\""));
    assert_eq!(
        changed(&[("identity", "groups_from = \"access_token\"")]),
        one("/identity/groups_from", &["id_token", "userinfo"])
    );
    let configured = read_0_2_0(&file(&[
        ("identity", "groups_claim = \"realm_access.roles\""),
        ("identity", "groups_from = \"userinfo\""),
    ]))
    .unwrap();
    assert_eq!(
        configured.choice(&key("identity.groups_from")),
        Some("userinfo")
    );
}

#[test]
fn cfg_3_7_sgn_2_5_the_roles_are_given_to_no_group_by_default() {
    for role in ["administrators", "authors", "readers"] {
        assert_eq!(default_of(&format!("roles.{role}")), value("[]"), "{role}");
    }
}

#[test]
fn cfg_3_10_cfg_3_12_cfg_3_13_sgn_2_10_the_times_of_the_session() {
    assert_eq!(default_of("session.idle"), value("\"2h\""));
    assert_eq!(default_of("session.longest"), value("\"12h\""));
    assert_eq!(default_of("session.warn_idle"), value("\"2m\""));
    assert_eq!(default_of("session.warn_longest"), value("\"5m\""));
    assert_eq!(
        changed(&[("session", "idle = \"3m\"")]),
        one("/session/idle", &["5m", "24h"])
    );
    assert_eq!(
        changed(&[("session", "longest = \"8d\"")]),
        one("/session/longest", &["1h", "7d"])
    );
    assert_eq!(
        changed(&[("session", "warn_idle = \"19s\"")]),
        one("/session/warn_idle", &["20s", "10m"])
    );
    assert_eq!(
        changed(&[("session", "warn_longest = \"31m\"")]),
        one("/session/warn_longest", &["1m", "30m"])
    );
}

#[test]
fn cfg_3_15_cfg_3_16_cfg_3_17_the_limits_of_sign_in() {
    assert_eq!(default_of("sign_in.attempt_life"), value("\"10m\""));
    assert_eq!(default_of("sign_in.starts_per_address"), value("20"));
    assert_eq!(default_of("sign_in.pending_attempts"), value("10000"));
    assert_eq!(
        changed(&[("sign_in", "attempt_life = \"1m\"")]),
        one("/sign_in/attempt_life", &["2m", "30m"])
    );
    assert_eq!(
        changed(&[("sign_in", "starts_per_address = 1001")]),
        one("/sign_in/starts_per_address", &["5", "1000"])
    );
    assert_eq!(
        changed(&[("sign_in", "pending_attempts = 999")]),
        one("/sign_in/pending_attempts", &["1000", "1000000"])
    );
}

#[test]
fn cfg_3_24_sgn_2_11_keys_sessions_is_a_list_of_1_to_4_secrets() {
    assert_eq!(
        changed(&[("keys", "sessions = []")]),
        one("/keys/sessions", &[])
    );
    let five = format!("sessions = [{}]", ["{ env = \"K\" }"; 5].join(", "));
    assert_eq!(changed(&[("keys", &five)]), one("/keys/sessions", &["4"]));
    assert_eq!(
        changed(&[("keys", "sessions = [\"00ff\"]")]),
        one("/keys/sessions/0", &["env", "file"])
    );
    assert_eq!(
        changed(&[("keys", "-sessions")]),
        one("/keys", &["sessions"])
    );
}

#[test]
fn cfg_3_25_the_client_key_is_a_secret() {
    let written = changed(&[
        ("identity", "-client_secret"),
        ("identity", "client_key = \"-----BEGIN PRIVATE KEY-----\""),
    ]);
    assert_eq!(written, one("/identity/client_key", &["env", "file"]));
}

#[test]
fn cfg_4_2_sgn_2_6_the_resource_identifier_of_accipiter_is_required() {
    assert_eq!(
        places(&[("accipiter", "-resource"), ("accipiter", "x = 1")]),
        ["/accipiter/resource", "/accipiter/x"]
    );
    assert_eq!(
        minimal().text(&key("accipiter.resource")),
        Some("https://accipiter.example.com")
    );
}

#[test]
fn cfg_7_6_cfg_7_19_the_event_streams_of_a_session_and_the_life_of_capabilities() {
    assert_eq!(default_of("limits.event_streams_per_session"), value("4"));
    assert_eq!(default_of("limits.capabilities_keep"), value("\"5m\""));
    assert_eq!(
        changed(&[("limits", "event_streams_per_session = 17")]),
        one("/limits/event_streams_per_session", &["1", "16"])
    );
    assert_eq!(
        changed(&[("limits", "capabilities_keep = \"16m\"")]),
        one("/limits/capabilities_keep", &["1m", "15m"])
    );
}

#[test]
fn cfg_9_1_cfg_9_2_cfg_9_3_cfg_9_5_the_content_of_the_installation_by_default() {
    assert_eq!(default_of("language.default"), value("\"es\""));
    assert_eq!(default_of("language.locale"), value("\"es-ES\""));
    assert_eq!(effective().get("brand"), None);
    assert_eq!(effective().get("help"), None);
}
