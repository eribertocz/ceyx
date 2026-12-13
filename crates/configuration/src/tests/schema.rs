//! The schema of the configuration of a registry (ADM-7.8, CFG-1.1).

use ceyx_contracts::document::{
    DocumentLimits, MaxDepth, MaxDocumentBytes, canonical_bytes, read_json_object,
};

use super::{duration, key, size};
use crate::{
    Credentials, Destination, KeyDefault, KeySpec, Registry, Value, ValueKind, schema_text,
};

/// The key `table.name` of the kind `kind`, with no default and not required.
fn optional(path: &str, kind: ValueKind) -> KeySpec {
    KeySpec {
        path: key(path),
        kind,
        default: KeyDefault::Optional,
    }
}

/// The kind of a list of at most 3 texts of 1 to 256 characters.
fn list_kind() -> ValueKind {
    ValueKind::List {
        item: Box::new(ValueKind::Text {
            least: 1,
            most: 256,
        }),
        least: 0,
        most: 3,
    }
}

/// The test registry of commands test case 10: one table, a key of each type, one with a
/// constant default and one required.
fn one_of_each() -> Registry {
    let keys = vec![
        optional("a.address", ValueKind::Address),
        KeySpec {
            path: key("a.boolean"),
            kind: ValueKind::Boolean,
            default: KeyDefault::Constant(Value::Boolean(true)),
        },
        optional("a.bucket", ValueKind::Bucket),
        optional("a.choice", ValueKind::Choice(&["path", "virtual_host"])),
        optional("a.credentials", ValueKind::Credentials),
        optional(
            "a.destination",
            ValueKind::Destination {
                standard_output: false,
            },
        ),
        optional(
            "a.duration",
            ValueKind::Duration {
                least: duration("1s"),
                most: duration("1h"),
            },
        ),
        optional("a.https_address", ValueKind::HttpsAddress),
        KeySpec {
            path: key("a.integer"),
            kind: ValueKind::Integer { least: 1, most: 8 },
            default: KeyDefault::Required,
        },
        optional("a.list", list_kind()),
        optional(
            "a.logs",
            ValueKind::Destination {
                standard_output: true,
            },
        ),
        optional("a.path", ValueKind::Path),
        optional("a.prefix", ValueKind::Prefix),
        optional("a.region", ValueKind::Region),
        optional("a.secret", ValueKind::Secret),
        optional(
            "a.size",
            ValueKind::Size {
                least: size("1KiB"),
                most: size("1GiB"),
            },
        ),
        optional("a.text", ValueKind::Text { least: 1, most: 64 }),
    ];
    Registry::new(keys, Vec::new()).unwrap()
}

#[test]
fn adm_7_8_test_case_10_the_schema_of_one_key_of_each_type() {
    let expected = concat!(
        r#"{"$id":"https://ceyx.invalid/contracts/ceyx.config.schema.json","#,
        r#""$schema":"https://json-schema.org/draft/2020-12/schema","#,
        r#""additionalProperties":false,"properties":{"a":{"additionalProperties":false,"#,
        r#""properties":{"#,
        r#""address":{"pattern":"^https?://","type":"string"},"#,
        r#""boolean":{"default":true,"type":"boolean"},"#,
        r#""bucket":{"pattern":"^[a-z0-9.-]{1,63}$","type":"string"},"#,
        r#""choice":{"enum":["path","virtual_host"]},"#,
        r#""credentials":{"anyOf":[{"enum":["environment","web_identity","instance"]},"#,
        r#"{"additionalProperties":false,"properties":{"file":{"minLength":1,"type":"string"}},"#,
        r#""required":["file"],"type":"object"}]},"#,
        r#""destination":{"pattern":"^https://","type":"string"},"#,
        r#""duration":{"pattern":"^(0|[1-9][0-9]*)(ms|s|m|h|d)$","type":"string"},"#,
        r#""https_address":{"pattern":"^https://","type":"string"},"#,
        r#""integer":{"maximum":8,"minimum":1,"type":"integer"},"#,
        r#""list":{"items":{"maxLength":256,"minLength":1,"type":"string"},"maxItems":3,"#,
        r#""type":"array"},"#,
        r#""logs":{"anyOf":[{"const":"stdout"},{"pattern":"^https://","type":"string"}]},"#,
        r#""path":{"minLength":1,"type":"string"},"#,
        r#""prefix":{"maxLength":256,"type":"string"},"#,
        r#""region":{"pattern":"^[a-z0-9.-]{1,63}$","type":"string"},"#,
        r#""secret":{"additionalProperties":false,"maxProperties":1,"minProperties":1,"#,
        r#""properties":{"env":{"pattern":"^[A-Z_][A-Z0-9_]*$","type":"string"},"#,
        r#""file":{"minLength":1,"type":"string"}},"type":"object"},"#,
        r#""size":{"pattern":"^(0|[1-9][0-9]*)(KiB|MiB|GiB)$","type":"string"},"#,
        r#""text":{"maxLength":64,"minLength":1,"type":"string"}"#,
        r#"},"required":["integer"],"type":"object"}},"#,
        r#""title":"ceyx.config (CFG)","type":"object"}"#,
    );
    assert_eq!(schema_text(&one_of_each()), expected);
}

