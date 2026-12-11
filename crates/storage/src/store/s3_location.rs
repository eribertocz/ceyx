//! Where the objects of an S3 store are: its endpoint, bucket, prefix, region and addressing
//! (STO-4.7, STO-4.17).

use ceyx_contracts::error::Failure;

use super::name::ObjectName;
use super::signature::canonical_path;

/// The longest bucket or region, in characters.
const LONGEST_LABEL: usize = 63;

/// The longest prefix, in characters.
const LONGEST_PREFIX: usize = 256;

/// How a request names its bucket (STO-4.17).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Addressing {
    /// `<endpoint>/<bucket>/<key>`.
    Path,
    /// `<scheme>://<bucket>.<host of the endpoint>/<key>`.
    VirtualHost,
}

/// The location of the objects of an S3 store. The configuration checks it before this does.
#[derive(Clone, Debug)]
pub struct S3Location {
    /// `http` or `https`.
    scheme: String,
    /// The host of the endpoint.
    host: String,
    /// The port of the endpoint, `:` included, or empty.
    port: String,
    /// The bucket.
    bucket: String,
    /// The prefix of every key; empty for none.
    prefix: String,
    /// The region the requests are signed for.
    region: String,
    /// How a request names the bucket.
    addressing: Addressing,
}

/// Where a request goes: its origin and its path.
pub(super) struct Target {
    /// `<scheme>://<authority>`.
    pub(super) origin: String,
    /// The value of `host`: the host and, when the address has one, the port.
    pub(super) authority: String,
    /// The path, not encoded, starting with `/`.
    pub(super) path: String,
}

impl Target {
    /// The address of this target with `query` (already encoded) after `?`, when not empty.
    pub(super) fn address(&self, query: &str) -> String {
        let path = canonical_path(&self.path);
        if query.is_empty() {
            format!("{}{path}", self.origin)
        } else {
            format!("{}{path}?{query}", self.origin)
        }
    }
}

impl S3Location {
    /// The location of `bucket` at `endpoint`, its keys under `prefix`, signed for `region`.
    ///
    /// `endpoint` is `http` or `https` with a host, an optional port and no path other than
    /// `/`; `bucket` and `region` are 1 to 63 characters of `a`–`z`, `0`–`9`, `-` and `.`;
    /// `prefix` is empty, or 1 to 256 characters of the form of an object name (STO-4.11).
    ///
    /// # Errors
    ///
    /// `CYX_INTERNAL` when a part is outside its form: the configuration checks them first.
    pub fn new(
        endpoint: &str,
        bucket: &str,
        prefix: &str,
        region: &str,
        addressing: Addressing,
    ) -> Result<Self, Failure> {
        let (scheme, host, port) = endpoint_parts(endpoint).ok_or_else(Failure::internal)?;
        let prefix_allowed = prefix.is_empty()
            || (prefix.len() <= LONGEST_PREFIX && ObjectName::new(prefix).is_ok());
        if !is_label(bucket) || !is_label(region) || !prefix_allowed {
            return Err(Failure::internal());
        }
        Ok(Self {
            scheme: scheme.to_owned(),
            host: host.to_owned(),
            port: port.map_or_else(String::new, |port| format!(":{port}")),
            bucket: bucket.to_owned(),
            prefix: prefix.to_owned(),
            region: region.to_owned(),
            addressing,
        })
    }

    /// The address of the object `name` (STO-4.17).
    #[must_use]
    pub fn address(&self, name: &ObjectName) -> String {
        self.object_target(name).address("")
    }

    /// The region the requests are signed for.
    pub(super) fn region(&self) -> &str {
        &self.region
    }

    /// The key of `text`: the prefix, `/` and `text`, or `text` alone without a prefix.
    pub(super) fn key_of(&self, text: &str) -> String {
        if self.prefix.is_empty() {
            text.to_owned()
        } else {
            format!("{}/{text}", self.prefix)
        }
    }

    /// Where the requests of the object `name` go.
    pub(super) fn object_target(&self, name: &ObjectName) -> Target {
        self.target(&self.key_of(name.as_str()))
    }

    /// Where the lists of the bucket go.
    pub(super) fn bucket_target(&self) -> Target {
        self.target("")
    }

    /// Where the requests of `key` go; an empty key is the bucket itself.
    fn target(&self, key: &str) -> Target {
        let (authority, path) = match self.addressing {
            Addressing::Path => (
                format!("{}{}", self.host, self.port),
                format!("/{}/{key}", self.bucket),
            ),
            Addressing::VirtualHost => (
                format!("{}.{}{}", self.bucket, self.host, self.port),
                format!("/{key}"),
            ),
        };
        Target {
            origin: format!("{}://{authority}", self.scheme),
            authority,
            path,
        }
    }
}

/// The scheme, the host and the port of `endpoint`, when it has the form of an endpoint.
fn endpoint_parts(endpoint: &str) -> Option<(&str, &str, Option<u16>)> {
    let (scheme, rest) = endpoint.split_once("://")?;
    if scheme != "http" && scheme != "https" {
        return None;
    }
    let authority = rest.strip_suffix('/').unwrap_or(rest);
    let (host, port) = match authority.split_once(':') {
        Some((host, port)) => (host, Some(port_of(port)?)),
        None => (authority, None),
    };
    let host_allowed = !host.is_empty()
        && host
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.'));
    host_allowed.then_some((scheme, host, port))
}

/// The port written `text`: 1 to 5 digits, from 1 to 65535.
fn port_of(text: &str) -> Option<u16> {
    let digits_only =
        (1..=5).contains(&text.len()) && text.bytes().all(|byte| byte.is_ascii_digit());
    digits_only
        .then(|| text.parse::<u16>().ok())
        .flatten()
        .filter(|port| *port != 0)
}

/// Whether `text` is a bucket or a region: 1 to 63 characters of `a`–`z`, `0`–`9`, `-`, `.`.
fn is_label(text: &str) -> bool {
    (1..=LONGEST_LABEL).contains(&text.len())
        && text.bytes().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'-' | b'.')
        })
}
