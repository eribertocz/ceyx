//! The path of a key of the file (CFG-1.2).

use std::fmt::Write as _;

/// A key of the file, `table.key` (CFG-1.2): two parts, each one or more lower-case words
/// `[a-z0-9]+` joined by single `_`, the first starting with a letter.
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
    ///
    /// ```
    /// use ceyx_configuration::KeyPath;
    ///
    /// assert_eq!(KeyPath::parse("storage.bucket"), KeyPath::from_parts("storage", "bucket"));
    /// assert_eq!(KeyPath::parse("storage"), None);
    /// assert_eq!(KeyPath::parse("Storage.bucket"), None);
    /// ```
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let (table, key) = text.split_once('.')?;
        Self::from_parts(table, key)
    }

    /// The key `key` of the table `table`, or `None` when either is not a name.
    ///
    /// ```
    /// use ceyx_configuration::KeyPath;
    ///
    /// assert_eq!(KeyPath::from_parts("server", "tls_1_2").unwrap().as_str(), "server.tls_1_2");
    /// assert_eq!(KeyPath::from_parts("server", "tls__key"), None);
    /// ```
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
    ///
    /// ```
    /// use ceyx_configuration::KeyPath;
    ///
    /// assert_eq!(KeyPath::parse("storage.bucket").unwrap().as_str(), "storage.bucket");
    /// ```
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// The table, first part of the path.
    ///
    /// ```
    /// use ceyx_configuration::KeyPath;
    ///
    /// assert_eq!(KeyPath::parse("storage.bucket").unwrap().table(), "storage");
    /// ```
    #[must_use]
    pub fn table(&self) -> &str {
        &self.table
    }

    /// The key inside the table, second part of the path.
    ///
    /// ```
    /// use ceyx_configuration::KeyPath;
    ///
    /// assert_eq!(KeyPath::parse("storage.bucket").unwrap().key(), "bucket");
    /// ```
    #[must_use]
    pub fn key(&self) -> &str {
        &self.key
    }

    /// The JSON Pointer of the key, `/table/key`: the place of its findings.
    ///
    /// ```
    /// use ceyx_configuration::KeyPath;
    ///
    /// assert_eq!(KeyPath::parse("storage.bucket").unwrap().pointer(), "/storage/bucket");
    /// ```
    #[must_use]
    pub fn pointer(&self) -> String {
        pointer(&[&self.table, &self.key])
    }
}

/// Whether `part` is one or more words joined by single `_`: the first a lower-case word that
/// starts with a letter, each other one of lower-case letters and digits (`tls_1_2`,
/// CFG-2.12).
fn is_name(part: &str) -> bool {
    let is_word = |word: &str| {
        !word.is_empty()
            && word
                .chars()
                .all(|character| character.is_ascii_lowercase() || character.is_ascii_digit())
    };
    part.chars()
        .next()
        .is_some_and(|first| first.is_ascii_lowercase())
        && part.split('_').all(is_word)
}

/// The JSON Pointer (RFC 6901) of the names `parts`, each escaped.
pub(crate) fn pointer(parts: &[&str]) -> String {
    let mut text = String::new();
    for part in parts {
        let _ = write!(text, "/{}", part.replace('~', "~0").replace('/', "~1"));
    }
    text
}
