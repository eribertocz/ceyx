//! The forms of values of CFG-1.7: path, address, https address, destination, credentials,
//! bucket, region and prefix (0.1.0); issuer, listening address, network and color (0.2.0,
//! the last three in `network`); shareable group (0.3.0, in `shareable`); IP address, version,
//! identifier, issuer entry and roles by group (0.4.0, the last two in `issuer_entry` and
//! `mapping`).

mod issuer_entry;
mod mapping;
mod network;
mod shareable;

use std::net::IpAddr;
use std::path::{Path, PathBuf};

use ceyx_contracts::document::Identifier;

use crate::kind::{Value, ValueKind};

pub use issuer_entry::IssuerEntry;
pub(crate) use issuer_entry::{
    ISSUER_ENTRY_REQUIRED, check_issuer_entry, issuer_entry_keys, repeated_entry,
};
pub(crate) use mapping::{LONGEST_GROUP, check_mapping};
pub(crate) use network::{LONGEST_PORT, is_loopback, listening_address};
pub use shareable::ShareableGroup;
pub(crate) use shareable::{
    SHAREABLE_GROUP_KEYS, check_shareable_group, repeated_group, shareable_group_kinds,
    shareable_group_toml,
};

/// The longest path, in bytes (CFG-1.7).
const LONGEST_PATH: usize = 4_096;
/// The longest bucket or region, in characters (CFG-1.7).
const LONGEST_STORAGE_NAME: usize = 63;
/// The longest prefix, in characters (CFG-1.7).
pub(crate) const LONGEST_PREFIX: u16 = 256;
/// The longest version, in characters (CFG-1.7).
pub(crate) const LONGEST_VERSION: u8 = 40;
/// The word of a destination that is the standard output (CFG-2.9, ADM-6.8).
pub(crate) const STANDARD_OUTPUT: &str = "stdout";
/// The words of the credentials, in their order (CFG-1.7, CFG-5.5).
pub(crate) const CREDENTIAL_WORDS: [&str; 3] = ["environment", "web_identity", "instance"];

/// Where the server sends its logs, traces or metrics (CFG-2.9, ADM-6.8).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Destination {
    /// The standard output, `stdout`: only for `observability.logs`.
    StandardOutput,
    /// An OTLP address, `https`, as written.
    Otlp(String),
}

/// Where the keys of object storage come from (CFG-5.5, STO-4.17).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Credentials {
    /// `environment`: the variables of STO-4.17.
    Environment,
    /// `web_identity`: the token of a web identity.
    WebIdentity,
    /// `instance`: the credentials of the machine.
    Instance,
    /// `{ file = "<path>" }`: the file of static keys of STO-4.17.
    File(PathBuf),
}

impl Credentials {
    /// The word of `self`, `None` for a file.
    pub(crate) const fn word(&self) -> Option<&'static str> {
        match self {
            Self::Environment => Some(CREDENTIAL_WORDS[0]),
            Self::WebIdentity => Some(CREDENTIAL_WORDS[1]),
            Self::Instance => Some(CREDENTIAL_WORDS[2]),
            Self::File(_) => None,
        }
    }

    /// The credentials named by `word`, if it is one of the three words.
    pub(crate) fn from_word(word: &str) -> Option<Self> {
        [Self::Environment, Self::WebIdentity, Self::Instance]
            .into_iter()
            .find(|credentials| credentials.word() == Some(word))
    }
}

/// The value of the string `text` in the form `kind`, one of the string forms of CFG-1.7, or
/// `None` when it is not in that form.
pub(crate) fn check_form(text: &str, kind: &ValueKind) -> Option<Value> {
    let accepted = match kind {
        ValueKind::Path => return path(text).map(Value::Path),
        ValueKind::Address => is_address(text, &["http", "https"], false),
        ValueKind::HttpsAddress => is_address(text, &["https"], false),
        ValueKind::Issuer => is_address(text, &["https"], true),
        ValueKind::Destination { standard_output } => {
            return destination(text, *standard_output).map(Value::Destination);
        }
        ValueKind::Bucket | ValueKind::Region => is_storage_name(text),
        ValueKind::Prefix => is_prefix(text),
        ValueKind::ListeningAddress => listening_address(text).is_some(),
        ValueKind::Network => network::is_network(text),
        ValueKind::Color => network::is_color(text),
        ValueKind::IpAddress => text.parse::<IpAddr>().is_ok(),
        ValueKind::Version => is_version(text),
        ValueKind::Identifier => Identifier::parse(text).is_some(),
        _ => false,
    };
    accepted.then(|| match kind {
        ValueKind::Address | ValueKind::HttpsAddress | ValueKind::Issuer => {
            Value::Address(text.to_owned())
        }
        _ => Value::Text(text.to_owned()),
    })
}

/// The path `text`: 1 to 4 096 bytes, absolute on this platform, used as written.
pub(crate) fn path(text: &str) -> Option<PathBuf> {
    (!text.is_empty() && text.len() <= LONGEST_PATH && Path::new(text).is_absolute())
        .then(|| PathBuf::from(text))
}

