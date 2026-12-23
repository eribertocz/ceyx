//! The form issuer entry of REL-3.4: one identity provider that signs people in, with Ceyx as
//! its client. Its keys are those CFG-3 gives of the table `identity`, with `id`, `name` and
//! `group_prefix`.

use std::collections::BTreeMap;

use ceyx_contracts::document::Identifier;

use super::address_host;
use crate::check::check_value;
use crate::finding::{ConfigurationCode, Finding};
use crate::installation::{IDENTITY, identity_keys};
use crate::key::{KeyPath, pointer};
use crate::kind::{KeyDefault, KeySpec, Value, ValueKind};
use crate::secret::SecretReference;

/// The keys an issuer entry requires, in byte order: what a finding at an item that is not a
/// table accepts.
pub(crate) const ISSUER_ENTRY_REQUIRED: [&str; 3] = [CLIENT_ID, ID, ISSUER];
/// The key of the identifier of an entry.
const ID: &str = "id";
/// The key of the issuer of an entry.
const ISSUER: &str = "issuer";
/// The key of the client identifier of an entry.
const CLIENT_ID: &str = "client_id";
/// The longest name and the longest prefix of the groups, in characters.
const LONGEST_TEXT: u32 = 64;

/// One identity provider that signs people in, and Ceyx as its client (REL-3.4). It holds where
/// its secret is read, never the secret.
///
/// ```
/// use ceyx_configuration::{KeyPath, Registry, Value, read};
///
/// let folder = if cfg!(windows) { "C:\\srv\\ceyx" } else { "/srv/ceyx" };
/// let file = format!(
///     r#"
/// [storage]
/// folder = '{folder}'
/// [server]
/// address = "https://ceyx.example.com"
/// tls_certificate = {{ file = "/run/ceyx/certificate.pem" }}
/// tls_key = {{ file = "/run/ceyx/key.pem" }}
/// [[identity.issuers]]
/// id = "people"
/// issuer = "https://id.example.com"
/// client_id = "ceyx"
/// client_secret = {{ env = "CLIENT_SECRET" }}
/// [keys]
/// sessions = {{ env = "SESSION_KEY" }}
/// signing = {{ env = "SIGNING_KEY" }}
/// [accipiter]
/// address = "https://accipiter.example.com"
/// "#
/// );
/// let configuration = read(&file, &Registry::installation_0_4_0()).expect("valid");
/// let issuers = KeyPath::parse("identity.issuers").expect("a key");
/// let Some([Value::IssuerEntry(entry)]) = configuration.list(&issuers) else {
///     panic!("one entry");
/// };
/// assert_eq!(entry.id().as_str(), "people");
/// assert_eq!(entry.issuer(), "https://id.example.com");
/// assert_eq!(entry.name(), "id.example.com");
/// assert_eq!(entry.client_id(), "ceyx");
/// assert!(entry.client_secret().is_some() && entry.client_key().is_none());
/// assert_eq!(entry.algorithms(), ["RS256", "PS256", "ES256", "EdDSA"]);
/// assert_eq!((entry.groups_claim(), entry.groups_from()), ("groups", "id_token"));
/// assert_eq!(entry.group_prefix(), "");
/// assert!(!entry.accepts_logout_hint());
/// assert_eq!(entry.members().len(), 10);
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IssuerEntry {
    /// The identifier of the entry, unique among the entries.
    id: Identifier,
    /// The name people see for the provider.
    name: String,
    /// The issuer, compared by exact text (SGN-1.4), unique among the entries.
    issuer: String,
    /// The client identifier of Ceyx.
    client_id: String,
    /// Where the client secret is read.
    client_secret: Option<SecretReference>,
    /// Where the client key is read (CFG-3.25).
    client_key: Option<SecretReference>,
    /// The signature algorithms of its ID tokens, in their order (CFG-3.3).
    algorithms: Vec<&'static str>,
    /// Whether it accepts `logout_hint` (CFG-3.4).
    logout_hint: bool,
    /// The claim that holds the groups (CFG-3.5).
    groups_claim: String,
    /// Where the claim is read: `id_token` or `userinfo` (CFG-3.6).
    groups_from: &'static str,
    /// What is written before each group it sends (REL-5.3).
    group_prefix: String,
}

