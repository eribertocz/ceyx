//! The schema of the configuration of a registry (ADM-7.8, CFG-1.1).

use std::collections::BTreeMap;

use ceyx_contracts::document::{Node, SafeInteger, canonical_bytes};

use crate::forms::{
    CREDENTIAL_WORDS, Credentials, Destination, LONGEST_GROUP, LONGEST_PREFIX, LONGEST_VERSION,
    STANDARD_OUTPUT, issuer_entry_keys, shareable_group_kinds,
};
use crate::kind::{KeyDefault, KeySpec, Value, ValueKind};
use crate::registry::Registry;

/// The `$schema` of the schema (ADM-7.8).
const DIALECT: &str = "https://json-schema.org/draft/2020-12/schema";
/// The `$id` of the schema (ADM-7.8).
const IDENTIFIER: &str = "https://ceyx.invalid/contracts/ceyx.config.schema.json";
/// The `title` of the schema (ADM-7.8).
const TITLE: &str = "ceyx.config (CFG)";
/// The pattern of a duration (CFG-1.3).
const DURATION_PATTERN: &str = "^(0|[1-9][0-9]*)(ms|s|m|h|d)$";
/// The pattern of a size (CFG-1.3).
const SIZE_PATTERN: &str = "^(0|[1-9][0-9]*)(KiB|MiB|GiB)$";
/// The pattern of an address.
const ADDRESS_PATTERN: &str = "^https?://";
/// The pattern of an https address and of an OTLP destination.
const HTTPS_PATTERN: &str = "^https://";
/// The pattern of a bucket and of a region.
const STORAGE_NAME_PATTERN: &str = "^[a-z0-9.-]{1,63}$";
/// The pattern of a color (CFG-1.7).
const COLOR_PATTERN: &str = "^#[0-9a-f]{6}$";
/// The pattern of the name of an environment variable (CFG-1.4).
const VARIABLE_PATTERN: &str = "^[A-Z_][A-Z0-9_]*$";

/// The pattern of a version (CFG-1.7).
const VERSION_PATTERN: &str = r"^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$";
/// The pattern of an identifier (CON-1.6).
const IDENTIFIER_PATTERN: &str = "^[a-z][a-z0-9_]{1,63}$";

/// The schema of the configuration of `registry` as JSON text in canonical form (CON-1.5),
/// exactly as ADM-7.8 says: one member per table, one per key, `required` left out when
/// empty, `default` only for a constant default. The rules over several keys are not in it.
/// The same registry always gives the same bytes (ENG-4.1).
///
/// ```
/// use ceyx_configuration::{Registry, schema_text};
///
/// let schema = schema_text(&Registry::installation());
/// assert!(schema.contains(r#""required":["storage"]"#));
/// assert_eq!(schema, schema_text(&Registry::installation()));
/// ```
#[must_use]
pub fn schema_text(registry: &Registry) -> String {
    let mut tables: BTreeMap<&str, Vec<&KeySpec>> = BTreeMap::new();
    for spec in registry.keys() {
        tables.entry(spec.path.table()).or_default().push(spec);
    }
    let properties = tables
        .into_iter()
        .map(|(table, keys)| (table.to_owned(), table_node(&keys)))
        .collect();
    let mut members = vec![
        member("$schema", text(DIALECT)),
        member("$id", text(IDENTIFIER)),
        member("title", text(TITLE)),
        member("type", text("object")),
        member("additionalProperties", Node::Boolean(false)),
        member("properties", Node::Object(properties)),
    ];
    push_required(&mut members, registry.required_tables());
    String::from_utf8_lossy(&canonical_bytes(&Node::Object(members))).into_owned()
}

/// The schema of a table of `keys`.
fn table_node(keys: &[&KeySpec]) -> Node {
    Node::Object(table_members(keys))
}

/// The members of the schema of a table of `keys`.
fn table_members(keys: &[&KeySpec]) -> Vec<(String, Node)> {
    let properties = keys
        .iter()
        .map(|spec| (spec.path.key().to_owned(), key_node(spec)))
        .collect();
    let mut members = vec![
        member("type", text("object")),
        member("additionalProperties", Node::Boolean(false)),
        member("properties", Node::Object(properties)),
    ];
    let required: Vec<&str> = keys
        .iter()
        .filter(|spec| spec.default == KeyDefault::Required)
        .map(|spec| spec.path.key())
        .collect();
    push_required(&mut members, &required);
    members
}

/// The schema of the key `spec`: that of its kind, with `default` when it is a constant.
fn key_node(spec: &KeySpec) -> Node {
    let mut members = kind_members(&spec.kind);
    if let KeyDefault::Constant(default) = &spec.default {
        members.push(member("default", value_node(default)));
    }
    Node::Object(members)
}

