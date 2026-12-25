//! The hash of the configuration a sign of life carries (STO-7.5, CFG-1.5): the SHA-256 of the
//! canonical form of the effective configuration without `server.name`, each item of `keys.*`
//! given by its identifier and each other secret by where it is read, never by its value.

use std::collections::BTreeMap;
use std::path::Path;

use ceyx_configuration::{Configuration, Credentials, Destination, KeyPath, Secrets, Value};
use ceyx_contracts::document::{DocumentIdentity, Node, SafeInteger, canonical_bytes};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::Identity;
use ceyx_crypto::sha256;
use ceyx_storage::session::KeyIdentifier;

use super::library_state::signing_keys;

/// The hash of `configuration`, the identifiers of its keys from `secrets`.
///
/// # Errors
///
/// `CYX_INTERNAL` when a key of `keys.*` is not of its form, or a number outside the integers of
/// a document, which the configuration refuses before a server starts.
pub(super) fn configuration_hash(
    configuration: &Configuration,
    secrets: &Secrets,
) -> Result<Identity, Failure> {
    let mut tables: BTreeMap<String, Vec<(String, Node)>> = BTreeMap::new();
    for (path, value) in configuration.values() {
        if (path.table(), path.key()) == ("server", "name") {
            continue;
        }
        let node = if path.table() == "keys" {
            key_identifiers(path, secrets)?
        } else {
            node_of(value)?
        };
        tables
            .entry(path.table().to_owned())
            .or_default()
            .push((path.key().to_owned(), node));
    }
    let tables = tables
        .into_iter()
        .map(|(table, members)| (table, Node::Object(members)))
        .collect();
    let bytes = canonical_bytes(&Node::Object(tables));
    Identity::parse(DocumentIdentity::of(&bytes, &sha256).as_str()).ok_or_else(Failure::internal)
}

/// The identifiers of the keys of `path`, in their order: that of SGN-4.12 for `keys.sessions`,
/// the `kid` of SGN-11.1 for `keys.signing`.
///
/// # Errors
///
/// `CYX_INTERNAL` when a key is not of its form.
fn key_identifiers(path: &KeyPath, secrets: &Secrets) -> Result<Node, Failure> {
    let identifiers: Vec<Node> = if path.key() == "signing" {
        signing_keys(secrets)?
            .iter()
            .map(|key| Node::Text(key.key_identifier().to_owned()))
            .collect()
    } else {
        secrets
            .list(path)
            .unwrap_or_default()
            .iter()
            .map(|value| {
                let key = key_bytes(value.expose()).ok_or_else(Failure::internal)?;
                let digits = KeyIdentifier::of(&key)
                    .bytes()
                    .iter()
                    .fold(String::new(), |text, byte| text + &format!("{byte:02x}"));
                Ok(Node::Text(digits))
            })
            .collect::<Result<_, Failure>>()?
    };
    Ok(Node::List(identifiers))
}

/// The 32 bytes the 64 hexadecimal digits `digits` write.
fn key_bytes(digits: &[u8]) -> Option<[u8; 32]> {
    let digits = std::str::from_utf8(digits).ok()?;
    let mut key = [0_u8; 32];
    for (index, byte) in key.iter_mut().enumerate() {
        *byte = u8::from_str_radix(digits.get(index * 2..index * 2 + 2)?, 16).ok()?;
    }
    Some(key)
}

/// `value` as a node: durations and sizes as their text, a secret as its reference.
///
/// # Errors
///
/// `CYX_INTERNAL` for an integer outside those of a document.
fn node_of(value: &Value) -> Result<Node, Failure> {
    let text = |text: &str| Node::Text(text.to_owned());
    let path = |path: &Path| Node::Text(path.to_string_lossy().into_owned());
    let member = |name: &str, node: Node| Node::Object(vec![(name.to_owned(), node)]);
    Ok(match value {
        Value::Boolean(boolean) => Node::Boolean(*boolean),
        Value::Integer(integer) => {
            Node::Integer(SafeInteger::new(*integer).ok_or_else(Failure::internal)?)
        }
        Value::Text(written) | Value::Address(written) => text(written),
        Value::Duration(duration) => text(duration.as_text()),
        Value::Size(size) => text(size.as_text()),
        Value::Choice(word) => text(word),
        Value::List(items) => Node::List(items.iter().map(node_of).collect::<Result<_, _>>()?),
        Value::Secret(reference) => match (reference.file_path(), reference.variable_name()) {
            (Some(file), _) => member("file", path(file)),
            (None, name) => member("env", text(name.unwrap_or_default())),
        },
        Value::Path(file) => path(file),
        Value::Destination(Destination::Otlp(address)) => text(address),
        Value::Destination(Destination::StandardOutput) => text("stdout"),
        Value::Credentials(Credentials::File(file)) => member("file", path(file)),
        Value::Credentials(Credentials::Environment) => text("environment"),
        Value::Credentials(Credentials::WebIdentity) => text("web_identity"),
        Value::Credentials(Credentials::Instance) => text("instance"),
        Value::ShareableGroup(shareable) => Node::Object(vec![
            ("group".to_owned(), text(shareable.group())),
            ("name".to_owned(), text(shareable.name())),
        ]),
        Value::Mapping(mapping) => Node::Object(
            mapping
                .iter()
                .map(|(group, word)| (group.clone(), text(word)))
                .collect(),
        ),
        Value::IssuerEntry(entry) => Node::Object(
            entry
                .members()
                .into_iter()
                .map(|(name, value)| Ok((name.to_owned(), node_of(&value)?)))
                .collect::<Result<_, Failure>>()?,
        ),
    })
}