impl IssuerEntry {
    /// The identifier of the entry, unique among the entries.
    #[must_use]
    pub const fn id(&self) -> &Identifier {
        &self.id
    }

    /// The name people see for the provider: the host of its issuer when the file writes none.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The issuer, compared by exact text (SGN-1.4).
    #[must_use]
    pub fn issuer(&self) -> &str {
        &self.issuer
    }

    /// The client identifier of Ceyx at the provider (CFG-3.2).
    #[must_use]
    pub fn client_id(&self) -> &str {
        &self.client_id
    }

    /// Where the client secret is read, when Ceyx proves itself with one (CFG-3.2).
    #[must_use]
    pub const fn client_secret(&self) -> Option<&SecretReference> {
        self.client_secret.as_ref()
    }

    /// Where the client key is read, when Ceyx proves itself with one (CFG-3.25).
    #[must_use]
    pub const fn client_key(&self) -> Option<&SecretReference> {
        self.client_key.as_ref()
    }

    /// The signature algorithms accepted in an ID token, in the order written (CFG-3.3).
    #[must_use]
    pub fn algorithms(&self) -> &[&'static str] {
        &self.algorithms
    }

    /// Whether the provider accepts `logout_hint` (CFG-3.4).
    #[must_use]
    pub const fn accepts_logout_hint(&self) -> bool {
        self.logout_hint
    }

    /// The claim that holds the groups of a person (CFG-3.5).
    #[must_use]
    pub fn groups_claim(&self) -> &str {
        &self.groups_claim
    }

    /// Where the groups are read: `id_token` or `userinfo` (CFG-3.6).
    #[must_use]
    pub const fn groups_from(&self) -> &'static str {
        self.groups_from
    }

    /// What is written before each group the provider sends; empty by default (REL-5.3).
    #[must_use]
    pub fn group_prefix(&self) -> &str {
        &self.group_prefix
    }

    /// Every key of the entry that has a value, with its value, in byte order: a secret as
    /// where it is read.
    #[must_use]
    pub fn members(&self) -> Vec<(&'static str, Value)> {
        let text = |text: &str| Value::Text(text.to_owned());
        let secret = |name, reference: &Option<SecretReference>| {
            reference.clone().map(|held| (name, Value::Secret(held)))
        };
        let algorithms = self.algorithms.iter().copied().map(Value::Choice).collect();
        let mut members = vec![
            ("algorithms", Value::List(algorithms)),
            (CLIENT_ID, text(&self.client_id)),
            ("group_prefix", text(&self.group_prefix)),
            ("groups_claim", text(&self.groups_claim)),
            ("groups_from", Value::Choice(self.groups_from)),
            (ID, text(self.id.as_str())),
            (ISSUER, Value::Address(self.issuer.clone())),
            ("logout_hint", Value::Boolean(self.logout_hint)),
            ("name", text(&self.name)),
        ];
        members.extend(secret("client_key", &self.client_key));
        members.extend(secret("client_secret", &self.client_secret));
        members.sort_by_key(|(name, _)| *name);
        members
    }

    /// The entry of the checked `values` by key, every one with a default or required there;
    /// `None` when one is missing or not of its kind, which the check of the keys excludes.
    fn of(mut values: BTreeMap<String, Value>) -> Option<Self> {
        let issuer = text_of(values.remove(ISSUER))?;
        Some(Self {
            id: Identifier::parse(&text_of(values.remove(ID))?)?,
            name: text_of(values.remove("name"))
                .unwrap_or_else(|| address_host(&issuer).to_owned()),
            client_id: text_of(values.remove(CLIENT_ID))?,
            client_secret: secret_of(values.remove("client_secret")),
            client_key: secret_of(values.remove("client_key")),
            algorithms: match values.remove("algorithms")? {
                Value::List(items) => items.iter().filter_map(choice_of).collect(),
                _ => return None,
            },
            logout_hint: values.remove("logout_hint")? == Value::Boolean(true),
            groups_claim: text_of(values.remove("groups_claim"))?,
            groups_from: choice_of(&values.remove("groups_from")?)?,
            group_prefix: text_of(values.remove("group_prefix"))?,
            issuer,
        })
    }
}

/// The text of `value`, a text or an address.
fn text_of(value: Option<Value>) -> Option<String> {
    match value? {
        Value::Text(text) | Value::Address(text) => Some(text),
        _ => None,
    }
}

