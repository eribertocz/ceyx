//! The registry of keys (CFG-1.2).

use super::{key, registry, test_keys};
use crate::{KeyDefault, KeyPath, KeySpec, Registry, Value, ValueKind};

#[test]
fn cfg_1_2_a_repeated_path_is_refused() {
    let mut keys = test_keys();
    keys.push(KeySpec {
        path: key("session.idle"),
        kind: ValueKind::Boolean,
        default: KeyDefault::Constant(Value::Boolean(true)),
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
            default: KeyDefault::Constant(default),
        }];
        assert!(Registry::new(keys, Vec::new()).is_err());
    }
}

#[test]
fn cfg_1_1_the_installation_is_a_valid_registry() {
    let installation = Registry::installation();
    assert!(Registry::new(installation.keys().to_vec(), Vec::new()).is_ok());
    for spec in installation.keys() {
        assert_eq!(
            KeyPath::parse(spec.path.as_str()).as_ref(),
            Some(&spec.path)
        );
    }
    assert_eq!(installation.keys().len(), 3 + 17);
    assert_eq!(installation.required_tables(), ["storage"]);
}

#[test]
fn cfg_1_2_the_test_registry_is_valid() {
    let _ = registry();
}