/// The members of the schema of `kind` (ADM-7.8).
fn kind_members(kind: &ValueKind) -> Vec<(String, Node)> {
    match kind {
        ValueKind::Boolean => vec![member("type", text("boolean"))],
        ValueKind::Integer { least, most } => vec![
            member("type", text("integer")),
            member("minimum", integer(*least)),
            member("maximum", integer(*most)),
        ],
        ValueKind::Text { least, most } => text_members(*least, *most),
        ValueKind::Duration { .. } => string_pattern(DURATION_PATTERN),
        ValueKind::Size { .. } => string_pattern(SIZE_PATTERN),
        ValueKind::Choice(words) => vec![member("enum", words_node(words))],
        ValueKind::List { item, least, most } => list_members(item, *least, *most),
        ValueKind::Subset(words) => subset_members(words),
        ValueKind::ListeningAddress | ValueKind::Network | ValueKind::IpAddress => {
            vec![member("type", text("string"))]
        }
        ValueKind::Color => string_pattern(COLOR_PATTERN),
        ValueKind::Secret => secret_members(),
        ValueKind::Path => path_members(),
        ValueKind::Address => string_pattern(ADDRESS_PATTERN),
        ValueKind::HttpsAddress
        | ValueKind::Issuer
        | ValueKind::Destination {
            standard_output: false,
        } => string_pattern(HTTPS_PATTERN),
        ValueKind::Destination {
            standard_output: true,
        } => any_of(
            vec![member("const", text(STANDARD_OUTPUT))],
            string_pattern(HTTPS_PATTERN),
        ),
        ValueKind::Credentials => credentials_members(),
        ValueKind::Bucket | ValueKind::Region => string_pattern(STORAGE_NAME_PATTERN),
        ValueKind::Prefix => vec![
            member("type", text("string")),
            member("maxLength", integer(i64::from(LONGEST_PREFIX))),
        ],
        ValueKind::ShareableGroup => shareable_group_members(),
        ValueKind::PathOrSecret => any_of(path_members(), secret_members()),
        ValueKind::Secrets { most } => {
            any_of(secret_members(), list_members(&ValueKind::Secret, 1, *most))
        }
        ValueKind::Mapping { words, most } => mapping_members(words, *most),
        ValueKind::IssuerEntry => table_members(&issuer_entry_keys().iter().collect::<Vec<_>>()),
        ValueKind::Version => version_members(),
        ValueKind::Identifier => string_pattern(IDENTIFIER_PATTERN),
    }
}

/// The members of the schema of a text of `least` to `most` characters.
fn text_members(least: u32, most: u32) -> Vec<(String, Node)> {
    vec![
        member("type", text("string")),
        member("minLength", integer(i64::from(least))),
        member("maxLength", integer(i64::from(most))),
    ]
}

/// The members of the schema of a version (CFG-1.7).
fn version_members() -> Vec<(String, Node)> {
    let mut members = string_pattern(VERSION_PATTERN);
    members.push(member("maxLength", integer(i64::from(LONGEST_VERSION))));
    members
}

/// The members of the schema of a value that is of `first` or of `second`.
fn any_of(first: Vec<(String, Node)>, second: Vec<(String, Node)>) -> Vec<(String, Node)> {
    let kinds = vec![Node::Object(first), Node::Object(second)];
    vec![member("anyOf", Node::List(kinds))]
}

/// The members of the schema of a table that gives one of `words` to each of at most `most`
/// groups (REL-3.5).
fn mapping_members(words: &[&str], most: u32) -> Vec<(String, Node)> {
    let group = vec![
        member("minLength", integer(1)),
        member("maxLength", integer(i64::from(LONGEST_GROUP))),
    ];
    let word = vec![member("enum", words_node(words))];
    vec![
        member("type", text("object")),
        member("maxProperties", integer(i64::from(most))),
        member("propertyNames", Node::Object(group)),
        member("additionalProperties", Node::Object(word)),
    ]
}

/// The members of the schema of a list of `least` to `most` items of the kind `item`;
/// `minItems` only when a list must have items.
fn list_members(item: &ValueKind, least: u32, most: u32) -> Vec<(String, Node)> {
    let mut members = vec![member("type", text("array"))];
    if least > 0 {
        members.push(member("minItems", integer(i64::from(least))));
    }
    members.push(member("maxItems", integer(i64::from(most))));
    members.push(member("items", Node::Object(kind_members(item))));
    members
}

/// The members of the schema of a subset of `words`: an array of at least one of them, each
/// once.
fn subset_members(words: &[&str]) -> Vec<(String, Node)> {
    vec![
        member("type", text("array")),
        member("minItems", integer(1)),
        member("uniqueItems", Node::Boolean(true)),
        member(
            "items",
            Node::Object(vec![member("enum", words_node(words))]),
        ),
    ]
}