/// The reference of `value`, a secret.
fn secret_of(value: Option<Value>) -> Option<SecretReference> {
    match value? {
        Value::Secret(reference) => Some(reference),
        _ => None,
    }
}

/// The word of `value`, a choice.
const fn choice_of(value: &Value) -> Option<&'static str> {
    match value {
        Value::Choice(word) => Some(word),
        _ => None,
    }
}

/// The keys of an issuer entry, ordered by name, each as if it were a key of `identity`: those
/// of CFG-3.1 to CFG-3.6 and CFG-3.25, `id`, `name` and `group_prefix` (REL-3.4).
pub(crate) fn issuer_entry_keys() -> Vec<KeySpec> {
    let key = |name, kind, default| KeySpec {
        path: KeyPath::known(IDENTITY, name),
        kind,
        default,
    };
    let text = |least| ValueKind::Text {
        least,
        most: LONGEST_TEXT,
    };
    let mut keys = identity_keys();
    keys.extend([
        key(ID, ValueKind::Identifier, KeyDefault::Required),
        key("name", text(1), KeyDefault::Optional),
        key(
            "group_prefix",
            text(0),
            KeyDefault::Constant(Value::Text(String::new())),
        ),
    ]);
    keys.sort_by(|first, second| first.path.cmp(&second.path));
    keys
}

/// The issuer entry `value` written at `place`, or every finding: one at `place`, accepting the
/// required keys, when it is not a table; otherwise one at each key it does not have, at each
/// required key left out and at each value not in its form.
pub(crate) fn check_issuer_entry(value: &toml::Value, place: &str) -> Result<Value, Vec<Finding>> {
    let whole = || {
        let required = ISSUER_ENTRY_REQUIRED.map(str::to_owned).to_vec();
        vec![invalid(place.to_owned(), required)]
    };
    let table = value.as_table().ok_or_else(whole)?;
    let keys = issuer_entry_keys();
    let mut findings: Vec<Finding> = table
        .keys()
        .filter(|name| !keys.iter().any(|spec| spec.path.key() == name.as_str()))
        .map(|name| invalid(format!("{place}{}", pointer(&[name])), Vec::new()))
        .collect();
    let mut values = BTreeMap::new();
    for spec in keys {
        let name = spec.path.key().to_owned();
        let place = format!("{place}/{name}");
        let checked = match (table.get(&name), spec.default) {
            (Some(written), _) => check_value(written, &spec.kind, &place),
            (None, KeyDefault::Constant(default)) => Ok(default),
            (None, KeyDefault::Required) => Err(vec![invalid(place, Vec::new())]),
            (None, KeyDefault::Optional) => continue,
        };
        match checked {
            Ok(value) => {
                values.insert(name, value);
            }
            Err(key_findings) => findings.extend(key_findings),
        }
    }
    if findings.is_empty() {
        IssuerEntry::of(values)
            .map(|entry| Value::IssuerEntry(Box::new(entry)))
            .ok_or_else(whole)
    } else {
        Err(findings)
    }
}

/// The findings of the item `index` of the list at `place` when it is an issuer entry whose
/// `id` or `issuer` an earlier item of `earlier` has: one at each key it repeats, accepting
/// nothing (REL-3.4).
pub(crate) fn repeated_entry(
    earlier: &[Value],
    item: &Value,
    place: &str,
    index: usize,
) -> Vec<Finding> {
    let Value::IssuerEntry(entry) = item else {
        return Vec::new();
    };
    let repeats = |same: fn(&IssuerEntry, &IssuerEntry) -> bool| {
        earlier
            .iter()
            .any(|earlier| matches!(earlier, Value::IssuerEntry(other) if same(other, entry)))
    };
    [
        (ID, repeats(|first, second| first.id == second.id)),
        (
            ISSUER,
            repeats(|first, second| first.issuer == second.issuer),
        ),
    ]
    .into_iter()
    .filter(|(_, is_repeated)| *is_repeated)
    .map(|(name, _)| invalid(format!("{place}/{index}/{name}"), Vec::new()))
    .collect()
}

/// The finding `CYX_ADM_CONFIG_INVALID` at `place`, accepting `accepted`.
const fn invalid(place: String, accepted: Vec<String>) -> Finding {
    Finding::new(ConfigurationCode::ConfigInvalid, place, accepted)
}
