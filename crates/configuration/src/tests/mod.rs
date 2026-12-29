//! The tests of the configuration, on one test registry built here (issue #28).

mod effective;
mod keys;
mod reading;
mod registry;
mod secret;

mod forms;
mod installation;
mod schema;
mod version_0_2_0;
mod version_0_3_0;
mod version_0_4_0;
mod version_0_5_0;

use crate::{
    Configuration, ConfigurationRefusal, Duration, Finding, KeyDefault, KeyPath, KeySpec, Registry,
    Size, Value, ValueKind, read,
};

/// The key `path`.
fn key(path: &str) -> KeyPath {
    KeyPath::parse(path).unwrap()
}

/// The duration `text`.
fn duration(text: &str) -> Duration {
    Duration::parse(text).unwrap()
}

/// The size `text`.
fn size(text: &str) -> Size {
    Size::parse(text).unwrap()
}

/// The cross rule of the test registry: `session.longest` is not under `session.idle`.
fn longest_not_under_idle(configuration: &Configuration) -> Vec<Finding> {
    let idle = configuration.duration(&key("session.idle"));
    let longest = configuration.duration(&key("session.longest"));
    match (idle, longest) {
        (Some(idle), Some(longest)) if longest < idle => {
            vec![Finding::invalid(&key("session.longest"), Vec::new())]
        }
        _ => Vec::new(),
    }
}

/// The keys of the table `session` of the test registry.
fn session_keys() -> Vec<KeySpec> {
    vec![
        KeySpec {
            path: key("session.idle"),
            kind: ValueKind::Duration {
                least: duration("5m"),
                most: duration("24h"),
            },
            default: KeyDefault::Constant(Value::Duration(duration("2h"))),
        },
        KeySpec {
            path: key("session.longest"),
            kind: ValueKind::Duration {
                least: duration("1h"),
                most: duration("7d"),
            },
            default: KeyDefault::Constant(Value::Duration(duration("12h"))),
        },
    ]
}

/// The keys of the table `server` of the test registry.
fn server_keys() -> Vec<KeySpec> {
    vec![
        KeySpec {
            path: key("server.address"),
            kind: ValueKind::Text {
                least: 1,
                most: 200,
            },
            default: KeyDefault::Required,
        },
        KeySpec {
            path: key("server.name"),
            kind: ValueKind::Text { least: 1, most: 64 },
            default: KeyDefault::Constant(Value::Text("ceyx".to_owned())),
        },
    ]
}

/// The keys of the tables `limits`, `storage` and `maps` of the test registry.
fn limit_keys() -> Vec<KeySpec> {
    vec![
        KeySpec {
            path: key("limits.panel_calls"),
            kind: ValueKind::Integer { least: 1, most: 8 },
            default: KeyDefault::Constant(Value::Integer(2)),
        },
        KeySpec {
            path: key("storage.addressing"),
            kind: ValueKind::Choice(&["path", "virtual_host"]),
            default: KeyDefault::Constant(Value::Choice("path")),
        },
        KeySpec {
            path: key("maps.boundary_set_size"),
            kind: ValueKind::Size {
                least: size("1MiB"),
                most: size("500MiB"),
            },
            default: KeyDefault::Constant(Value::Size(size("50MiB"))),
        },
    ]
}

/// The keys of the tables `roles` and `identity` of the test registry.
fn people_keys() -> Vec<KeySpec> {
    vec![
        KeySpec {
            path: key("roles.authors"),
            kind: ValueKind::List {
                item: Box::new(ValueKind::Text {
                    least: 1,
                    most: 256,
                }),
                least: 0,
                most: 3,
            },
            default: KeyDefault::Constant(Value::List(Vec::new())),
        },
        KeySpec {
            path: key("identity.client_secret"),
            kind: ValueKind::Secret,
            default: KeyDefault::Required,
        },
    ]
}

/// The keys of the test registry.
fn test_keys() -> Vec<KeySpec> {
    [session_keys(), server_keys(), limit_keys(), people_keys()].concat()
}

/// The test registry of issue #28.
fn registry() -> Registry {
    Registry::new(test_keys(), vec![longest_not_under_idle]).unwrap()
}

/// The refusal of `text` read against the test registry.
fn refusal(text: &str) -> ConfigurationRefusal {
    read(text, &registry()).unwrap_err()
}

/// The places of the findings of `text`, in their order.
fn places(text: &str) -> Vec<String> {
    refusal(text)
        .findings()
        .iter()
        .map(|finding| finding.place().to_owned())
        .collect()
}

/// The one finding of `text`, which is `CYX_ADM_CONFIG_INVALID`.
fn only_finding(text: &str) -> Finding {
    let refusal = refusal(text);
    assert_eq!(refusal.findings().len(), 1, "{text}");
    let finding = refusal.findings()[0].clone();
    assert_eq!(finding.code().as_str(), "CYX_ADM_CONFIG_INVALID");
    finding
}
