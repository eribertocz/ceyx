//! The path of a key of the file (CFG-1.2).

use std::fmt::Write as _;

/// A key of the file, `table.key` (CFG-1.2): two parts, each one or more lower-case words
/// `[a-z][a-z0-9]*` joined by single `_`.
/// Paths are ordered by table, then by key, each in byte order.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct KeyPath {
    /// The table, first part of the path.
    table: String,
    /// The key inside the table, second part of the path.
    key: String,
    /// The whole path, `table.key`.
    text: String,
}

impl KeyPath {
    /// The key `table.key`, or `None` when `text` is not in that form.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let (table, key) = text.split_once('.')?;
        Self::from_parts(table, key)
    }

    /// The key `key` of the table `table`, or `None` when either is not a name.
    #[must_use]
    pub fn from_parts(table: &str, key: &str) -> Option<Self> {
        (is_name(table) && is_name(key)).then(|| Self {
            table: table.to_owned(),
            key: key.to_owned(),
            text: format!("{table}.{key}"),
        })
    }

    /// The key `key` of the table `table`, both names the registry of a version gives, whose
    /// form its tests check.
    pub(crate) fn known(table: &'static str, key: &'static str) -> Self {
        Self {
            table: table.to_owned(),
            key: key.to_owned(),
            text: format!("{table}.{key}"),
        }
    }

    /// The text of the path, `table.key`.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// The table, first part of the path.
    #[must_use]
    pub fn table(&self) -> &str {
        &self.table
    }

    /// The key inside the table, second part of the path.
    #[must_use]
    pub fn key(&self) -> &str {
        &self.key
    }

    /// The JSON Pointer of the key, `/table/key`: the place of its findings.
    #[must_use]
    pub fn pointer(&self) -> String {
        pointer(&[&self.table, &self.key])
    }
}

/// Whether `part` is one or more lower-case words joined by single `_`.
fn is_name(part: &str) -> bool {
    part.split('_').all(|word| {
        let mut characters = word.chars();
        characters
            .next()
            .is_some_and(|first| first.is_ascii_lowercase())
            && characters.all(|rest| rest.is_ascii_lowercase() || rest.is_ascii_digit())
    })
}

/// The JSON Pointer (RFC 6901) of the names `parts`, each escaped.
pub(crate) fn pointer(parts: &[&str]) -> String {
    let mut text = String::new();
    for part in parts {
        let _ = write!(text, "/{}", part.replace('~', "~0").replace('/', "~1"));
    }
    text
}
