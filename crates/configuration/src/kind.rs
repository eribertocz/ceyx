//! The kinds of value of a key, the checked values and the keys of a registry (CFG-1.2,
//! CFG-1.3).

use std::collections::BTreeMap;
use std::path::PathBuf;

use crate::duration::Duration;
use crate::forms::{
    CREDENTIAL_WORDS, Credentials, Destination, ISSUER_ENTRY_REQUIRED, IssuerEntry, LONGEST_PORT,
    LONGEST_PREFIX, SHAREABLE_GROUP_KEYS, STANDARD_OUTPUT, ShareableGroup, identifier_accepted,
    storage_name_accepted,
};
use crate::key::KeyPath;
use crate::secret::SecretReference;
use crate::size::Size;

/// The kind of value a key holds, with its bounds; every bound is inclusive (CFG-1.3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ValueKind {
    /// A TOML boolean.
    Boolean,
    /// A TOML integer from `least` to `most`; a TOML float is the wrong type.
    Integer {
        /// The least value accepted.
        least: i64,
        /// The greatest value accepted.
        most: i64,
    },
    /// A TOML string whose length in Unicode code points is from `least` to `most`.
    Text {
        /// The least length accepted.
        least: u32,
        /// The greatest length accepted.
        most: u32,
    },
    /// A TOML string in the form of a [`Duration`], from `least` to `most`.
    Duration {
        /// The least duration accepted.
        least: Duration,
        /// The greatest duration accepted.
        most: Duration,
    },
    /// A TOML string in the form of a [`Size`], from `least` to `most`.
    Size {
        /// The least size accepted.
        least: Size,
        /// The greatest size accepted.
        most: Size,
    },
    /// A TOML string equal to one of the words, given in their order.
    Choice(&'static [&'static str]),
    /// A TOML array of `least` to `most` items, each of the kind `item`. A repeated item is
    /// not a finding (CFG-1.7).
    List {
        /// The kind of every item.
        item: Box<ValueKind>,
        /// The least number of items accepted.
        least: u32,
        /// The greatest number of items accepted.
        most: u32,
    },
    /// A TOML array of a subset of the words, never empty and with no word twice
    /// (CFG-1.7, CFG-3.3).
    Subset(&'static [&'static str]),
    /// A reference to a secret, `{ file = "<path>" }` or `{ env = "<NAME>" }` (CFG-1.4).
    Secret,
    /// A path: 1 to 4 096 bytes, absolute on the platform (CFG-1.7).
    Path,
    /// An absolute `http` or `https` address with a host, an optional port and no path but
    /// `/` (CFG-1.7).
    Address,
    /// An [`ValueKind::Address`] whose scheme is `https` (CFG-1.7).
    HttpsAddress,
    /// An issuer: an `https` address with a host, an optional port, an optional path and no
    /// user, query or fragment (CFG-1.7, CFG-3.1).
    Issuer,
    /// A destination of logs, traces or metrics: an OTLP `https` address, or `stdout` when
    /// `standard_output` (CFG-1.7, ADM-6.8).
    Destination {
        /// Whether `stdout` is accepted: only for `observability.logs`.
        standard_output: bool,
    },
    /// A listening address: `<IPv4>:<port>` or `[<IPv6>]:<port>`, the port 1 to 65 535
    /// (CFG-1.7).
    ListeningAddress,
    /// A network: an IPv4 or IPv6 address, or a network in CIDR form whose bits after the
    /// prefix are zero; never a name (CFG-1.7).
    Network,
    /// A color: `#` and six lowercase hexadecimal digits (CFG-1.7).
    Color,
    /// The credentials of object storage: a word or `{ file = "<path>" }` (CFG-1.7).
    Credentials,
    /// A bucket: 1 to 63 characters of `a`–`z`, `0`–`9`, `-` and `.` (CFG-1.7).
    Bucket,
    /// A region, in the form of a [`ValueKind::Bucket`] (CFG-1.7).
    Region,
    /// A prefix: empty, or 1 to 256 characters in the form of an object name (CFG-1.7,
    /// STO-4.11).
    Prefix,
    /// A shareable group: the table `{ group = "<group>", name = "<text>" }` (CFG-1.7,
    /// CFG-3.8).
    ShareableGroup,
    /// An IPv4 or IPv6 address, never a name nor with a port (REL-3.1).
    IpAddress,
    /// A [`ValueKind::Secret`], or an absolute path in place of `{ file = "<path>" }`
    /// (REL-3.2).
    PathOrSecret,
    /// A [`ValueKind::Secret`] alone, which is a list of one, or a list of 1 to `most` of them
    /// (REL-3.6).
    Secrets {
        /// The greatest number of secrets accepted.
        most: u32,
    },
    /// A TOML table that gives one of the words to each of at most `most` groups, each of 1 to
    /// 256 characters (REL-3.5).
    Mapping {
        /// The words accepted, in their order.
        words: &'static [&'static str],
        /// The greatest number of groups accepted.
        most: u32,
    },
    /// An issuer entry, a TOML table (REL-3.4).
    IssuerEntry,
    /// A version, `MAJOR.MINOR.PATCH` of at most 40 characters (CFG-1.7).
    Version,
    /// An identifier in the form of the contracts, 2 to 64 characters of `a`–`z`, `0`–`9` and
    /// `_` that start with a letter (CON-1.6, REL-3.4).
    Identifier,
}

