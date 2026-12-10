//! The registry of keys (CFG-1.2).

use super::{key, registry, test_keys};
use crate::{KeySpec, Registry, Value, ValueKind, read};

#[test]
fn cfg_1_2_a_repeated_path_is_refused() {
    let mut keys = test_keys();
    keys.push(KeySpec {
        path: key("session.idle"),
        kind: ValueKind::Boolean,
        default: Some(Value::Boolean(true)),
    });
    assert!(Registry::new(keys, Vec::new()).is_err());
}

#[test]
fn cfg_1_2_a_default_outside_its_bounds_is_refused() {
    for (kind, default) in [
        (ValueKind::Integer { least: 1, most: 8 }, Value::Integer(9)),
        (ValueKind::Choice(&["path"]), Value::Choice("virtual_host")),
        (
            ValueKind::Text { least: 1, most: 2 },
            Value::Text("abc".to_owned()),
        ),
        (ValueKind::Boolean, Value::Integer(1)),
    ] {
        let keys = vec![KeySpec {
            path: key("a.b"),
            kind,
            default: Some(default),
        }];
        assert!(Registry::new(keys, Vec::new()).is_err());
    }
}

#[test]
fn cfg_1_2_the_installation_has_no_table_in_this_version() {
    let installation = Registry::installation();
    assert!(read("", &installation).is_ok());
    let refusal = read("[session]\nidle = \"2h\"\n", &installation).unwrap_err();
    let places: Vec<&str> = refusal
        .findings()
        .iter()
        .map(crate::Finding::place)
        .collect();
    assert_eq!(places, ["/session"]);
}

#[test]
fn cfg_1_2_the_test_registry_is_valid() {
    let _ = registry();
}