/// The key `path` of the kind `kind`, with the constant default `default`.
fn constant(path: &str, kind: ValueKind, default: Value) -> KeySpec {
    KeySpec {
        path: key(path),
        kind,
        default: KeyDefault::Constant(default),
    }
}

/// Keys with a constant default of several kinds.
fn with_defaults() -> Vec<KeySpec> {
    vec![
        constant(
            "b.credentials",
            ValueKind::Credentials,
            Value::Credentials(Credentials::Environment),
        ),
        constant(
            "b.duration",
            ValueKind::Duration {
                least: duration("1s"),
                most: duration("1h"),
            },
            Value::Duration(duration("10s")),
        ),
        constant(
            "b.integer",
            ValueKind::Integer { least: 1, most: 8 },
            Value::Integer(5),
        ),
        constant(
            "b.list",
            list_kind(),
            Value::List(vec![Value::Text("x".to_owned())]),
        ),
        constant(
            "b.logs",
            ValueKind::Destination {
                standard_output: true,
            },
            Value::Destination(Destination::StandardOutput),
        ),
        constant("b.prefix", ValueKind::Prefix, Value::Text(String::new())),
        constant(
            "b.size",
            ValueKind::Size {
                least: size("1KiB"),
                most: size("1GiB"),
            },
            Value::Size(size("1MiB")),
        ),
    ]
}

#[test]
fn adm_7_8_a_constant_default_is_written_as_the_file_would_be_read() {
    let keys = with_defaults();
    let text = schema_text(&Registry::new(keys, Vec::new()).unwrap());
    for member in [
        r#""credentials":{"anyOf":[{"enum":["environment","web_identity","instance"]},{"additionalProperties":false,"properties":{"file":{"minLength":1,"type":"string"}},"required":["file"],"type":"object"}],"default":"environment"}"#,
        r#""duration":{"default":"10s","pattern":"#,
        r#""integer":{"default":5,"maximum":8,"#,
        r#""list":{"default":["x"],"items":"#,
        r#""logs":{"anyOf":[{"const":"stdout"},{"pattern":"^https://","type":"string"}],"default":"stdout"}"#,
        r#""prefix":{"default":"","maxLength":256,"type":"string"}"#,
        r#""size":{"default":"1MiB","pattern":"#,
    ] {
        assert!(text.contains(member), "{member}");
    }
    assert_eq!(text.matches(r#""required":"#).count(), 1);
}

#[test]
fn adm_7_8_test_case_10_the_schema_of_the_installation() {
    let text = schema_text(&Registry::installation());
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(1 << 20).unwrap(),
        depth: MaxDepth::new(64).unwrap(),
    };
    let node = read_json_object(text.as_bytes(), limits).unwrap();
    assert_eq!(canonical_bytes(&node), text.as_bytes());
    assert!(text.starts_with(concat!(
        r#"{"$id":"https://ceyx.invalid/contracts/ceyx.config.schema.json","#,
        r#""$schema":"https://json-schema.org/draft/2020-12/schema","#,
        r#""additionalProperties":false,"properties":{"observability":{"#,
        r#""additionalProperties":false,"properties":{"#,
        r#""logs":{"anyOf":[{"const":"stdout"},{"pattern":"^https://","type":"string"}],"default":"stdout"},"#,
        r#""metrics":{"pattern":"^https://","type":"string"},"#,
        r#""traces":{"pattern":"^https://","type":"string"}},"type":"object"},"#,
        r#""storage":{"additionalProperties":false,"properties":{"#,
    )));
    assert!(text.ends_with(
        r#"},"type":"object"}},"required":["storage"],"title":"ceyx.config (CFG)","type":"object"}"#
    ));
    assert_eq!(text.matches(r#""required":"#).count(), 2);
    assert!(text.contains(r#""required":["file"]"#));
    for member in [
        r#""token_service":{"pattern":"^https://","type":"string"}"#,
        r#""folder":{"minLength":1,"type":"string"}"#,
        r#""endpoint":{"pattern":"^https?://","type":"string"}"#,
        r#""region":{"default":"us-east-1","pattern":"^[a-z0-9.-]{1,63}$","type":"string"}"#,
        r#""snapshot_records":{"default":5000,"maximum":100000,"minimum":500,"type":"integer"}"#,
        r#""feed_round":{"default":"2s","pattern":"#,
        r#""cleaning":{"default":"server","enum":["server","command"]}"#,
    ] {
        assert!(text.contains(member), "{member}");
    }
}

#[test]
fn cfg_1_1_adm_7_8_the_same_registry_gives_the_same_bytes() {
    assert_eq!(
        schema_text(&Registry::installation()),
        schema_text(&Registry::installation())
    );
    assert_eq!(schema_text(&one_of_each()), schema_text(&one_of_each()));
}