/// The destination `text`: `stdout` when `standard_output` allows it, or an `https` address
/// with any path (ADM-6.8).
fn destination(text: &str, standard_output: bool) -> Option<Destination> {
    if text == STANDARD_OUTPUT {
        return standard_output.then_some(Destination::StandardOutput);
    }
    is_address(text, &["https"], true).then(|| Destination::Otlp(text.to_owned()))
}

/// Whether `text` is an absolute address of one of `schemes` with a host, an optional port,
/// no user, query or fragment, and a path: any when `any_path`, else none but `/`.
fn is_address(text: &str, schemes: &[&str], any_path: bool) -> bool {
    let Some((scheme, rest)) = text.split_once("://") else {
        return false;
    };
    let (authority, path) = rest
        .find('/')
        .map_or((rest, ""), |slash| rest.split_at(slash));
    schemes.contains(&scheme)
        && is_authority(authority)
        && if any_path {
            is_path(path)
        } else {
            path.is_empty() || path == "/"
        }
}

/// The host of the address `text`, already checked as an address: what is between `://` and
/// the port or the path, without the brackets of an IPv6 address.
pub(crate) fn address_host(text: &str) -> &str {
    let rest = text.split_once("://").map_or(text, |(_, rest)| rest);
    let authority = rest.split('/').next().unwrap_or(rest);
    if let Some(inner) = authority.strip_prefix('[') {
        return inner.split(']').next().unwrap_or(inner);
    }
    authority.split(':').next().unwrap_or(authority)
}

/// Whether `authority` is a host, a name or an IP address in brackets, with an optional port.
fn is_authority(authority: &str) -> bool {
    let (host_is_valid, port) = if let Some(inner) = authority.strip_prefix('[') {
        inner
            .split_once(']')
            .map_or((false, ""), |(address, after)| {
                (
                    is_host(address, |character| {
                        character.is_ascii_hexdigit() || ":.".contains(character)
                    }),
                    after,
                )
            })
    } else {
        let (host, port) = authority.split_at(authority.find(':').unwrap_or(authority.len()));
        let valid = is_host(host, |character| {
            character.is_ascii_alphanumeric() || "-.".contains(character)
        });
        (valid, port)
    };
    host_is_valid && (port.is_empty() || port.strip_prefix(':').is_some_and(is_port))
}

/// Whether `host` is not empty and every character of it is `allowed`.
fn is_host(host: &str, allowed: fn(char) -> bool) -> bool {
    !host.is_empty() && host.chars().all(allowed)
}

/// Whether `port` is a port: decimal digits whose number is at most 65 535.
fn is_port(port: &str) -> bool {
    !port.is_empty()
        && port.chars().all(|character| character.is_ascii_digit())
        && port.parse::<u16>().is_ok()
}

/// Whether `path` is empty or a path of RFC 3986: `/` then its characters, each `%` followed
/// by two hexadecimal digits.
fn is_path(path: &str) -> bool {
    if path.is_empty() {
        return true;
    }
    let bytes = path.as_bytes();
    path.starts_with('/')
        && bytes.iter().enumerate().all(|(index, byte)| match byte {
            b'%' => bytes
                .get(index + 1..index + 3)
                .is_some_and(|digits| digits.iter().all(u8::is_ascii_hexdigit)),
            _ => byte.is_ascii_alphanumeric() || b"-._~!$&'()*+,;=:@/".contains(byte),
        })
}

/// Whether `text` is a bucket or a region: 1 to 63 characters of `a`–`z`, `0`–`9`, `-` and
/// `.`.
fn is_storage_name(text: &str) -> bool {
    (1..=LONGEST_STORAGE_NAME).contains(&text.len())
        && text.chars().all(|character| {
            character.is_ascii_lowercase() || character.is_ascii_digit() || "-.".contains(character)
        })
}

/// Whether `text` is a prefix: empty, or at most 256 characters in the form of an object name
/// (STO-4.11): `a`–`z`, `0`–`9`, `-`, `_`, `.` and `/`, in segments separated by `/`, none
/// empty and none starting with `.`.
fn is_prefix(text: &str) -> bool {
    text.is_empty()
        || (text.len() <= usize::from(LONGEST_PREFIX)
            && text.chars().all(|character| {
                character.is_ascii_lowercase()
                    || character.is_ascii_digit()
                    || "-_./".contains(character)
            })
            && text
                .split('/')
                .all(|segment| !segment.is_empty() && !segment.starts_with('.')))
}

/// Whether `text` is a version: three decimals without a leading zero separated by `.`, at most
/// 40 characters in all (CFG-1.7).
fn is_version(text: &str) -> bool {
    let is_decimal = |part: &str| {
        !part.is_empty()
            && part.bytes().all(|digit| digit.is_ascii_digit())
            && (part == "0" || !part.starts_with('0'))
    };
    text.len() <= usize::from(LONGEST_VERSION)
        && text.split('.').count() == 3
        && text.split('.').all(is_decimal)
}

/// The bounds a finding about an identifier gives: its shortest and its longest length.
pub(crate) fn identifier_accepted() -> Vec<String> {
    vec!["2".to_owned(), "64".to_owned()]
}

/// The bounds a finding about a bucket or a region gives: `1` and `63`.
pub(crate) fn storage_name_accepted() -> Vec<String> {
    vec!["1".to_owned(), LONGEST_STORAGE_NAME.to_string()]
}
