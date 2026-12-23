//! The form issuer entry of REL-3.4: one identity provider that signs people in, with Ceyx as
//! its client. Its keys are those CFG-3 gives of the table `identity`, with `id`, `name` and
//! `group_prefix`.

mod check;

use std::collections::BTreeMap;

use ceyx_contracts::document::Identifier;

use super::address_host;
use crate::kind::Value;
use crate::secret::SecretReference;

pub(crate) use check::{check_issuer_entry, issuer_entry_keys, repeated_entry};

/// The keys an issuer entry requires, in byte order: what a finding at an item that is not a
/// table accepts.
pub(crate) const ISSUER_ENTRY_REQUIRED: [&str; 3] = [CLIENT_ID, ID, ISSUER];
/// The key of the identifier of an entry.
const ID: &str = "id";
/// The key of the issuer of an entry.
const ISSUER: &str = "issuer";
/// The key of the client identifier of an entry.
const CLIENT_ID: &str = "client_id";

/// One identity provider that signs people in, and Ceyx as its client (REL-3.4). It holds where
/// its secret is read, never the secret.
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
    ///
    /// ```
    /// # use ceyx_configuration::{KeyDefault, KeyPath, KeySpec, Registry, ValueKind, read};
    /// # let path = KeyPath::parse("identity.issuers").unwrap();
    /// # let kind = ValueKind::List { item: Box::new(ValueKind::IssuerEntry), least: 1, most: 8 };
    /// # let key = KeySpec { path, kind, default: KeyDefault::Optional };
    /// # let registry = Registry::new(vec![key], Vec::new()).unwrap();
    /// # let required = "id = 'people'\nissuer = 'https://id.example.com'\nclient_id = 'ceyx'\n";
    /// # let file = format!("[[identity.issuers]]\n{required}");
    /// # let configuration = read(&file, &registry).unwrap();
    /// let entry = configuration.issuers().next().unwrap();
    /// assert_eq!(entry.id().as_str(), "people");
    /// ```
    #[must_use]
    pub const fn id(&self) -> &Identifier {
        &self.id
    }

    /// The name people see for the provider: the host of its issuer when the file writes none.
    ///
    /// ```
    /// # use ceyx_configuration::{KeyDefault, KeyPath, KeySpec, Registry, ValueKind, read};
    /// # let path = KeyPath::parse("identity.issuers").unwrap();
    /// # let kind = ValueKind::List { item: Box::new(ValueKind::IssuerEntry), least: 1, most: 8 };
    /// # let key = KeySpec { path, kind, default: KeyDefault::Optional };
    /// # let registry = Registry::new(vec![key], Vec::new()).unwrap();
    /// # let required = "id = 'people'\nissuer = 'https://id.example.com'\nclient_id = 'ceyx'\n";
    /// # let file = format!("[[identity.issuers]]\n{required}");
    /// # let configuration = read(&file, &registry).unwrap();
    /// let entry = configuration.issuers().next().unwrap();
    /// assert_eq!(entry.name(), "id.example.com");
    /// ```
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The issuer, compared by exact text (SGN-1.4).
    ///
    /// ```
    /// # use ceyx_configuration::{KeyDefault, KeyPath, KeySpec, Registry, ValueKind, read};
    /// # let path = KeyPath::parse("identity.issuers").unwrap();
    /// # let kind = ValueKind::List { item: Box::new(ValueKind::IssuerEntry), least: 1, most: 8 };
    /// # let key = KeySpec { path, kind, default: KeyDefault::Optional };
    /// # let registry = Registry::new(vec![key], Vec::new()).unwrap();
    /// # let required = "id = 'people'\nissuer = 'https://id.example.com'\nclient_id = 'ceyx'\n";
    /// # let file = format!("[[identity.issuers]]\n{required}");
    /// # let configuration = read(&file, &registry).unwrap();
    /// let entry = configuration.issuers().next().unwrap();
    /// assert_eq!(entry.issuer(), "https://id.example.com");
    /// ```
    #[must_use]
    pub fn issuer(&self) -> &str {
        &self.issuer
    }

    /// The client identifier of Ceyx at the provider (CFG-3.2).
    ///
    /// ```
    /// # use ceyx_configuration::{KeyDefault, KeyPath, KeySpec, Registry, ValueKind, read};
    /// # let path = KeyPath::parse("identity.issuers").unwrap();
    /// # let kind = ValueKind::List { item: Box::new(ValueKind::IssuerEntry), least: 1, most: 8 };
    /// # let key = KeySpec { path, kind, default: KeyDefault::Optional };
    /// # let registry = Registry::new(vec![key], Vec::new()).unwrap();
    /// # let required = "id = 'people'\nissuer = 'https://id.example.com'\nclient_id = 'ceyx'\n";
    /// # let file = format!("[[identity.issuers]]\n{required}");
    /// # let configuration = read(&file, &registry).unwrap();
    /// let entry = configuration.issuers().next().unwrap();
    /// assert_eq!(entry.client_id(), "ceyx");
    /// ```
    #[must_use]
    pub fn client_id(&self) -> &str {
        &self.client_id
    }

    /// Where the client secret is read, when Ceyx proves itself with one (CFG-3.2).
    ///
    /// ```
    /// # use ceyx_configuration::{KeyDefault, KeyPath, KeySpec, Registry, ValueKind, read};
    /// # let path = KeyPath::parse("identity.issuers").unwrap();
    /// # let kind = ValueKind::List { item: Box::new(ValueKind::IssuerEntry), least: 1, most: 8 };
    /// # let key = KeySpec { path, kind, default: KeyDefault::Optional };
    /// # let registry = Registry::new(vec![key], Vec::new()).unwrap();
    /// # let required = "id = 'people'\nissuer = 'https://id.example.com'\nclient_id = 'ceyx'\n";
    /// # let file = format!("[[identity.issuers]]\n{required}client_secret = {{ env = 'SECRET' }}");
    /// # let configuration = read(&file, &registry).unwrap();
    /// let entry = configuration.issuers().next().unwrap();
    /// assert_eq!(entry.client_secret().unwrap().variable_name(), Some("SECRET"));
    /// ```
    #[must_use]
    pub const fn client_secret(&self) -> Option<&SecretReference> {
        self.client_secret.as_ref()
    }

    /// Where the client key is read, when Ceyx proves itself with one (CFG-3.25).
    ///
    /// ```
    /// # use ceyx_configuration::{KeyDefault, KeyPath, KeySpec, Registry, ValueKind, read};
    /// # let path = KeyPath::parse("identity.issuers").unwrap();
    /// # let kind = ValueKind::List { item: Box::new(ValueKind::IssuerEntry), least: 1, most: 8 };
    /// # let key = KeySpec { path, kind, default: KeyDefault::Optional };
    /// # let registry = Registry::new(vec![key], Vec::new()).unwrap();
    /// # let required = "id = 'people'\nissuer = 'https://id.example.com'\nclient_id = 'ceyx'\n";
    /// # let file = format!("[[identity.issuers]]\n{required}client_key = {{ env = 'KEY' }}");
    /// # let configuration = read(&file, &registry).unwrap();
    /// let entry = configuration.issuers().next().unwrap();
    /// assert_eq!(entry.client_key().unwrap().variable_name(), Some("KEY"));
    /// ```
    #[must_use]
    pub const fn client_key(&self) -> Option<&SecretReference> {
        self.client_key.as_ref()
    }

    /// The signature algorithms accepted in an ID token, in the order written (CFG-3.3).
    ///
    /// ```
    /// # use ceyx_configuration::{KeyDefault, KeyPath, KeySpec, Registry, ValueKind, read};
    /// # let path = KeyPath::parse("identity.issuers").unwrap();
    /// # let kind = ValueKind::List { item: Box::new(ValueKind::IssuerEntry), least: 1, most: 8 };
    /// # let key = KeySpec { path, kind, default: KeyDefault::Optional };
    /// # let registry = Registry::new(vec![key], Vec::new()).unwrap();
    /// # let required = "id = 'people'\nissuer = 'https://id.example.com'\nclient_id = 'ceyx'\n";
    /// # let file = format!("[[identity.issuers]]\n{required}algorithms = ['ES256', 'EdDSA']");
    /// # let configuration = read(&file, &registry).unwrap();
    /// let entry = configuration.issuers().next().unwrap();
    /// assert_eq!(entry.algorithms(), ["ES256", "EdDSA"]);
    /// ```
    #[must_use]
    pub fn algorithms(&self) -> &[&'static str] {
        &self.algorithms
    }

    /// Whether the provider accepts `logout_hint` (CFG-3.4).
    ///
    /// ```
    /// # use ceyx_configuration::{KeyDefault, KeyPath, KeySpec, Registry, ValueKind, read};
    /// # let path = KeyPath::parse("identity.issuers").unwrap();
    /// # let kind = ValueKind::List { item: Box::new(ValueKind::IssuerEntry), least: 1, most: 8 };
    /// # let key = KeySpec { path, kind, default: KeyDefault::Optional };
    /// # let registry = Registry::new(vec![key], Vec::new()).unwrap();
    /// # let required = "id = 'people'\nissuer = 'https://id.example.com'\nclient_id = 'ceyx'\n";
    /// # let file = format!("[[identity.issuers]]\n{required}logout_hint = true");
    /// # let configuration = read(&file, &registry).unwrap();
    /// let entry = configuration.issuers().next().unwrap();
    /// assert!(entry.accepts_logout_hint());
    /// ```
    #[must_use]
    pub const fn accepts_logout_hint(&self) -> bool {
        self.logout_hint
    }

    /// The claim that holds the groups of a person (CFG-3.5).
    ///
    /// ```
    /// # use ceyx_configuration::{KeyDefault, KeyPath, KeySpec, Registry, ValueKind, read};
    /// # let path = KeyPath::parse("identity.issuers").unwrap();
    /// # let kind = ValueKind::List { item: Box::new(ValueKind::IssuerEntry), least: 1, most: 8 };
    /// # let key = KeySpec { path, kind, default: KeyDefault::Optional };
    /// # let registry = Registry::new(vec![key], Vec::new()).unwrap();
    /// # let required = "id = 'people'\nissuer = 'https://id.example.com'\nclient_id = 'ceyx'\n";
    /// # let file = format!("[[identity.issuers]]\n{required}");
    /// # let configuration = read(&file, &registry).unwrap();
    /// let entry = configuration.issuers().next().unwrap();
    /// assert_eq!(entry.groups_claim(), "groups");
    /// ```
    #[must_use]
    pub fn groups_claim(&self) -> &str {
        &self.groups_claim
    }

    /// Where the groups are read: `id_token` or `userinfo` (CFG-3.6).
    ///
    /// ```
    /// # use ceyx_configuration::{KeyDefault, KeyPath, KeySpec, Registry, ValueKind, read};
    /// # let path = KeyPath::parse("identity.issuers").unwrap();
    /// # let kind = ValueKind::List { item: Box::new(ValueKind::IssuerEntry), least: 1, most: 8 };
    /// # let key = KeySpec { path, kind, default: KeyDefault::Optional };
    /// # let registry = Registry::new(vec![key], Vec::new()).unwrap();
    /// # let required = "id = 'people'\nissuer = 'https://id.example.com'\nclient_id = 'ceyx'\n";
    /// # let file = format!("[[identity.issuers]]\n{required}groups_from = 'userinfo'");
    /// # let configuration = read(&file, &registry).unwrap();
    /// let entry = configuration.issuers().next().unwrap();
    /// assert_eq!(entry.groups_from(), "userinfo");
    /// ```
    #[must_use]
    pub const fn groups_from(&self) -> &'static str {
        self.groups_from
    }

    /// What is written before each group the provider sends; empty by default (REL-5.3).
    ///
    /// ```
    /// # use ceyx_configuration::{KeyDefault, KeyPath, KeySpec, Registry, ValueKind, read};
    /// # let path = KeyPath::parse("identity.issuers").unwrap();
    /// # let kind = ValueKind::List { item: Box::new(ValueKind::IssuerEntry), least: 1, most: 8 };
    /// # let key = KeySpec { path, kind, default: KeyDefault::Optional };
    /// # let registry = Registry::new(vec![key], Vec::new()).unwrap();
    /// # let required = "id = 'people'\nissuer = 'https://id.example.com'\nclient_id = 'ceyx'\n";
    /// # let file = format!("[[identity.issuers]]\n{required}group_prefix = 'people/'");
    /// # let configuration = read(&file, &registry).unwrap();
    /// let entry = configuration.issuers().next().unwrap();
    /// assert_eq!(entry.group_prefix(), "people/");
    /// ```
    #[must_use]
    pub fn group_prefix(&self) -> &str {
        &self.group_prefix
    }

    /// Every key of the entry that has a value, with its value, in byte order: a secret as
    /// where it is read.
    ///
    /// ```
    /// # use ceyx_configuration::{KeyDefault, KeyPath, KeySpec, Registry, ValueKind, read};
    /// # let path = KeyPath::parse("identity.issuers").unwrap();
    /// # let kind = ValueKind::List { item: Box::new(ValueKind::IssuerEntry), least: 1, most: 8 };
    /// # let key = KeySpec { path, kind, default: KeyDefault::Optional };
    /// # let registry = Registry::new(vec![key], Vec::new()).unwrap();
    /// # let required = "id = 'people'\nissuer = 'https://id.example.com'\nclient_id = 'ceyx'\n";
    /// # let file = format!("[[identity.issuers]]\n{required}");
    /// # let configuration = read(&file, &registry).unwrap();
    /// let entry = configuration.issuers().next().unwrap();
    /// assert!(entry.members().iter().any(|(name, _)| *name == "issuer"));
    /// ```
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