/// The members of the schema of a secret (ADM-7.8).
fn secret_members() -> Vec<(String, Node)> {
    let properties = vec![
        member("env", Node::Object(string_pattern(VARIABLE_PATTERN))),
        member("file", Node::Object(path_members())),
    ];
    vec![
        member("type", text("object")),
        member("additionalProperties", Node::Boolean(false)),
        member("minProperties", integer(1)),
        member("maxProperties", integer(1)),
        member("properties", Node::Object(properties)),
    ]
}

/// The members of the schema of a shareable group: an object of exactly `group` and `name`,
/// each a string of its bounds (CFG-1.7).
fn shareable_group_members() -> Vec<(String, Node)> {
    let kinds = shareable_group_kinds();
    let names: Vec<&str> = kinds.iter().map(|(name, _)| *name).collect();
    let properties = kinds
        .iter()
        .map(|(name, kind)| member(name, Node::Object(kind_members(kind))))
        .collect();
    vec![
        member("type", text("object")),
        member("additionalProperties", Node::Boolean(false)),
        member("required", words_node(&names)),
        member("properties", Node::Object(properties)),
    ]
}

/// The members of the schema of credentials (ADM-7.8).
fn credentials_members() -> Vec<(String, Node)> {
    let words = Node::Object(vec![member("enum", words_node(&CREDENTIAL_WORDS))]);
    let file = Node::Object(vec![
        member("type", text("object")),
        member("additionalProperties", Node::Boolean(false)),
        member("required", Node::List(vec![text("file")])),
        member(
            "properties",
            Node::Object(vec![member("file", Node::Object(path_members()))]),
        ),
    ]);
    vec![member("anyOf", Node::List(vec![words, file]))]
}

/// The members of the schema of a path: a string of at least one character.
fn path_members() -> Vec<(String, Node)> {
    vec![
        member("type", text("string")),
        member("minLength", integer(1)),
    ]
}

/// The members of the schema of a string of `pattern`.
fn string_pattern(pattern: &str) -> Vec<(String, Node)> {
    vec![
        member("type", text("string")),
        member("pattern", text(pattern)),
    ]
}

/// The default `value` as the TOML file would be read: a string for a duration, a size, a
/// choice, a text, a path, an address or a word; a number; a boolean; an array for a list; an
/// object for a table.
fn value_node(value: &Value) -> Node {
    match value {
        Value::Boolean(boolean) => Node::Boolean(*boolean),
        Value::Integer(value) => integer(*value),
        Value::Text(value)
        | Value::Address(value)
        | Value::Destination(Destination::Otlp(value)) => text(value),
        Value::Duration(duration) => text(duration.as_text()),
        Value::Size(size) => text(size.as_text()),
        Value::Choice(word) => text(word),
        Value::List(items) => Node::List(items.iter().map(value_node).collect()),
        Value::Secret(reference) => {
            let file = reference
                .file_path()
                .map(|path| member("file", text(&path.to_string_lossy())));
            let variable = reference
                .variable_name()
                .map(|name| member("env", text(name)));
            Node::Object(file.into_iter().chain(variable).collect())
        }
        Value::Path(path) => text(&path.to_string_lossy()),
        Value::Destination(Destination::StandardOutput) => text(STANDARD_OUTPUT),
        Value::Credentials(Credentials::File(path)) => {
            Node::Object(vec![member("file", text(&path.to_string_lossy()))])
        }
        Value::Credentials(credentials) => text(credentials.word().unwrap_or_default()),
        Value::ShareableGroup(shareable) => Node::Object(vec![
            member("group", text(shareable.group())),
            member("name", text(shareable.name())),
        ]),
        Value::Mapping(mapping) => Node::Object(
            mapping
                .iter()
                .map(|(group, word)| member(group, text(word)))
                .collect(),
        ),
        Value::IssuerEntry(entry) => Node::Object(
            entry
                .members()
                .iter()
                .map(|(name, value)| member(name, value_node(value)))
                .collect(),
        ),
    }
}

/// Adds `required` with `names` to `members`, unless there is none.
fn push_required(members: &mut Vec<(String, Node)>, names: &[&str]) {
    if !names.is_empty() {
        members.push(member("required", words_node(names)));
    }
}

/// The list of the strings `words`, in their order.
fn words_node(words: &[&str]) -> Node {
    Node::List(words.iter().map(|word| text(word)).collect())
}

/// The member `name` holding `value`.
fn member(name: &str, value: Node) -> (String, Node) {
    (name.to_owned(), value)
}

/// The string `value`.
fn text(value: &str) -> Node {
    Node::Text(value.to_owned())
}

/// The integer `value`. [`Registry::new`] refuses a bound that is not a safe integer and a
/// default outside its bounds, and the tests check the registry of the installation, so
/// `value` is always one; the text is never written.
fn integer(value: i64) -> Node {
    SafeInteger::new(value).map_or_else(|| Node::Text(value.to_string()), Node::Integer)
}