impl ValueKind {
    /// The texts a finding about this kind gives as accepted (issue #28, 2.3; CFG-1.7): the
    /// bounds of a range, the words of a choice, the greatest length of a list, the two
    /// booleans, the two forms of a secret, or the `accepted` of a form of CFG-1.7.
    pub(crate) fn accepted(&self) -> Vec<String> {
        match self {
            Self::Boolean => vec!["false".to_owned(), "true".to_owned()],
            Self::Integer { least, most } => vec![least.to_string(), most.to_string()],
            Self::Text { least, most } => vec![least.to_string(), most.to_string()],
            Self::Duration { least, most } => {
                vec![least.as_text().to_owned(), most.as_text().to_owned()]
            }
            Self::Size { least, most } => {
                vec![least.as_text().to_owned(), most.as_text().to_owned()]
            }
            Self::Choice(words) => words.iter().map(|word| (*word).to_owned()).collect(),
            Self::List { most, .. } | Self::Mapping { most, .. } => vec![most.to_string()],
            Self::Subset(words) => words.iter().map(|word| (*word).to_owned()).collect(),
            Self::ListeningAddress => vec!["1".to_owned(), LONGEST_PORT.to_string()],
            Self::Secret | Self::PathOrSecret | Self::Secrets { .. } => {
                vec!["env".to_owned(), "file".to_owned()]
            }
            Self::Path | Self::Network | Self::Color | Self::IpAddress | Self::Version => {
                Vec::new()
            }
            Self::Address => vec!["http".to_owned(), "https".to_owned()],
            Self::HttpsAddress
            | Self::Issuer
            | Self::Destination {
                standard_output: false,
            } => {
                vec!["https".to_owned()]
            }
            Self::Destination {
                standard_output: true,
            } => {
                vec![STANDARD_OUTPUT.to_owned(), "https".to_owned()]
            }
            Self::Credentials => CREDENTIAL_WORDS
                .iter()
                .chain(&["file"])
                .map(|word| (*word).to_owned())
                .collect(),
            Self::Bucket | Self::Region => storage_name_accepted(),
            Self::Prefix => vec!["0".to_owned(), LONGEST_PREFIX.to_string()],
            Self::ShareableGroup => SHAREABLE_GROUP_KEYS.map(str::to_owned).to_vec(),
            Self::IssuerEntry => ISSUER_ENTRY_REQUIRED.map(str::to_owned).to_vec(),
            Self::Identifier => identifier_accepted(),
        }
    }
}

/// A checked value: one variant for each [`ValueKind`], except that an address, an https
/// address and an issuer are all [`Value::Address`]; a bucket, a region, a prefix, a listening
/// address, an IP address, a network, a color, a version and an identifier are [`Value::Text`]; a
/// path in place of a secret is a [`Value::Secret`]; and a subset is a [`Value::List`] of
/// [`Value::Choice`], secrets one of [`Value::Secret`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    /// The value of a [`ValueKind::Boolean`].
    Boolean(bool),
    /// The value of a [`ValueKind::Integer`].
    Integer(i64),
    /// The value of a [`ValueKind::Text`].
    Text(String),
    /// The value of a [`ValueKind::Duration`].
    Duration(Duration),
    /// The value of a [`ValueKind::Size`].
    Size(Size),
    /// The value of a [`ValueKind::Choice`]: one of its words.
    Choice(&'static str),
    /// The value of a [`ValueKind::List`]: its items in their order.
    List(Vec<Value>),
    /// The value of a [`ValueKind::Secret`]: the reference, never the secret.
    Secret(SecretReference),
    /// The value of a [`ValueKind::Path`], as written.
    Path(PathBuf),
    /// The value of a [`ValueKind::Address`], [`ValueKind::HttpsAddress`] or
    /// [`ValueKind::Issuer`], as written.
    Address(String),
    /// The value of a [`ValueKind::Destination`].
    Destination(Destination),
    /// The value of a [`ValueKind::Credentials`].
    Credentials(Credentials),
    /// The value of a [`ValueKind::ShareableGroup`].
    ShareableGroup(ShareableGroup),
    /// The value of a [`ValueKind::Mapping`]: the word of each group.
    Mapping(BTreeMap<String, &'static str>),
    /// The value of a [`ValueKind::IssuerEntry`].
    IssuerEntry(Box<IssuerEntry>),
}

/// What a key takes when the file leaves it out (CFG-1.3, CFG-1.8).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KeyDefault {
    /// A constant default: the key takes this value.
    Constant(Value),
    /// No default: the key is required when its table is used, that is when the file holds
    /// that table with at least one key (CFG-1.3).
    Required,
    /// No default and never required by CFG-1.3: the key has no value, unless a rule of the
    /// registry gives it one (CFG-1.8, CFG-2.9).
    Optional,
}

/// One key of a registry: its path, its kind and what it takes when the file leaves it out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeySpec {
    /// The path of the key.
    pub path: KeyPath,
    /// The kind of its value, with its bounds.
    pub kind: ValueKind,
    /// What it takes when the file leaves it out.
    pub default: KeyDefault,
}
